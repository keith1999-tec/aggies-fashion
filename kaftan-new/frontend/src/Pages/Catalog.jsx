import { useEffect, useState, useContext } from "react";
import { AuthContext } from "../contexts/AuthContext";
import { Link } from "react-router-dom"; // For login navigation


export default function Catalog() {
    const [products, setProducts] = useState([]);
    const [loading, setLoading] = useState(true);
    const [cartLoading, setCartLoading] = useState({});
    const [error, setError] = useState(null);
    const { userId, token } = useContext(AuthContext); // Manage Auth State


    useEffect(() => {
       const fetchProducts = async () => {
        try {
            setLoading(true);
            const response = await fetch ("http://localhost:8000/products", {
                headers: {
                    "Accept": "application/json",
                },
            });
            if (!response.ok) {
                throw new Error("Failed to fetch products");
            }
            const data = await response.json();
            setProducts(data);
        } catch (err) {
            setError(err.message);
            console.error("Error fetching products:", err);
        } finally {
            setLoading(false);
        }
       };
       fetchProducts();
    }, []);

    // Function to add product to cart

    const addToCart = async (productId) => {
        if (!userId || !token) {
            alert("Please log in to add items to cart.")
            return;
        } 
        try {
            setCartLoading((prev) => ({ ...prev, [productId]: true}));
            const res = await fetch("http://localhost:8000/cart/add", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json",
                    "Accept": "application/json",
                    "Authorization": `Bearer ${token}`, //Add token for consistence
                },
                body: JSON.stringify({
                    user_id: userId, //Use authenticated user_id
                    product_id: productId,
                    quantity: 1,
                }),
            });
            const data = await res.json();
            if (!res.ok) {
                throw new Error(data.error || "Failed to add to cart");
            }
            alert("Product added to cart!");
        } catch (err) {
            console.error("Error adding to cart:", err);
            alert(`Error: ${err.message}`);
        } finally {
            setCartLoading((prev) => ({ ...prev, [productId]: false }));
        }
    };

    return (
       <div className="p-6">
        <h2 className="text-3xl font-bold mb-6 text-center">Our Kaftans</h2>
        {loading ? (
            <p className="text-center">Loading products...</p>
        ) : error ? (
            <p className="text-center text-red-500">Error: {error}</p>
        ) : products.length === 0 ? (
            <p className="text-center">No products available.</p>
        ) : (
            <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-6">
                {products.map((product) => (
                    <div key={product.id}
                    className="bg-white shadow-lg rounded-xl p-4 flex flex-col items-center">
                        {/*Fallback image if image_url is missing */}
                        <img 
                            src={product.image_url || "https:/via.placeholder.com/150"} 
                            alt={product.name} 
                            className="h-64 w-full object-cover rounded-lg mb-4"
                        />
                        <h3 className="text-lg text-gray-800 font-semibold">${product.name}</h3>
                        <p className="text-gray-600 text-sm mb-2 text-center">
                            {product.description || "No description available."}
                        </p>
                        <p className="text-xl text-gray-600 font-bold mb-4">${product.price}</p>
                        <button
                            onClick={() => addToCart(product.id)}
                            disabled={cartLoading[product.id]}
                            className={`px-4 py-2 bg-black text-white rounded-lg hover:bg-gray-800 ${
                                cartLoading[product.id] ? "opacity-50 cursor-not-allowed" : ""
                            }`}
                        >
                            {cartLoading[product.id] ? "Adding..." : "Add to Cart"}
                        </button>
                    </div>
                ))}
            </div>
        )}
        {!userId && (
            <p className="text-center mt-4">
                <Link to="/login" className="text-blue-500 hover:underline">
                    Log in to add items to your cart
                </Link>
            </p>
        )}
         {!userId && (
            <p className="text-center mt-4">
                <Link to="/register" className="text-blue-500 hover:underline">
                    Register to add items to your cart
                </Link>
            </p>
        )}
       </div>  
    );
}