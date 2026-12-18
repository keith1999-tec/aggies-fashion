import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";
import { apiFetch } from "../api";
import { Alert, Button, Field, FormPage, Input, Select, TextLink } from "../components/ui";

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
        <FormPage
            eyebrow={adminCreatingAccount ? "Admin" : "Join us"}
            title={adminCreatingAccount ? "Create an account" : "Register"}
            footer={!userId && <>Already have an account? <TextLink to="/login">Log in</TextLink></>}
        >
            {userId && !adminCreatingAccount && (
                <Alert tone="info" className="mb-6">You're already logged in.</Alert>
            )}
            {error && <Alert className="mb-6">{error}</Alert>}
            <form onSubmit={handleSubmit} className="space-y-5">
                <Field id="reg-email" label="Email">
                    <Input
                        id="reg-email"
                        type="email"
                        autoComplete="email"
                        value={email}
                        onChange={(e) => setEmail(e.target.value)}
                        required
                    />
                </Field>
                <Field id="reg-password" label="Password" hint={`At least ${MIN_PASSWORD_LENGTH} characters.`}>
                    <Input
                        id="reg-password"
                        type="password"
                        autoComplete="new-password"
                        minLength={MIN_PASSWORD_LENGTH}
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        required
                    />
                </Field>
                {showRolePicker && (
                    <Field id="reg-role" label="Role">
                        <Select id="reg-role" value={role} onChange={(e) => setRole(e.target.value)}>
                            <option value="user">User</option>
                            <option value="admin">Admin</option>
                        </Select>
                    </Field>
                )}
                <Button type="submit" disabled={loading} className="w-full">
                    {loading ? "Registering..." : "Register"}
                </Button>
            </form>
        </FormPage>
    );
}
