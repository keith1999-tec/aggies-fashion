import { Routes, Route, Navigate, useLocation } from "react-router-dom";
import { useAuth } from "./contexts/auth";
import Home from "./Pages/Home";
import Catalog from "./Pages/Catalog";
import Cart from "./Pages/Cart";
import Checkout from "./Pages/Checkout";
import Navbar from "./components/Navbar";
import Footer from "./components/Footer";
import Login from "./Pages/Login";
import Registration from "./Pages/registration";
import AdminPage from "./Pages/AdminPage";

/** Renders children only for logged-in users (and admins, if adminOnly). */
function Protected({ adminOnly = false, children }) {
    const { userId, role, loading } = useAuth();
    const location = useLocation();
    if (loading) {
        return <p className="p-8 text-center text-gray-600">Loading...</p>;
    }
    if (!userId) {
        return <Navigate to="/login" replace state={{ from: location.pathname }} />;
    }
    if (adminOnly && role !== "admin") {
        return <Navigate to="/catalog" replace />;
    }
    return children;
}

export default function App() {
    return (
        <div className="min-h-screen flex flex-col w-full">
            <Navbar />
            {/* Flex column so a page (the home page) can stretch to fill the space above the footer;
                *:w-full keeps every other page sized as before. */}
            <main className="flex-grow w-full flex flex-col *:w-full">
                <Routes>
                    <Route path="/" element={<Home />} />
                    <Route path="/catalog" element={<Catalog />} />
                    <Route path="/cart" element={<Protected><Cart /></Protected>} />
                    <Route path="/checkout" element={<Protected><Checkout /></Protected>} />
                    <Route path="/register" element={<Registration />} />
                    <Route path="/login" element={<Login />} />
                    <Route path="/admin" element={<Protected adminOnly><AdminPage /></Protected>} />
                    <Route path="*" element={<Navigate to="/" replace />} />
                </Routes>
            </main>
            <Footer />
        </div>
    );
}
