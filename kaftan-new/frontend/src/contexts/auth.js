import { createContext, useContext } from "react";

export const AuthContext = createContext(null);

/** { userId, role, loading, login, logout } — see AuthProvider. */
export function useAuth() {
    return useContext(AuthContext);
}
