import { Link } from "react-router-dom";

export default function Home() {
    return (
        <div className="flex flex-col items-center justify-center min-h-[70vh] w-full bg-gray-50 px-6 text-center">
            <h1 className="text-4xl text-yellow-600 font-bold mb-4">Welcome to Kaftan Elegance</h1>
            <p className="text-lg text-yellow-600 mb-8">Discover timeless kaftans crafted with style and tradition.</p>
            <Link to="/catalog" className="px-6 py-3 bg-black text-white rounded-xl hover:bg-gray-800">
                Shop Now
            </Link>
        </div>
    );
}
