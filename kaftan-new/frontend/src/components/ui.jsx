import { Link } from "react-router-dom";

// The building blocks every page uses, so the whole shop shares one look:
// cream backgrounds, serif headings, amber accents and rounded-full buttons.

const BUTTON_BASE =
    "inline-flex items-center justify-center gap-2 rounded-full font-medium transition-colors " +
    "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-700 " +
    "disabled:opacity-50 disabled:cursor-not-allowed";
const BUTTON_VARIANTS = {
    primary: "bg-gray-900 text-white hover:bg-gray-700",
    secondary: "border border-gray-900 text-gray-900 hover:bg-gray-900/5",
    danger: "border border-red-200 text-red-700 hover:bg-red-50",
};
const BUTTON_SIZES = {
    md: "px-8 py-3",
    sm: "px-5 py-2 text-sm",
};

/** A rounded button; pass `to` to render a router link styled the same way. */
export function Button({ to, variant = "primary", size = "md", className = "", type = "button", ...props }) {
    const classes = `${BUTTON_BASE} ${BUTTON_VARIANTS[variant]} ${BUTTON_SIZES[size]} ${className}`;
    if (to) {
        return <Link to={to} className={classes} {...props} />;
    }
    return <button type={type} className={classes} {...props} />;
}

/** A text link in the accent colour. */
export function TextLink({ className = "", ...props }) {
    return <Link className={`font-medium text-amber-800 underline-offset-4 hover:underline ${className}`} {...props} />;
}

/** The small spaced-out capitals above a heading. */
export function Eyebrow({ className = "", children }) {
    return (
        <p className={`uppercase tracking-[0.2em] sm:tracking-[0.3em] text-xs sm:text-sm font-medium text-amber-800 ${className}`}>
            {children}
        </p>
    );
}

/** The cream band at the top of a page, with its title. */
export function PageHeader({ eyebrow, title, children }) {
    return (
        <section className="bg-cream">
            <div className="max-w-screen-xl mx-auto px-6 py-12 sm:py-16 text-center">
                {eyebrow && <Eyebrow className="mb-3">{eyebrow}</Eyebrow>}
                <h1 className="font-serif text-4xl sm:text-5xl text-gray-900">{title}</h1>
                {children && <div className="mt-4 text-gray-600 max-w-xl mx-auto">{children}</div>}
            </div>
        </section>
    );
}

/** A white panel with a soft border. */
export function Card({ as = "div", className = "", ...props }) {
    const Tag = as;
    return <Tag className={`rounded-2xl bg-white ring-1 ring-gray-200 shadow-sm ${className}`} {...props} />;
}

const ALERT_TONES = {
    error: "bg-red-50 text-red-800 ring-red-200",
    success: "bg-emerald-50 text-emerald-800 ring-emerald-200",
    info: "bg-cream text-gray-700 ring-amber-200",
};

/** A message box: an error, a success or a plain note. */
export function Alert({ tone = "error", className = "", children }) {
    return (
        <div role={tone === "error" ? "alert" : "status"} className={`rounded-xl px-4 py-3 text-sm ring-1 ${ALERT_TONES[tone]} ${className}`}>
            {children}
        </div>
    );
}

/** A quiet placeholder while something loads. */
export function Loading({ children = "Loading..." }) {
    return <p className="py-24 text-center text-gray-500">{children}</p>;
}

/** A label, its form control and an optional hint underneath. */
export function Field({ id, label, hint, className = "", children }) {
    return (
        <div className={className}>
            <label htmlFor={id} className="block text-sm font-medium text-gray-800 mb-1.5">{label}</label>
            {children}
            {hint && <p className="mt-1.5 text-sm text-gray-500">{hint}</p>}
        </div>
    );
}

const CONTROL =
    "block w-full rounded-lg border border-gray-300 bg-white px-3.5 py-2.5 text-gray-900 " +
    "placeholder:text-gray-400 focus:border-amber-600 focus:outline-none focus:ring-2 focus:ring-amber-600/20";

export function Input({ className = "", ...props }) {
    return <input className={`${CONTROL} ${className}`} {...props} />;
}

export function Textarea({ className = "", ...props }) {
    return <textarea className={`${CONTROL} ${className}`} {...props} />;
}

export function Select({ className = "", ...props }) {
    return <select className={`${CONTROL} ${className}`} {...props} />;
}

/** The cream page with a centred card that the login and registration forms sit in. */
export function FormPage({ eyebrow, title, footer, children }) {
    return (
        <div className="flex-grow bg-cream flex items-center justify-center px-6 py-16">
            <div className="w-full max-w-md">
                <div className="text-center mb-8">
                    {eyebrow && <Eyebrow className="mb-3">{eyebrow}</Eyebrow>}
                    <h1 className="font-serif text-4xl text-gray-900">{title}</h1>
                </div>
                <Card className="p-6 sm:p-8">{children}</Card>
                {footer && <p className="mt-6 text-center text-gray-600">{footer}</p>}
            </div>
        </div>
    );
}
