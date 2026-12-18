import { useEffect, useRef, useState } from "react";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";
import { Alert, Button, Card, Field, Input, Loading, PageHeader, Textarea } from "../components/ui";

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

    return (
        <div>
            <PageHeader eyebrow="Admin" title="Admin Panel">
                Add new pieces to the collection and manage what's for sale.
            </PageHeader>
            <section className="max-w-screen-xl mx-auto px-6 py-12 sm:py-16">
                {error && <Alert className="mb-8">{error}</Alert>}
                {notice && <Alert tone="success" className="mb-8">{notice}</Alert>}

                <div className="grid gap-10 lg:grid-cols-[24rem_1fr] items-start">
                    <Card as="form" onSubmit={handleAddProduct} className="p-6 sm:p-8 space-y-5">
                        <h2 className="font-serif text-2xl text-gray-900">Add a product</h2>
                        <Field id="p-name" label="Name">
                            <Input id="p-name" type="text" value={form.name} onChange={update("name")} required maxLength={255} />
                        </Field>
                        <div className="grid grid-cols-2 gap-4">
                            <Field id="p-price" label="Price">
                                <Input id="p-price" type="number" min="0.01" step="0.01" value={form.price} onChange={update("price")} required />
                            </Field>
                            <Field id="p-stock" label="In Stock">
                                <Input id="p-stock" type="number" min="0" step="1" value={form.inStock} onChange={update("inStock")} required />
                            </Field>
                            <Field id="p-size" label="Size">
                                <Input id="p-size" type="text" value={form.size} onChange={update("size")} maxLength={50} />
                            </Field>
                            <Field id="p-color" label="Color">
                                <Input id="p-color" type="text" value={form.color} onChange={update("color")} maxLength={50} />
                            </Field>
                        </div>
                        <Field id="p-description" label="Description">
                            <Textarea id="p-description" rows={3} value={form.description} onChange={update("description")} maxLength={1000} />
                        </Field>
                        <Field id="p-image" label="Image" hint="JPG, PNG, WebP or GIF, up to 10 MB.">
                            <Input
                                id="p-image"
                                ref={fileInput}
                                type="file"
                                accept=".jpg,.jpeg,.png,.webp,.gif"
                                onChange={(e) => setImage(e.target.files?.[0] ?? null)}
                                className="text-sm text-gray-600 file:mr-4 file:rounded-full file:border-0 file:bg-cream file:px-4 file:py-1.5 file:text-sm file:font-medium file:text-amber-900 hover:file:bg-amber-100"
                            />
                        </Field>
                        <Button type="submit" disabled={submitting} className="w-full">
                            {submitting ? "Adding..." : "Add Product"}
                        </Button>
                    </Card>

                    <div>
                        <div className="flex items-baseline justify-between mb-4">
                            <h2 className="font-serif text-2xl text-gray-900">Manage Products</h2>
                            {!listLoading && <p className="text-sm text-gray-500">{products.length} in the shop</p>}
                        </div>
                        {listLoading ? (
                            <Loading>Loading products...</Loading>
                        ) : products.length === 0 ? (
                            <p className="py-16 text-center text-gray-600">No products yet. Add your first one.</p>
                        ) : (
                            <ul className="divide-y divide-gray-200 border-y border-gray-200">
                                {products.map((product) => {
                                    const details = [product.size, product.color].filter(Boolean).join(" · ");
                                    const stock = Number(product.in_stock);
                                    return (
                                        <li key={product.id} className="flex items-start gap-4 sm:gap-6 py-5">
                                            <ProductImage product={product} className="h-24 w-20 shrink-0 rounded-lg" />
                                            <div className="flex-grow min-w-0">
                                                <div className="flex flex-wrap items-baseline justify-between gap-x-4">
                                                    <h3 className="font-serif text-lg text-gray-900">{product.name}</h3>
                                                    <p className="font-medium text-gray-900">{formatPrice(product.price)}</p>
                                                </div>
                                                <p className="text-sm text-gray-500">
                                                    <span className={stock <= 0 ? "text-red-700" : ""}>In stock: {stock}</span>
                                                    {details && <span className="text-amber-800"> · {details}</span>}
                                                </p>
                                                {product.description && (
                                                    <p className="mt-1 text-sm text-gray-600">{product.description}</p>
                                                )}
                                            </div>
                                            <Button variant="danger" size="sm" onClick={() => handleDeleteProduct(product)} className="shrink-0">
                                                Delete
                                            </Button>
                                        </li>
                                    );
                                })}
                            </ul>
                        )}
                    </div>
                </div>
            </section>
        </div>
    );
}
