import { useEffect, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";
import { Alert, Button, Loading, PageHeader, TextLink } from "../components/ui";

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
        <div>
            <PageHeader eyebrow="The collection" title="Our Kaftans">
                Flowing silhouettes for every occasion, from slow mornings at home to evenings out.
            </PageHeader>
            <section className="max-w-screen-xl mx-auto px-6 py-12 sm:py-16">
                {message && (
                    <Alert tone={message.type} className="mb-8 text-center">
                        {message.text}{" "}
                        {message.type === "success" && <Link to="/cart" className="font-medium underline">View cart</Link>}
                    </Alert>
                )}
                {loading ? (
                    <Loading>Loading products...</Loading>
                ) : error ? (
                    <Alert className="text-center">Error: {error}</Alert>
                ) : products.length === 0 ? (
                    <p className="py-16 text-center text-gray-600">No products available yet. Check back soon.</p>
                ) : (
                    <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-x-8 gap-y-12">
                        {products.map((product) => {
                            const soldOut = Number(product.in_stock) <= 0;
                            const details = [product.size, product.color].filter(Boolean).join(" · ");
                            return (
                                <article key={product.id} className="group flex flex-col">
                                    <div className="relative overflow-hidden rounded-xl bg-gray-100">
                                        <ProductImage
                                            product={product}
                                            className="aspect-[4/5] w-full transition-transform duration-300 group-hover:scale-105"
                                        />
                                        {soldOut && (
                                            <span className="absolute left-3 top-3 rounded-full bg-white/90 px-3 py-1 text-xs font-medium uppercase tracking-wider text-gray-900">
                                                Sold out
                                            </span>
                                        )}
                                    </div>
                                    <div className="mt-4 flex items-baseline justify-between gap-4">
                                        <h2 className="font-serif text-xl text-gray-900">{product.name}</h2>
                                        <p className="shrink-0 font-medium text-gray-900">{formatPrice(product.price)}</p>
                                    </div>
                                    {details && <p className="mt-1 text-sm text-amber-800">{details}</p>}
                                    <p className="mt-2 text-sm text-gray-600">
                                        {product.description || "No description available."}
                                    </p>
                                    <div className="mt-auto pt-5">
                                        <Button
                                            size="sm"
                                            onClick={() => addToCart(product)}
                                            disabled={soldOut || cartLoading[product.id]}
                                            className="w-full"
                                        >
                                            {soldOut ? "Sold out" : cartLoading[product.id] ? "Adding..." : "Add to Cart"}
                                        </Button>
                                    </div>
                                </article>
                            );
                        })}
                    </div>
                )}
                {!authLoading && !userId && (
                    <p className="mt-16 text-center text-gray-600">
                        <TextLink to="/login">Log in</TextLink> or <TextLink to="/register">register</TextLink> to add
                        items to your cart.
                    </p>
                )}
            </section>
        </div>
    );
}
