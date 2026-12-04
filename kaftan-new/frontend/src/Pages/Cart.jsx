import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";

function cartTotal(items) {
    return items.reduce((sum, item) => sum + Number(item.price) * item.quantity, 0);
}

export default function Cart() {
    const [items, setItems] = useState([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState(null);

    useEffect(() => {
        apiFetch("/cart")
            .then(setItems)
            .catch((err) => setError(err.message))
            .finally(() => setLoading(false));
    }, []);

    const removeItem = async (id) => {
        setError(null);
        try {
            await apiFetch(`/cart/remove/${id}`, { method: "DELETE" });
            setItems((prev) => prev.filter((item) => item.id !== id));
        } catch (err) {
            setError(err.message);
        }
    };

    if (loading) return <p className="p-8">Loading your cart...</p>;

    return (
        <div className="p-8 max-w-3xl mx-auto">
            <h1 className="text-2xl font-bold mb-4">Your Shopping Cart</h1>
            {error && <p className="text-red-600 mb-4">{error}</p>}
            {items.length === 0 ? (
                <p className="text-gray-600">
                    Your cart is empty. <Link to="/catalog" className="text-blue-600 hover:underline">Browse the catalog</Link>.
                </p>
            ) : (
                <>
                    <ul className="divide-y">
                        {items.map((item) => (
                            <li key={item.id} className="flex items-center gap-4 py-4">
                                <ProductImage product={item} className="h-20 w-20 rounded" />
                                <div className="flex-grow">
                                    <p className="font-semibold">{item.name}</p>
                                    <p className="text-gray-600 text-sm">
                                        {item.quantity} × {formatPrice(item.price)}
                                    </p>
                                </div>
                                <p className="font-semibold">{formatPrice(Number(item.price) * item.quantity)}</p>
                                <button
                                    type="button"
                                    onClick={() => removeItem(item.id)}
                                    className="text-red-600 hover:underline"
                                >
                                    Remove
                                </button>
                            </li>
                        ))}
                    </ul>
                    <div className="flex justify-between items-center mt-6">
                        <p className="text-xl font-bold">Total: {formatPrice(cartTotal(items))}</p>
                        <Link to="/checkout" className="px-6 py-3 bg-black text-white rounded-lg hover:bg-gray-800">
                            Checkout
                        </Link>
                    </div>
                </>
            )}
        </div>
    );
}
