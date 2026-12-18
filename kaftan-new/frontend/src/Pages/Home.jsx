import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { useAuth } from "../contexts/auth";
import { apiFetch, formatPrice } from "../api";
import ProductImage from "../components/ProductImage";

const NEW_ARRIVALS = 3;

// A soft lattice drawn in CSS, shown in the arch when there's no product photo yet.
const latticeStyle = {
    backgroundImage:
        "repeating-linear-gradient(45deg, rgba(255,255,255,0.18) 0 2px, transparent 2px 22px)," +
        "repeating-linear-gradient(-45deg, rgba(255,255,255,0.18) 0 2px, transparent 2px 22px)",
};

export default function Home() {
    const { userId } = useAuth();
    const [newest, setNewest] = useState([]);

    useEffect(() => {
        // Products come oldest first; show the most recent ones.
        apiFetch("/products?limit=200")
            .then((products) => setNewest(products.slice().reverse()))
            .catch((err) => console.error("Couldn't load products for the home page:", err));
    }, []);

    const featured = newest.find((p) => p.image_url);
    const arrivals = newest.slice(0, NEW_ARRIVALS);

    return (
        <div className="flex-grow flex flex-col">
            {/* Hero: grows to fill the space between the navbar and whatever follows. */}
            <section className="flex-grow flex items-center bg-[#faf6ef]">
                <div className="max-w-screen-xl mx-auto w-full px-6 py-16 grid gap-12 md:grid-cols-2 items-center">
                    <div className="text-center md:text-left">
                        <p className="uppercase tracking-[0.2em] sm:tracking-[0.3em] text-xs sm:text-sm font-medium text-amber-800 mb-4">
                            Welcome to Kaftan Elegance
                        </p>
                        <h1 className="font-serif text-4xl sm:text-5xl lg:text-6xl text-gray-900 leading-tight mb-6">
                            Timeless kaftans, crafted with style and tradition
                        </h1>
                        <p className="text-lg text-gray-600 mb-10 max-w-md mx-auto md:mx-0">
                            Flowing silhouettes for every occasion, from slow mornings at home to evenings out.
                        </p>
                        <div className="flex flex-wrap gap-4 justify-center md:justify-start">
                            <Link to="/catalog" className="px-8 py-3 bg-black text-white rounded-full hover:bg-gray-800">
                                Shop the collection
                            </Link>
                            {userId ? (
                                <Link to="/cart" className="px-8 py-3 rounded-full border border-gray-900 text-gray-900 hover:bg-white">
                                    View your cart
                                </Link>
                            ) : (
                                <Link to="/register" className="px-8 py-3 rounded-full border border-gray-900 text-gray-900 hover:bg-white">
                                    Create an account
                                </Link>
                            )}
                        </div>
                    </div>

                    <div className="flex flex-col items-center">
                        <div className="w-full max-w-64 sm:max-w-sm aspect-[3/4] rounded-t-full overflow-hidden bg-linear-to-b from-amber-200 to-amber-600 shadow-xl ring-8 ring-white">
                            {featured ? (
                                <ProductImage product={featured} className="h-full w-full" />
                            ) : (
                                <div className="h-full w-full" style={latticeStyle} aria-hidden="true" />
                            )}
                        </div>
                        {featured && (
                            <p className="mt-5 text-gray-700">
                                <span className="font-serif text-lg">{featured.name}</span>
                                <span className="mx-2 text-amber-700">·</span>
                                {formatPrice(featured.price)}
                            </p>
                        )}
                    </div>
                </div>
            </section>

            {arrivals.length > 0 && (
                <section className="bg-white">
                    <div className="max-w-screen-xl mx-auto w-full px-6 py-16">
                        <div className="flex items-baseline justify-between mb-8">
                            <h2 className="font-serif text-3xl text-gray-900">New arrivals</h2>
                            <Link to="/catalog" className="text-amber-800 hover:underline">
                                View all →
                            </Link>
                        </div>
                        <div className="grid grid-cols-2 gap-4 sm:gap-8 lg:grid-cols-3">
                            {arrivals.map((product, i) => (
                                // Two per row below the large breakpoint, so the third waits for three columns.
                                <Link key={product.id} to="/catalog" className={`group ${i >= 2 ? "hidden lg:block" : ""}`}>
                                    <div className="overflow-hidden rounded-xl bg-gray-100">
                                        <ProductImage
                                            product={product}
                                            className="aspect-[4/5] w-full transition-transform duration-300 group-hover:scale-105"
                                        />
                                    </div>
                                    <p className="mt-3 sm:mt-4 font-medium text-gray-900">{product.name}</p>
                                    <p className="text-gray-600">{formatPrice(product.price)}</p>
                                </Link>
                            ))}
                        </div>
                    </div>
                </section>
            )}
        </div>
    );
}
