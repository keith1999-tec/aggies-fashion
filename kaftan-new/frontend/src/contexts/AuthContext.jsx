import { useCallback, useEffect, useMemo, useState } from "react";
import { AuthContext } from "./auth";
import { apiFetch } from "../api";

export const AuthProvider = ({ children }) => {
    const [userId, setUserId] = useState(null);
    const [role, setRole] = useState(null);
    // True until we know whether the visitor already has a session. Pages that need a
    // login must wait for this, or a page refresh would bounce them to /login.
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        apiFetch("/verify-session")
            .then((data) => {
                setUserId(data.user_id);
                setRole(data.role);
            })
            .catch(() => {
                setUserId(null);
                setRole(null);
            })
            .finally(() => setLoading(false));
    }, []);

    /** Logs in and returns { userId, role }. Throws with a readable message on failure. */
    const login = useCallback(async (email, password) => {
        const data = await apiFetch("/login", { method: "POST", body: { email, password } });
        setUserId(data.user_id);
        setRole(data.role);
        return { userId: data.user_id, role: data.role };
    }, []);

    const logout = useCallback(async () => {
        try {
            await apiFetch("/logout", { method: "POST" });
        } catch (err) {
            console.error("Logout error:", err);
        }
        setUserId(null);
        setRole(null);
    }, []);

    const value = useMemo(() => ({ userId, role, loading, login, logout }), [userId, role, loading, login, logout]);
    return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
};
