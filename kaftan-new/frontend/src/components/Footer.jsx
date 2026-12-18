import { Link } from "react-router-dom";

export default function Footer() {
    return (
        <footer className="w-full bg-cream border-t border-amber-900/10 text-sm text-gray-600">
            <div className="max-w-screen-xl mx-auto px-6 py-10 flex flex-col sm:flex-row gap-6 items-center sm:items-start justify-between text-center sm:text-left">
                <div>
                    <Link to="/" className="font-serif text-xl text-gray-900">Kaftan Elegance</Link>
                    <p className="mt-1">Timeless kaftans, crafted with style and tradition.</p>
                </div>
                <div className="flex gap-6">
                    <Link to="/catalog" className="hover:text-gray-900">Shop</Link>
                    <Link to="/cart" className="hover:text-gray-900">Cart</Link>
                </div>
            </div>
            <div className="border-t border-amber-900/10">
                <p className="max-w-screen-xl mx-auto px-6 py-4 text-center text-gray-500">
                    &copy; {new Date().getFullYear()} Kaftan Elegance. All rights reserved.
                </p>
            </div>
        </footer>
    );
}
