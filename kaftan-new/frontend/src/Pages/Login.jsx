import { useState } from "react";
import { Link, useLocation, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";

export default function Login() {
    const [email, setEmail] = useState("");
    const [password, setPassword] = useState("");
    const [error, setError] = useState(null);
    const [submitting, setSubmitting] = useState(false);
    const { login } = useAuth();
    const navigate = useNavigate();
    const location = useLocation();

    const handleSubmit = async (e) => {
        e.preventDefault();
        setError(null);
        setSubmitting(true);
        try {
            // Use the role returned by login: the context value isn't updated until the next render.
            const { role } = await login(email, password);
            const from = location.state?.from;
            navigate(from || (role === "admin" ? "/admin" : "/catalog"), { replace: true });
        } catch (err) {
            setError(err.message || "Failed to log in. Please check your credentials.");
        } finally {
            setSubmitting(false);
        }
    };

    return (
        <div className="p-6 max-w-md mx-auto">
            <h2 className="text-2xl font-bold mb-4">Login</h2>
            {error && <p className="text-red-600 mb-4">{error}</p>}
            <form onSubmit={handleSubmit}>
                <div className="mb-4">
                    <label htmlFor="login-email" className="block text-gray-700">Email</label>
                    <input
                        id="login-email"
                        type="email"
                        autoComplete="email"
                        value={email}
                        onChange={(e) => setEmail(e.target.value)}
                        className="w-full p-2 border rounded"
                        required
                    />
                </div>
                <div className="mb-4">
                    <label htmlFor="login-password" className="block text-gray-700">Password</label>
                    <input
                        id="login-password"
                        type="password"
                        autoComplete="current-password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full p-2 border rounded"
                        required
                    />
                </div>
                <button
                    type="submit"
                    disabled={submitting}
                    className="w-full p-2 bg-black text-white rounded hover:bg-gray-800 disabled:opacity-50"
                >
                    {submitting ? "Logging in..." : "Login"}
                </button>
            </form>
            <p className="mt-4 text-center text-gray-600">
                New here? <Link to="/register" className="text-blue-600 hover:underline">Create an account</Link>
            </p>
        </div>
    );
}
