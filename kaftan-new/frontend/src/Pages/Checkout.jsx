export default function Checkout() {
    const handleCheckout = async () => {
        try {
            const res = await fetch("http://localhost:8000/checkout/guest123", {
                method: "POST",
            });

            if (!res.ok) {
                throw new Error("Checkout Failed");
            }

            const order = await res.json();
            alert(`Order placed! Order ID: ${order.id}, Total: $${order.total}`);
        } catch (err) {
            console.error("Checkout error:", err);
            alert("Something went wrong during checkout");
        }
    };

    return (
        <div className="p-8">
            <h1 className="text-2xl font-bold mb-4">Checkout</h1>
            <p className="text-gray-600 mb-4">Review your items and place the order.</p>
            <button
                onClick={handleCheckout}
                className="px-6 py-3 bg-black text-white rounded-lg hover:bg-gray-800"
            >
                Place Order
            </button>
        </div>
    )
}