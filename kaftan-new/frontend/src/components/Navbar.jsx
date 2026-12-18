import { Link, NavLink, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";

const linkClass = ({ isActive }) =>
    "underline-offset-8 decoration-2 decoration-amber-600 transition-colors " +
    (isActive ? "text-gray-900 underline" : "text-gray-600 hover:text-gray-900");

export default function Navbar() {
    const { userId, role, loading, logout } = useAuth();
    const navigate = useNavigate();

    const handleLogout = async () => {
        await logout();
        navigate("/");
    };

    return (
        <nav className="bg-white border-b border-gray-200 w-full">
            <div className="flex flex-wrap gap-x-6 gap-y-3 justify-between items-center px-6 py-4 max-w-screen-xl mx-auto">
                <Link to="/" className="font-serif text-2xl text-gray-900">Kaftan Elegance</Link>
                <div className="flex flex-wrap items-center gap-x-6 gap-y-2 text-sm font-medium">
                    <NavLink to="/catalog" className={linkClass}>Catalog</NavLink>
                    {!loading && userId && (
                        <>
                            <NavLink to="/cart" className={linkClass}>Cart</NavLink>
                            {role === "admin" && <NavLink to="/admin" className={linkClass}>Admin</NavLink>}
                            <button
                                type="button"
                                onClick={handleLogout}
                                className="rounded-full border border-gray-300 px-4 py-1.5 text-gray-700 hover:border-gray-900 hover:text-gray-900"
                            >
                                Log out
                            </button>
                        </>
                    )}
                    {!loading && !userId && (
                        <>
                            <NavLink to="/login" className={linkClass}>Login</NavLink>
                            <NavLink
                                to="/register"
                                className="rounded-full bg-gray-900 px-4 py-1.5 text-white hover:bg-gray-700"
                            >
                                Register
                            </NavLink>
                        </>
                    )}
                </div>
            </div>
        </nav>
    );
}
