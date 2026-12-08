# Kaftan Elegance

An online kaftan shop: a React + Vite + Tailwind frontend (`frontend/`) and a Rust (axum + sqlx) API backed by PostgreSQL (`backend/`).

## Running it locally

You need Docker (for the database), Rust, and Node.js 20+.

1. **Start the database**

   ```bash
   docker compose up -d
   ```

2. **Configure and start the backend** (it creates the tables on first start)

   ```bash
   cd backend
   cp .env.example .env
   cargo run
   ```

   The API listens on http://localhost:8000.

3. **Start the frontend**

   ```bash
   cd frontend
   npm install
   npm run dev
   ```

   Open http://localhost:5173.

4. **Create the admin account.** The *first* account registered can choose the Admin role;
   after that only an admin can create more admins. Register yours straight away on any new
   deployment.

## Tests

The backend tests run the real API against Postgres, creating a throwaway database per test
(the database user needs permission to create databases; the docker-compose user has it):

```bash
cd backend
DATABASE_URL=postgres://aggie:aggie@localhost:5432/kaftan_store cargo test
```

Frontend: `npm run lint` and `npm run build`.

GitHub Actions runs all of these on every pull request and every push to `main`
(`.github/workflows/ci.yml`).

## API overview

| Who | Endpoints |
| --- | --- |
| Anyone | `GET /products`, `GET /products/{id}`, `POST /register`, `POST /login`, `GET /verify-session`, `GET /admin/check-admins`, `GET /uploads/{file}` |
| Logged in | `GET /cart`, `POST /cart/add`, `DELETE /cart/remove/{item_id}`, `POST /checkout`, `POST /logout` |
| Admin | `GET /admin/products`, `POST /admin/products/add` (multipart, optional image), `DELETE /admin/products/{id}` |

The cart and checkout always act on the logged-in user's own cart (from the session cookie).

## Logins

Logins are kept in the database (`tower_sessions.session` table), so they survive server
restarts and work with more than one server process. A login lasts 7 days from the user's last
visit; logging out deletes it straight away. Expired logins are cleaned up hourly.

## Before going to production

- Serve over HTTPS and set `COOKIE_SECURE=true`; set `FRONTEND_ORIGIN` and `BIND_ADDR`.
- Switch product images to cloud storage (`STORAGE_BACKEND=s3`, see below).
- There's no payment step yet: checkout creates a `pending` order and reserves stock.

## Product images

Uploaded product images are stored in one of two places, chosen by `STORAGE_BACKEND`:

- **`local`** (default): files in `UPLOAD_DIR` (`./uploads`), served by the API at `/uploads/...`.
  Fine for development, but files are lost if the server's disk is replaced.
- **`s3`**: any S3-compatible bucket, such as AWS S3, Cloudflare R2, DigitalOcean Spaces,
  Backblaze B2 or MinIO. Visitors load images straight from the bucket (or a CDN in front of it).

Each image gets a random name under `products/`, never changes, and is stored with its
`Content-Type` and a one-year `Cache-Control`, so browsers and CDNs can cache it.
Deleting a product also deletes its image.

### Setting up a bucket

1. Create a bucket **used only for these images**.
2. Allow **public read** of its files. The API needs write access, but visitors' browsers load
   images directly, so without this every image shows as broken (HTTP 403). On AWS S3, turn off
   "Block public access" for the bucket and add this bucket policy:

   ```json
   {
     "Version": "2012-10-17",
     "Statement": [{
       "Effect": "Allow",
       "Principal": "*",
       "Action": "s3:GetObject",
       "Resource": "arn:aws:s3:::YOUR-BUCKET/*"
     }]
   }
   ```

   On Cloudflare R2, enable the bucket's public `r2.dev` URL or connect a custom domain instead.
3. Create an access key that can **read, write and delete** objects in that bucket only.
4. Set these in `backend/.env` and restart the API:

   ```bash
   STORAGE_BACKEND=s3
   S3_BUCKET=your-bucket
   IMAGE_PUBLIC_URL=https://your-bucket.s3.us-east-1.amazonaws.com   # or your CDN / r2.dev URL
   AWS_ACCESS_KEY_ID=...
   AWS_SECRET_ACCESS_KEY=...
   AWS_REGION=us-east-1          # Cloudflare R2: auto
   # AWS_ENDPOINT=https://<account-id>.r2.cloudflarestorage.com   # for non-AWS providers only
   ```

### Moving existing images to the bucket

Images uploaded before the switch keep working, because the API still serves `UPLOAD_DIR` at
`/uploads`. To move them into the bucket, copy the folder and point the products at the new URLs:

```bash
aws s3 sync ./uploads s3://your-bucket/   # add --endpoint-url for non-AWS providers
```

```sql
UPDATE products
SET image_url = 'https://YOUR-PUBLIC-URL/' || substring(image_url from length('/uploads/') + 1)
WHERE image_url LIKE '/uploads/%';
```
