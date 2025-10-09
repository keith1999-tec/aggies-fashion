import { useContext } from "react";
import { AuthContext } from "../contexts/AuthContext";

function ProductCard({ product}) {
    const { userId } = useContext(AuthContext);
    const addToCart = async () => {
        await fetch('http://localhost:8000/cart/add', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ 
                user_id: userId || "guest123", // Temporary user ID
                product_id: product.id,
                quantity: 1
             }),

        });
    };
    return (
        <div className="border p-4 rounded-lg shadow">
            <img src={product.image_url} alt={product.name} className="h-64 w-full object-cover rounded"/>
            <h3 className="text-lg font-bold mt-2">{product.name}</h3>
            <p>${product.price}</p>
            <button
                onClick={addToCart}
                className="mt-2 px-4 py-2 bg-black text-white rounded"
            >
                Add to Cart
            </button>
        </div>
    );
}

export default ProductCard;