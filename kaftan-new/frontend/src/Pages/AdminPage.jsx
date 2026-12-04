import { useEffect, useRef, useState } from "react";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";

const EMPTY_FORM = { name: "", price: "", inStock: "", size: "", color: "", description: "" };

// Access control lives in App.jsx (<Protected adminOnly>) and, more importantly, on the server.
export default function AdminPage() {
    const [products, setProducts] = useState([]);
    const [listLoading, setListLoading] = useState(true);
    const [submitting, setSubmitting] = useState(false);
    const [error, setError] = useState(null);
    const [notice, setNotice] = useState(null);
    const [form, setForm] = useState(EMPTY_FORM);
    const [image, setImage] = useState(null);
    const fileInput = useRef(null);

    useEffect(() => {
        apiFetch("/admin/products")
            .then(setProducts)
            .catch((err) => setError(err.message || "Failed to fetch products"))
            .finally(() => setListLoading(false));
    }, []);

    const update = (field) => (e) => setForm((prev) => ({ ...prev, [field]: e.target.value }));

    const handleAddProduct = async (e) => {
        e.preventDefault();
        setError(null);
        setNotice(null);

        const priceValue = Number(form.price);
        const stockValue = Number(form.inStock);
        if (!Number.isFinite(priceValue) || priceValue <= 0) {
            setError("Price must be a number greater than 0.");
            return;
        }
        if (!Number.isInteger(stockValue) || stockValue < 0) {
            setError("In stock must be a whole number (0 or more).");
            return;
        }

        const formData = new FormData();
        formData.append("name", form.name);
        formData.append("price", priceValue.toFixed(2));
        formData.append("in_stock", String(stockValue));
        formData.append("description", form.description);
        formData.append("size", form.size);
        formData.append("color", form.color);
        if (image) {
            formData.append("image", image);
        }

        setSubmitting(true);
        try {
            const newProduct = await apiFetch("/admin/products/add", { method: "POST", body: formData });
            setProducts((prev) => [...prev, newProduct]);
            setForm(EMPTY_FORM);
            setImage(null);
            if (fileInput.current) fileInput.current.value = "";
            setNotice(`Added "${newProduct.name}".`);
        } catch (err) {
            setError(err.message || "Failed to add product");
        } finally {
            setSubmitting(false);
        }
    };

    const handleDeleteProduct = async (product) => {
        if (!window.confirm(`Delete "${product.name}"? This can't be undone.`)) return;
        setError(null);
        setNotice(null);
        try {
            await apiFetch(`/admin/products/${product.id}`, { method: "DELETE" });
            setProducts((prev) => prev.filter((p) => p.id !== product.id));
        } catch (err) {
            setError(err.message || "Failed to delete product");
        }
    };

    const field = (id, label, input) => (
        <div className="mb-4">
            <label htmlFor={id} className="block text-gray-700">{label}</label>
            {input}
        </div>
    );

    return (
        <div className="p-6 max-w-screen-xl mx-auto">
            <h2 className="text-3xl font-bold mb-6 text-center">Admin Panel</h2>
            {error && <p className="text-red-600 text-center mb-4">{error}</p>}
            {notice && <p className="text-green-700 text-center mb-4">{notice}</p>}

            <form onSubmit={handleAddProduct} className="mb-8 max-w-md mx-auto">
                {field("p-name", "Name",
                    <input id="p-name" type="text" value={form.name} onChange={update("name")} className="w-full p-2 border rounded" required maxLength={255} />)}
                {field("p-price", "Price",
                    <input id="p-price" type="number" min="0.01" step="0.01" value={form.price} onChange={update("price")} className="w-full p-2 border rounded" required />)}
                {field("p-stock", "In Stock",
                    <input id="p-stock" type="number" min="0" step="1" value={form.inStock} onChange={update("inStock")} className="w-full p-2 border rounded" required />)}
                {field("p-size", "Size",
                    <input id="p-size" type="text" value={form.size} onChange={update("size")} className="w-full p-2 border rounded" maxLength={50} />)}
                {field("p-color", "Color",
                    <input id="p-color" type="text" value={form.color} onChange={update("color")} className="w-full p-2 border rounded" maxLength={50} />)}
                {field("p-description", "Description",
                    <textarea id="p-description" value={form.description} onChange={update("description")} className="w-full p-2 border rounded" maxLength={1000} />)}
                {field("p-image", "Image",
                    <input
                        id="p-image"
                        ref={fileInput}
                        type="file"
                        accept=".jpg,.jpeg,.png,.webp,.gif"
                        onChange={(e) => setImage(e.target.files?.[0] ?? null)}
                        className="w-full p-2 border rounded"
                    />)}
                <button
                    type="submit"
                    disabled={submitting}
                    className="w-full bg-blue-600 text-white p-2 rounded hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed"
                >
                    {submitting ? "Adding..." : "Add Product"}
                </button>
            </form>

            <h3 className="text-2xl font-bold mb-4 text-center">Manage Products</h3>
            {listLoading ? (
                <p className="text-center">Loading products...</p>
            ) : products.length === 0 ? (
                <p className="text-center">No products yet.</p>
            ) : (
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                    {products.map((product) => (
                        <div key={product.id} className="bg-white shadow-lg rounded-xl p-4 flex flex-col items-center">
                            <ProductImage product={product} className="h-64 w-full rounded-lg mb-4" />
                            <h4 className="text-xl text-gray-800 font-semibold mb-2">{product.name}</h4>
                            <p className="text-xl text-gray-600 font-bold mb-1">{formatPrice(product.price)}</p>
                            <p className="text-gray-500 text-sm mb-2">In stock: {Number(product.in_stock)}</p>
                            <p className="text-gray-600 text-sm mb-4 text-center">{product.description}</p>
                            <button
                                type="button"
                                onClick={() => handleDeleteProduct(product)}
                                className="mt-auto bg-red-600 text-white px-4 py-2 rounded hover:bg-red-700"
                            >
                                Delete
                            </button>
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}
