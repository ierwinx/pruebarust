import type { ReactNode } from 'react';

export default function Field({ label, error, children }: { label: string; error?: string; children: ReactNode }) {
    return (
        <label className="field">
            <span className="label">{label}</span>
            {children}
            {error && <span className="error">{error}</span>}
        </label>
    );
}
