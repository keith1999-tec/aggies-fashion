//! Where product images are kept: the local `uploads/` folder (default, for development) or an
//! S3-compatible bucket (AWS S3, Cloudflare R2, DigitalOcean Spaces, Backblaze B2, MinIO, ...).
//!
//! The database stores each image's public URL. Images are named by a random UUID and never
//! change, so they can be cached forever.

use std::{path::PathBuf, sync::Arc};

use object_store::{
    Attribute, Attributes, ObjectStore, ObjectStoreExt, PutOptions, PutPayload,
    aws::AmazonS3Builder, local::LocalFileSystem, path::Path,
};
use uuid::Uuid;

/// Folder inside the store that product images go into.
const KEY_PREFIX: &str = "products";

/// How to configure image storage, read from the environment by `StorageConfig::from_env`.
#[derive(Clone, Debug)]
pub enum StorageConfig {
    /// Files on this server's disk, served by the API at `/uploads/...`.
    Local { dir: PathBuf },
    /// An S3-compatible bucket. Credentials and region come from the standard `AWS_*`
    /// variables (AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY, AWS_REGION, AWS_ENDPOINT).
    S3 {
        bucket: String,
        /// Public base URL the bucket's files are reachable at, e.g. a CDN or the bucket's
        /// public URL. An image stored as `products/x.png` is shown from `{public_url}/products/x.png`.
        public_url: String,
    },
}

impl StorageConfig {
    pub fn from_env(upload_dir: PathBuf) -> Self {
        let backend = std::env::var("STORAGE_BACKEND").unwrap_or_else(|_| "local".to_string());
        match backend.as_str() {
            "local" => StorageConfig::Local { dir: upload_dir },
            "s3" => StorageConfig::S3 {
                bucket: std::env::var("S3_BUCKET").expect("S3_BUCKET must be set when STORAGE_BACKEND=s3"),
                public_url: std::env::var("IMAGE_PUBLIC_URL")
                    .expect("IMAGE_PUBLIC_URL must be set when STORAGE_BACKEND=s3"),
            },
            other => panic!("STORAGE_BACKEND must be \"local\" or \"s3\", not {other:?}"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ImageStore {
    store: Arc<dyn ObjectStore>,
    /// URL prefix that, followed by `/{key}`, gives an image's public address.
    public_base_url: String,
    /// Cloud stores get Content-Type and Cache-Control set on upload; the local filesystem
    /// store can't hold them (the static file server works them out instead).
    set_http_headers: bool,
}

#[derive(Debug)]
pub struct StorageError(pub String);

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl ImageStore {
    pub fn from_config(config: &StorageConfig) -> Result<Self, StorageError> {
        match config {
            StorageConfig::Local { dir } => {
                std::fs::create_dir_all(dir)
                    .map_err(|e| StorageError(format!("Can't create upload dir {}: {e}", dir.display())))?;
                let store = LocalFileSystem::new_with_prefix(dir)
                    .map_err(|e| StorageError(format!("Can't open upload dir {}: {e}", dir.display())))?;
                Ok(Self::new(Arc::new(store), "/uploads", false))
            }
            StorageConfig::S3 { bucket, public_url } => {
                let store = AmazonS3Builder::from_env()
                    .with_bucket_name(bucket)
                    .build()
                    .map_err(|e| StorageError(format!("Invalid S3 settings: {e}")))?;
                Ok(Self::new(Arc::new(store), public_url, true))
            }
        }
    }

    pub fn new(store: Arc<dyn ObjectStore>, public_base_url: &str, set_http_headers: bool) -> Self {
        Self {
            store,
            public_base_url: public_base_url.trim_end_matches('/').to_string(),
            set_http_headers,
        }
    }

    /// Saves an image under a new random name and returns its public URL.
    /// `extension` must already be validated as an image type.
    pub async fn save(&self, extension: &str, data: axum::body::Bytes) -> Result<String, StorageError> {
        let key = format!("{KEY_PREFIX}/{}.{extension}", Uuid::new_v4());
        let mut options = PutOptions::default();
        if self.set_http_headers {
            let mut attributes = Attributes::new();
            attributes.insert(Attribute::ContentType, content_type(extension).into());
            attributes.insert(Attribute::CacheControl, "public, max-age=31536000, immutable".into());
            options.attributes = attributes;
        }
        self.store
            .put_opts(&Path::from(key.as_str()), PutPayload::from_bytes(data), options)
            .await
            .map_err(|e| StorageError(format!("Failed to store image: {e}")))?;
        Ok(format!("{}/{key}", self.public_base_url))
    }

    /// Deletes an image by the URL `save` returned. URLs that don't belong to this store
    /// (e.g. typed in by hand, or from a previous storage setup) are left alone.
    pub async fn delete_by_url(&self, url: &str) -> Result<(), StorageError> {
        let Some(key) = url
            .strip_prefix(&self.public_base_url)
            .and_then(|rest| rest.strip_prefix('/'))
        else {
            return Ok(());
        };
        let path = Path::parse(key).map_err(|e| StorageError(format!("Bad image path {key:?}: {e}")))?;
        match self.store.delete(&path).await {
            Ok(()) | Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(e) => Err(StorageError(format!("Failed to delete image {key}: {e}"))),
        }
    }

    #[cfg(test)]
    pub fn inner(&self) -> &Arc<dyn ObjectStore> {
        &self.store
    }
}

fn content_type(extension: &str) -> &'static str {
    match extension {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "application/octet-stream",
    }
}
