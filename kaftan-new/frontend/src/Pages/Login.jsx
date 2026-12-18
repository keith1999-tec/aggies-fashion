import { useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";
import { useAuth } from "../contexts/auth";
import { Alert, Button, Field, FormPage, Input, TextLink } from "../components/ui";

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
        <FormPage
            eyebrow="Welcome back"
            title="Log in"
            footer={<>New here? <TextLink to="/register">Create an account</TextLink></>}
        >
            {error && <Alert className="mb-6">{error}</Alert>}
            <form onSubmit={handleSubmit} className="space-y-5">
                <Field id="login-email" label="Email">
                    <Input
                        id="login-email"
                        type="email"
                        autoComplete="email"
                        value={email}
                        onChange={(e) => setEmail(e.target.value)}
                        required
                    />
                </Field>
                <Field id="login-password" label="Password">
                    <Input
                        id="login-password"
                        type="password"
                        autoComplete="current-password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        required
                    />
                </Field>
                <Button type="submit" disabled={submitting} className="w-full">
                    {submitting ? "Logging in..." : "Log in"}
                </Button>
            </form>
        </FormPage>
    );
}
