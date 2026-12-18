import { useState } from "react";
import { imageUrl } from "../api";

/** A product photo, with a neutral placeholder when there's no image or it fails to load. */
export default function ProductImage({ product, className = "" }) {
    const [failed, setFailed] = useState(false);
    const src = imageUrl(product.image_url);
    if (!src || failed) {
        return (
            <div className={`flex items-center justify-center bg-gray-100 text-sm text-gray-400 ${className}`}>
                No image
            </div>
        );
    }
    return <img src={src} alt={product.name} onError={() => setFailed(true)} className={`object-cover ${className}`} />;
}
