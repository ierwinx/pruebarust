import { useEffect, useRef, useState } from 'react';

/** Copies a value to the clipboard and reports the result in a live region next to the button. */
export default function CopyButton({ value, label }: { value: string; label: string }) {
    const [message, setMessage] = useState('');
    const timer = useRef<number>(undefined);

    useEffect(() => () => window.clearTimeout(timer.current), []);

    async function copy() {
        window.clearTimeout(timer.current);
        setMessage('');
        try {
            await navigator.clipboard.writeText(value);
            requestAnimationFrame(() => setMessage('Copiado'));
        } catch {
            requestAnimationFrame(() => setMessage('No se pudo copiar'));
        }
        timer.current = window.setTimeout(() => setMessage(''), 2000);
    }

    return (
        <span className="copy">
            <button
                type="button"
                className="btn btn-sm"
                onClick={copy}
                data-copied={message === 'Copiado' || undefined}
            >
                {label}
            </button>
            <span className="copy-tip" role="status">
                {message}
            </span>
        </span>
    );
}
