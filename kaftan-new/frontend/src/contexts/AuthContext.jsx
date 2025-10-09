import { useState, useEffect } from "react";
import { AuthContext } from "./AuthContext";

export const AuthProvider = ({ children }) => {
    const [userId, setUserId] = useState(null);
    const [role, setRole] = useState(null); // New state for user role

    useEffect(() => {
        //check session on mount
        const checkSession = async () => {
            try {
                const res = await fetch(`${import.meta.env.VITE_API_URL}/verify-session`, {
                    headers: {
                        "Content-Type": "application/json",
                        "Accept": "application/json",
                    },
                    credentials: "include", // Send session cookie
                });
                if(res.ok) {
                    const data = await res.json();
                    if (data.user_id && data.role) {
                        setUserId(data.user_id);
                        setRole(data.role); // Set user role from response
                    } else {
                        setUserId(null);
                        setRole(null); // Clear role if no user_id
                    }
                } else {
                    setUserId(null);
                    setRole(null); // Clear role on bad response
                }
            } catch (err) {
                console.error("Error checking session:", err);
                setUserId(null);
                setRole(null); // Clear role on error
            }
        };
        checkSession();
    }, []);
    const login = async (email, password) => {
        try {
            const res = await fetch(`${import.meta.env.VITE_API_URL}/login`, {
                method: "POST",
                headers: {
                    "Content-Type": "application/json",
                    "Accept": "application/json",
                },
                credentials: "include", //Receive session cookie
                body: JSON.stringify({ email, password }),
            });
            let data;
            try {
                data = await res.json();
            } catch (jsonErr) {
                console.error("Failed to parse JSON:", jsonErr);
                throw new Error(`Login faild: Invalid response format (Status: ${res.status})`);
            }

            console.log("Login response:", res.status, data);
            if (!res.ok) {
                throw new Error(data.error || `Login failed (Status: ${res.status})`);
            }
            if (!data.user_id) {
                throw new Error("Login failed: No user_id in response");
            }
            
            setUserId(data.user_id); // Set user_id from response
            setRole(data.role); // Set user role from response
            return true;
        } catch (err) {
            console.error("Login error:", err);
            throw err;
        }
    };

    const logout = async () => {
        try {
            await fetch(`${import.meta.env.VITE_API_URL}/logout`, {
                method: "POST",
                headers: {
                    "Content-Type": "application/json",
                    "Accept": "application/json",
                },
                credentials: "include",
            });
        } catch (err) {
            console.error("Logout error:", err);
        }
        setUserId(null);
        setRole(null); // Clear role on logout
    };
    return (
        <AuthContext.Provider value={{ userId, role, login, logout }}>
            {children}
        </AuthContext.Provider>
    );
};