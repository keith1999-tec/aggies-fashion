import {useContext, useState, useEffect} from "react";
import {AuthContext} from "../contexts/AuthContext";
import {useNavigate} from "react-router-dom";

export default function AdminPage() {
    const {userId, role} = useContext(AuthContext);
    const [products, setProducts] = useState([]);
    const navigate = useNavigate();
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState(null);
    const [name, setName] = useState("");
    const [price, setPrice] = useState("");
    const [description, setDescription] = useState("");
    const [size, setSize] = useState("");
    const [color, setColor] = useState("");
    const [image, setImage] = useState(null);
    const [inStock, setInStock] = useState(true);

    useEffect(() => {
        console.log("API URL:", import.meta.env.VITE_API_URL);
        if (!userId) {
            navigate("/login");
            return;
        } 
        if (role !== "admin") {
            setError("Access denied. Admins only.");
            navigate("/catalog"); // Redirect non-admin users
            return;
        }

        const fetchProducts = async () => {
            try {
                const response = await fetch(`${import.meta.env.VITE_API_URL}/admin/products`, {
                    headers: {
                        "Content-Type": "application/json",
                        "Accept": "application/json",
                    },
                    credentials: "include",
                });
                if (!response.ok) {
                    const text = await response.text();
                    console.error("Fetching products:", response.status, text);
                    try {
                        const errorData = JSON.parse(text);
                        throw new Error(errorData.error || `HTTP ${response.status}: ${text}`);
                    } catch (jsonError) {
                        throw new Error(`HTTP ${response.status}: ${text}` || "No response body");
                    }
                }
                const data = await response.json();
                setProducts(data);
                setLoading(false);
            } catch (err) {
                console.error("Error fetching products:", err);
                setError(err.message || "Failed to fetch products");
                setLoading(false);
            }
        };
        fetchProducts();
    }, [userId]);

    const handleAddProduct = async (e) => {
        e.preventDefault();
        setError(null);
        setLoading(true);
        try {
           const priceValue = parseFloat(price);
           const inStockValue = parseInt(inStock, 10);
           if (isNaN(priceValue) || priceValue <= 0 || isNaN(inStockValue) || inStockValue < 0) {
               throw new Error("Price must be a valid number and In Stock must be a valid integer");
           }

           const formData = new FormData();
           formData.append("name", name);
           formData.append("price", priceValue);
           formData.append("description", description);
           formData.append("size", size);
           formData.append("color", color);
           formData.append("in_stock", inStockValue);
           if (image) {
               formData.append("image", image);
           }


            const response = await fetch(`${import.meta.env.VITE_API_URL}/admin/products/add`, {
                method: "POST",
                body: formData,
                credentials: "include",
            });
            if (!response.ok) {
                const text = await response.text();
                console.error("Adding product:", response.status, text);
                try {
                    const errorData = JSON.parse(text);
                    throw new Error(errorData.error || `HTTP ${response.status}: ${text}`);
                } catch (jsonError) {
                    throw new Error(`HTTP ${response.status}: ${text}` || "No response body");
                }
            }
            const newProduct = await response.json();
            setProducts([...products, newProduct]);
            setName("");
            setPrice("");
            setDescription("");
            setImage(null);
            setSize("");
            setInStock("");
            setLoading(false);
        } catch (err) {
            console.error("Error adding product:", err);
            setError(err.message || "Failed to add product");
            setLoading(false);
        }
    };
    const handleDeleteProduct = async (productId) => {
        try {
            const response = await fetch(`${import.meta.env.VITE_API_URL}/admin/products/${productId}`, {
                method: "DELETE",
                credentials: "include",
            });
            if (!response.ok) {
                const text = await response.text();
                console.error("Deleting product:", response.status, text);
                try {
                    const errorData = JSON.parse(text);
                    throw new Error(errorData.error || `HTTP ${response.status}: ${text}`);
                } catch (jsonError) {
                    throw new Error(`HTTP ${response.status}: ${text}` || "No response body");
                }
            }
            setProducts(products.filter(product => product.id !== productId));
        } catch (err) {
            console.error("Error deleting product:", err);
            setError(err.message || "Failed to delete product");
        }
    };

    return (
        <div className="p-6">
            <h2 className="text-3xl font-bold mb-6 text-center">Admin Panel</h2>
            {error && <p className="text-red-500">{error}</p>}
            <form onSubmit={handleAddProduct} className="mb-8 max-w-md mx-auto">
                <div className="mb-4">
                    <label className="block text-gray-700">Name</label>
                    <input 
                        type="text"
                        value={name}
                        onChange={(e) => setName(e.target.value)}
                        className="w-full p-2 border rounded"
                        required
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Price</label>
                    <input 
                        type="text"
                        value={price}
                        onChange={(e) => setPrice(e.target.value)}
                        className="w-full p-2 border rounded"
                        required 
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">In Stock</label>
                    <input 
                        type="number"
                        value={inStock}
                        onChange={(e) => setInStock(e.target.value)}
                        className="w-full p-2 border rounded"
                        required 
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Size</label>
                    <input 
                        type="text"
                        value={size}
                        onChange={(e) => setSize(e.target.value)}
                        className="w-full p-2 border rounded"
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Color</label>
                    <input 
                        type="text"
                        value={color}
                        onChange={(e) => setColor(e.target.value)}
                        className="w-full p-2 border rounded"
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Description</label>
                    <textarea 
                        value={description}
                        onChange={(e) => setDescription(e.target.value)}
                        className="w-full p-2 border rounded" 
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Image</label>
                    <input 
                        type="file"
                        onChange={(e) => setPrice(e.target.value[0])}
                        className="w-full p-2 border rounded"
                    />
                </div>
                <button 
                    type="submit"
                    disabled={loading}
                    className={`w-full bg-blue-500 text-white p-2 rounded ${loading ? "opacity-50 cursor-not-allowed" : "hover:bg-blue-600"}`}
                >
                    {loading ? "Adding..." : "Add Product"}
                </button>

            </form>
            <h3 className="text-2xl font-bold mb-4 text-center">Manage Products</h3>
            {loading ? (
                <p>Loading products...</p>
            ) : (
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                    {products.map(product => (
                        <div key={product.id} className="bg-white shadow-lg rounded-xl p-4 flex flex-col items-center">
                            <img src={product.image_url} alt={product.name} className="h-64 w-full object-cover rounded-lg mb-4" />
                            <h4 className="text-xl text-gray-800 font-semibold mb-2">{product.name}</h4>
                            <p className="text-xl text-gray-600 font-bold mb-4">${product.price}</p>
                            <p className="text-gray-600 text-sm mb-2 text-center">{product.description}</p>
                            <button
                                onClick={() => handleDeleteProduct(product.id)}
                                className="mt-auto bg-red-500 text-white px-4 py-2 rounded hover:bg-red-600"
                            > Delete
                            </button>
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}