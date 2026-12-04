import { useEffect, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";

export default function Catalog() {
    const [products, setProducts] = useState([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState(null);
    const [cartLoading, setCartLoading] = useState({});
    const [message, setMessage] = useState(null);
    const { userId, loading: authLoading } = useAuth();
    const navigate = useNavigate();

    useEffect(() => {
        apiFetch("/products")
            .then(setProducts)
            .catch((err) => setError(err.message))
            .finally(() => setLoading(false));
    }, []);

    const addToCart = async (product) => {
        if (!userId) {
            navigate("/login", { state: { from: "/catalog" } });
            return;
        }
        setMessage(null);
        setCartLoading((prev) => ({ ...prev, [product.id]: true }));
        try {
            await apiFetch("/cart/add", { method: "POST", body: { product_id: product.id, quantity: 1 } });
            setMessage({ type: "success", text: `${product.name} added to your cart.` });
        } catch (err) {
            setMessage({ type: "error", text: err.message });
        } finally {
            setCartLoading((prev) => ({ ...prev, [product.id]: false }));
        }
    };

    return (
        <div className="p-6 max-w-screen-xl mx-auto">
            <h2 className="text-3xl font-bold mb-6 text-center">Our Kaftans</h2>
            {message && (
                <p className={`text-center mb-4 ${message.type === "error" ? "text-red-600" : "text-green-700"}`}>
                    {message.text}{" "}
                    {message.type === "success" && <Link to="/cart" className="underline">View cart</Link>}
                </p>
            )}
            {loading ? (
                <p className="text-center">Loading products...</p>
            ) : error ? (
                <p className="text-center text-red-600">Error: {error}</p>
            ) : products.length === 0 ? (
                <p className="text-center">No products available.</p>
            ) : (
                <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-6">
                    {products.map((product) => {
                        const soldOut = Number(product.in_stock) <= 0;
                        return (
                            <div key={product.id} className="bg-white shadow-lg rounded-xl p-4 flex flex-col items-center">
                                <ProductImage product={product} className="h-64 w-full rounded-lg mb-4" />
                                <h3 className="text-lg text-gray-800 font-semibold">{product.name}</h3>
                                <p className="text-gray-600 text-sm mb-2 text-center">
                                    {product.description || "No description available."}
                                </p>
                                {(product.size || product.color) && (
                                    <p className="text-gray-500 text-sm mb-2">
                                        {[product.size, product.color].filter(Boolean).join(" · ")}
                                    </p>
                                )}
                                <p className="text-xl text-gray-600 font-bold mb-4">{formatPrice(product.price)}</p>
                                <button
                                    type="button"
                                    onClick={() => addToCart(product)}
                                    disabled={soldOut || cartLoading[product.id]}
                                    className="mt-auto px-4 py-2 bg-black text-white rounded-lg hover:bg-gray-800 disabled:opacity-50 disabled:cursor-not-allowed"
                                >
                                    {soldOut ? "Sold out" : cartLoading[product.id] ? "Adding..." : "Add to Cart"}
                                </button>
                            </div>
                        );
                    })}
                </div>
            )}
            {!authLoading && !userId && (
                <p className="text-center mt-6">
                    <Link to="/login" className="text-blue-600 hover:underline">Log in</Link> or{" "}
                    <Link to="/register" className="text-blue-600 hover:underline">register</Link> to add items to your cart.
                </p>
            )}
        </div>
    );
}
