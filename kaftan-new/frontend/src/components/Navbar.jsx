import { Link, NavLink, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";

const linkClass = ({ isActive }) => `hover:text-gray-600 ${isActive ? "font-semibold underline" : ""}`;

export default function Navbar() {
    const { userId, role, loading, logout } = useAuth();
    const navigate = useNavigate();

    const handleLogout = async () => {
        await logout();
        navigate("/");
    };

    return (
        <nav className="bg-white shadow-md w-full">
            <div className="flex flex-wrap gap-4 justify-between items-center px-6 py-4 max-w-screen-xl mx-auto">
                <Link to="/" className="text-2xl font-bold">Kaftan Elegance</Link>
                <div className="flex flex-wrap items-center gap-6">
                    <NavLink to="/catalog" className={linkClass}>Catalog</NavLink>
                    {!loading && userId && (
                        <>
                            <NavLink to="/cart" className={linkClass}>Cart</NavLink>
                            {role === "admin" && <NavLink to="/admin" className={linkClass}>Admin</NavLink>}
                            <button type="button" onClick={handleLogout} className="hover:text-gray-600">
                                Log out
                            </button>
                        </>
                    )}
                    {!loading && !userId && (
                        <>
                            <NavLink to="/login" className={linkClass}>Login</NavLink>
                            <NavLink to="/register" className={linkClass}>Register</NavLink>
                        </>
                    )}
                </div>
            </div>
        </nav>
    );
}
