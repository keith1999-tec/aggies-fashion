import { useEffect, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";
import { apiFetch } from "../api";

const MIN_PASSWORD_LENGTH = 8;

export default function Registration() {
    const [email, setEmail] = useState("");
    const [password, setPassword] = useState("");
    const [role, setRole] = useState("user");
    const [error, setError] = useState(null);
    const [loading, setLoading] = useState(false);
    const [canRegisterAdmin, setCanRegisterAdmin] = useState(false); // true only while no admin exists
    const { login, userId, role: currentUserRole } = useAuth();
    const navigate = useNavigate();
    const adminCreatingAccount = currentUserRole === "admin";
    const showRolePicker = canRegisterAdmin || adminCreatingAccount;

    useEffect(() => {
        apiFetch("/admin/check-admins")
            .then((data) => setCanRegisterAdmin(Boolean(data.can_register_admin)))
            .catch((err) => console.error("Error checking admin registration:", err));
    }, []);

    const handleSubmit = async (e) => {
        e.preventDefault();
        setError(null);
        if (password.length < MIN_PASSWORD_LENGTH) {
            setError(`Password must be at least ${MIN_PASSWORD_LENGTH} characters.`);
            return;
        }
        setLoading(true);
        try {
            await apiFetch("/register", {
                method: "POST",
                body: { email, password, role: showRolePicker ? role : "user" },
            });
            if (adminCreatingAccount) {
                // An admin made an account for someone else: stay logged in as the admin.
                navigate("/admin");
                return;
            }
            const { role: newRole } = await login(email, password);
            navigate(newRole === "admin" ? "/admin" : "/catalog");
        } catch (err) {
            setError(err.message || "Failed to register");
        } finally {
            setLoading(false);
        }
    };

    return (
        <div className="p-6 max-w-md mx-auto">
            <h2 className="text-2xl font-bold mb-4">{adminCreatingAccount ? "Create an account" : "Register"}</h2>
            {userId && !adminCreatingAccount && (
                <p className="text-gray-600 mb-4">You're already logged in.</p>
            )}
            {error && <p className="text-red-600 mb-4">{error}</p>}
            <form onSubmit={handleSubmit}>
                <div className="mb-4">
                    <label htmlFor="reg-email" className="block text-gray-700">Email</label>
                    <input
                        id="reg-email"
                        type="email"
                        autoComplete="email"
                        value={email}
                        onChange={(e) => setEmail(e.target.value)}
                        className="w-full p-2 border rounded"
                        required
                    />
                </div>
                <div className="mb-4">
                    <label htmlFor="reg-password" className="block text-gray-700">Password</label>
                    <input
                        id="reg-password"
                        type="password"
                        autoComplete="new-password"
                        minLength={MIN_PASSWORD_LENGTH}
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full p-2 border rounded"
                        required
                    />
                    <p className="text-sm text-gray-500 mt-1">At least {MIN_PASSWORD_LENGTH} characters.</p>
                </div>
                {showRolePicker && (
                    <div className="mb-4">
                        <label htmlFor="reg-role" className="block text-gray-700">Role</label>
                        <select
                            id="reg-role"
                            value={role}
                            onChange={(e) => setRole(e.target.value)}
                            className="w-full p-2 border rounded"
                        >
                            <option value="user">User</option>
                            <option value="admin">Admin</option>
                        </select>
                    </div>
                )}
                <button
                    type="submit"
                    disabled={loading}
                    className="w-full p-2 bg-black text-white rounded hover:bg-gray-800 disabled:opacity-50"
                >
                    {loading ? "Registering..." : "Register"}
                </button>
            </form>
            {!userId && (
                <p className="mt-4 text-center text-gray-600">
                    Already have an account? <Link to="/login" className="text-blue-600 hover:underline">Log in</Link>
                </p>
            )}
        </div>
    );
}
