import { useContext, useEffect, useState } from "react";
import { AuthContext } from "../contexts/AuthContext";
import { useNavigate } from "react-router-dom";

export default function Registration() {
    const [email, setEmail] = useState("");
    const [password, setPassword] = useState("");
    const [role, setRole] = useState("user"); // Default role is 'user'
    const [error, setError] = useState(null);
    const [loading, setLoading] = useState(false);
    const [canRegisterAdmin, setCanRegisterAdmin] = useState(false); // New state to control admin registration
    const { login, role: currentUserRole } = useContext(AuthContext);
    const navigate = useNavigate();

    // Check if amdmin registration is allowed
    useEffect(() => {
        const checkAdminRegistration = async () => {
            try {
                const res = await fetch(`${import.meta.env.VITE_API_URL}/admin/check-admins`, {
                    headers: {
                        "Content-Type": "application/json",
                        "Accept": "application/json",
                    },
                });
                if (res.ok) {
                    const data = await res.json();
                    setCanRegisterAdmin(data.can_register_admin); // True if no admins exist
                }
            } catch (err) {
                console.error("Error checking admin registration:", err);
            }
        };
        checkAdminRegistration();
    }, []);

    const handleSubmit = async (e) => {
        e.preventDefault();
        setError(null);
        setLoading(true);
        try {
            // Restrict registration of admin role from frontend
            if (role === "admin" && !canRegisterAdmin && currentUserRole !== "admin") {
                throw new Error("Only admins can register new admin users.");
            }
            const res = await fetch(`${import.meta.env.VITE_API_URL}/register`, {
                method: "POST",
                headers: {
                    "Content-Type": "application/json",
                    "Accept": "application/json",
                },
                credentials: "include", //Receive session cookie
                body: JSON.stringify({ email, password, role }),
            });
            if (!res.ok) {
                const text = await res.text();
                console.error("Registration response:", res.status, text);
                try {
                    const data = JSON.parse(text);
                    throw new Error(data.error || `HTTP ${res.status}: ${text}`);
                } catch (jsonErr) {
                    throw new Error(`HTTP ${res.status}: ${text || "No response body"}`);
                }
            }
            const data = await res.json();
            //Optional: auto-login after registration
            await login(email, password);
            navigate(currentUserRole === "admin" ? "/admin" : "/catalog"); // Redirect based on role
        } catch (err) {
            console.error("Registration error:", err);
            setError(err.message || "Failed to register");
        } finally {
            setLoading(false);
        }
    };

    

    return (
        <div className="p-6 max-w-md mx-auto">
            <h2 className="text-2xl font-bold mb-4">Register</h2>
            {error && <p className="text-red-500 mb-4">{error}</p>}
            <form onSubmit={handleSubmit}>
                <div className="mb-4">
                    <label className="block text-gray-700">Email</label>
                    <input 
                        type="email"
                        value={email}
                        onChange={(e) => setEmail(e.target.value)}
                        className="w-full p-2 border rounded"
                        required 
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Password</label>
                    <input 
                        type="password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full p-2 border rounded" 
                        required
                    />
                </div>
                <div className="mb-4">
                    <label className="block text-gray-700">Role</label>
                    <select 
                        value={role}
                        onChange={(e) => setRole(e.target.value)}
                        className="w-full p-2 border rounded"
                        required
                    >
                        <option value="user">User</option>
                        {(canRegisterAdmin || currentUserRole=== "admin") && (<option value="admin">Admin</option>)}
                    </select>
                </div>
                <button
                    type="submit"
                    disabled={loading}
                    className={`w-full p-2 bg-black text-white rounded ${
                        loading ? "opacity-50 cursor-not-allowed" : "hover:bg-gray-800"
                    }`}               
                >
                    {loading ? "Registering..." : "Register"}
                </button>
            </form>
            
        </div>
    );
}