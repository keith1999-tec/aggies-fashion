import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { apiFetch, formatPrice } from "../api";

export default function Checkout() {
    const [items, setItems] = useState([]);
    const [loading, setLoading] = useState(true);
    const [placing, setPlacing] = useState(false);
    const [error, setError] = useState(null);
    const [order, setOrder] = useState(null);

    useEffect(() => {
        apiFetch("/cart")
            .then(setItems)
            .catch((err) => setError(err.message))
            .finally(() => setLoading(false));
    }, []);

    const total = items.reduce((sum, item) => sum + Number(item.price) * item.quantity, 0);

    const handleCheckout = async () => {
        setError(null);
        setPlacing(true);
        try {
            setOrder(await apiFetch("/checkout", { method: "POST" }));
            setItems([]);
        } catch (err) {
            setError(err.message);
        } finally {
            setPlacing(false);
        }
    };

    if (loading) return <p className="p-8">Loading...</p>;

    if (order) {
        return (
            <div className="p-8 max-w-xl mx-auto">
                <h1 className="text-2xl font-bold mb-4">Thank you for your order!</h1>
                <p className="text-gray-700 mb-2">Order number: #{order.id}</p>
                <p className="text-gray-700 mb-6">Total: {formatPrice(order.total_amount)}</p>
                <Link to="/catalog" className="text-blue-600 hover:underline">Continue shopping</Link>
            </div>
        );
    }

    return (
        <div className="p-8 max-w-xl mx-auto">
            <h1 className="text-2xl font-bold mb-4">Checkout</h1>
            {error && <p className="text-red-600 mb-4">{error}</p>}
            {items.length === 0 ? (
                <p className="text-gray-600">
                    Your cart is empty. <Link to="/catalog" className="text-blue-600 hover:underline">Browse the catalog</Link>.
                </p>
            ) : (
                <>
                    <ul className="mb-4 divide-y">
                        {items.map((item) => (
                            <li key={item.id} className="flex justify-between py-2">
                                <span>{item.quantity} × {item.name}</span>
                                <span>{formatPrice(Number(item.price) * item.quantity)}</span>
                            </li>
                        ))}
                    </ul>
                    <p className="text-xl font-bold mb-6">Total: {formatPrice(total)}</p>
                    <button
                        type="button"
                        onClick={handleCheckout}
                        disabled={placing}
                        className="px-6 py-3 bg-black text-white rounded-lg hover:bg-gray-800 disabled:opacity-50"
                    >
                        {placing ? "Placing order..." : "Place Order"}
                    </button>
                </>
            )}
        </div>
    );
}
