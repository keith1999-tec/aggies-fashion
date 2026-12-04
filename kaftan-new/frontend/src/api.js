// One place for talking to the backend, so every request uses the configured URL,
// sends the session cookie, and reports errors the same way.

export const API_URL = (import.meta.env.VITE_API_URL || "http://localhost:8000").replace(/\/$/, "");

export class ApiError extends Error {
    constructor(message, status) {
        super(message);
        this.status = status;
    }
}

/**
 * Calls the API and returns the parsed JSON body (or null for an empty body).
 * `body` may be a plain object (sent as JSON) or FormData (sent as a multipart upload).
 * Throws ApiError with the server's error message when the response isn't OK.
 */
export async function apiFetch(path, { method = "GET", body } = {}) {
    const headers = { Accept: "application/json" };
    let payload = body;
    if (body !== undefined && !(body instanceof FormData)) {
        headers["Content-Type"] = "application/json";
        payload = JSON.stringify(body);
    }

    let res;
    try {
        res = await fetch(`${API_URL}${path}`, {
            method,
            headers,
            body: payload,
            credentials: "include", // send the login session cookie
        });
    } catch {
        throw new ApiError("Can't reach the server. Please try again.", 0);
    }

    const text = await res.text();
    let data = null;
    if (text) {
        try {
            data = JSON.parse(text);
        } catch {
            data = text;
        }
    }
    if (!res.ok) {
        const message = (data && data.error) || (typeof data === "string" && data) || `Request failed (${res.status})`;
        throw new ApiError(message, res.status);
    }
    return data;
}

/** Product images are stored by the API as "/uploads/<file>"; make them absolute. */
export function imageUrl(url) {
    if (!url) return null;
    return url.startsWith("/") ? `${API_URL}${url}` : url;
}

export function formatPrice(value) {
    const n = Number(value);
    return Number.isFinite(n) ? `$${n.toFixed(2)}` : `$${value}`;
}
