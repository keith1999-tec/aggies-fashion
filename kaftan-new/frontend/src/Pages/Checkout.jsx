import { useEffect, useState } from "react";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";
import { Alert, Button, Card, Eyebrow, Loading, PageHeader, TextLink } from "../components/ui";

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

    if (loading) return <Loading />;

    if (order) {
        return (
            <div className="flex-grow bg-cream flex items-center justify-center px-6 py-16">
                <div className="max-w-md text-center">
                    <div className="mx-auto mb-6 flex h-16 w-16 items-center justify-center rounded-full bg-white text-3xl text-amber-700 ring-8 ring-amber-100" aria-hidden="true">
                        ✓
                    </div>
                    <Eyebrow className="mb-3">Order placed</Eyebrow>
                    <h1 className="font-serif text-4xl text-gray-900 mb-6">Thank you for your order!</h1>
                    <p className="text-gray-700">Order number: #{order.id}</p>
                    <p className="text-gray-700 mb-10">Total: {formatPrice(order.total_amount)}</p>
                    <Button to="/catalog">Continue shopping</Button>
                </div>
            </div>
        );
    }

    return (
        <div>
            <PageHeader eyebrow="Almost there" title="Checkout" />
            <section className="max-w-xl mx-auto px-6 py-12 sm:py-16">
                {error && <Alert className="mb-8">{error}</Alert>}
                {items.length === 0 ? (
                    <div className="text-center">
                        <p className="font-serif text-2xl text-gray-900">Your cart is empty.</p>
                        <p className="mt-2 mb-8 text-gray-600">Add something from the collection first.</p>
                        <Button to="/catalog">Browse the catalog</Button>
                    </div>
                ) : (
                    <Card className="p-6 sm:p-8">
                        <h2 className="font-serif text-2xl text-gray-900 mb-2">Your order</h2>
                        <ul className="divide-y divide-gray-200">
                            {items.map((item) => (
                                <li key={item.id} className="flex items-center gap-4 py-4">
                                    <ProductImage product={item} className="h-16 w-14 shrink-0 rounded-md" />
                                    <span className="flex-grow text-gray-800">
                                        {item.name}
                                        <span className="block text-sm text-gray-500">Qty {item.quantity}</span>
                                    </span>
                                    <span className="font-medium text-gray-900">{formatPrice(Number(item.price) * item.quantity)}</span>
                                </li>
                            ))}
                        </ul>
                        <p className="flex justify-between border-t border-gray-200 pt-4 text-lg font-medium text-gray-900">
                            <span>Total:</span> <span>{formatPrice(total)}</span>
                        </p>
                        <Button onClick={handleCheckout} disabled={placing} className="mt-8 w-full">
                            {placing ? "Placing order..." : "Place Order"}
                        </Button>
                        <p className="mt-4 text-center text-sm">
                            <TextLink to="/cart">Back to cart</TextLink>
                        </p>
                    </Card>
                )}
            </section>
        </div>
    );
}
