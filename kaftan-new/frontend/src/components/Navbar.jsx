import { Link } from "react-router-dom";

export default function Navbar() {
    return (
        <nav className="bg-white shadow-md w-full">
            <div className="flex justify-between items-center px-6 py-4 max-w-screen-xl mx-auto">
                 <h1 className="text-2xl font-bold">Kaftan Elegance</h1>
                <div className="space-x-6">
                    <Link to = "/" className="hover:text-gray-600">Home</Link>
                    <Link to = "/catalog" className="hover:text-gray-600">Catalog</Link>
                    <Link to = "/cart" className="hover:text-gray-600">Cart</Link>
                    <Link to = "/checkout" className="hover:text-gray-600">Checkout</Link>
                    <Link to = "/admin" className="hover:text-gray-600">AdminPage</Link>
                    <Link to = "/login" className="hover:text-gray-600">Login</Link>
                    <Link to = "/register" className="hover:text-gray-600">Register</Link>
                 </div>
            </div>
           
        </nav>
    );
}