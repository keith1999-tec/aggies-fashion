import { useEffect, useState } from "react";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";
import { Alert, Button, Loading, PageHeader, TextLink } from "../components/ui";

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

    if (loading) return <Loading>Loading your cart...</Loading>;

    return (
        <div>
            <PageHeader eyebrow="Your bag" title="Your Shopping Cart" />
            <section className="max-w-5xl mx-auto px-6 py-12 sm:py-16">
                {error && <Alert className="mb-8">{error}</Alert>}
                {items.length === 0 ? (
                    <div className="py-8 text-center">
                        <p className="font-serif text-2xl text-gray-900">Your cart is empty.</p>
                        <p className="mt-2 mb-8 text-gray-600">Find something you love in the collection.</p>
                        <Button to="/catalog">Browse the catalog</Button>
                    </div>
                ) : (
                    <div className="grid gap-10 lg:grid-cols-[1fr_20rem] items-start">
                        <ul className="divide-y divide-gray-200 border-y border-gray-200">
                            {items.map((item) => (
                                <li key={item.id} className="flex items-center gap-4 sm:gap-6 py-5">
                                    <ProductImage product={item} className="h-24 w-20 shrink-0 rounded-lg" />
                                    <div className="flex-grow min-w-0">
                                        <p className="font-serif text-lg text-gray-900">{item.name}</p>
                                        <p className="text-sm text-gray-600">
                                            {item.quantity} × {formatPrice(item.price)}
                                        </p>
                                        <button
                                            type="button"
                                            onClick={() => removeItem(item.id)}
                                            className="mt-2 text-sm text-gray-500 underline-offset-4 hover:text-red-700 hover:underline"
                                        >
                                            Remove
                                        </button>
                                    </div>
                                    <p className="font-medium text-gray-900">{formatPrice(Number(item.price) * item.quantity)}</p>
                                </li>
                            ))}
                        </ul>
                        <div className="rounded-2xl bg-cream p-6">
                            <h2 className="font-serif text-2xl text-gray-900 mb-4">Order summary</h2>
                            <p className="flex justify-between border-t border-amber-900/10 pt-4 text-lg font-medium text-gray-900">
                                <span>Total:</span> <span>{formatPrice(cartTotal(items))}</span>
                            </p>
                            <Button to="/checkout" className="mt-6 w-full">Checkout</Button>
                            <p className="mt-4 text-center text-sm">
                                <TextLink to="/catalog">Continue shopping</TextLink>
                            </p>
                        </div>
                    </div>
                )}
            </section>
        </div>
    );
}
