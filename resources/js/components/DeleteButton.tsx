import { router } from '@inertiajs/react';

export default function DeleteButton({ href, message }: { href: string; message: string }) {
    return (
        <button
            type="button"
            className="btn btn-sm btn-danger"
            onClick={() => {
                if (window.confirm(message)) router.delete(href, { preserveScroll: true });
            }}
        >
            Eliminar
        </button>
    );
}
