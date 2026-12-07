import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '@/types';

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage<SharedProps>();
    const user = page.props.auth?.user;
    const canAudit = page.props.auth?.bitacora ?? false;
    const { toast } = page.flash;

    return (
        <div className="page">
            <Head title={`${title} · Control Escolar`} />
            <header className="topbar">
                <div className="topbar-inner">
                    <Link href="/alumnos" className="brand">
                        Control Escolar
                    </Link>
                    {user && (
                        <div className="session">
                            <span className="session-name">{user.nombre}</span>
                            <span className="badge badge-role">{user.rol}</span>
                            {canAudit && (
                                <Link href="/bitacora" className="btn btn-sm">
                                    Bitácora
                                </Link>
                            )}
                            <Link href="/cuenta" className="btn btn-sm">
                                Mi cuenta
                            </Link>
                            <Form action="/logout" method="post">
                                <button type="submit" className="btn btn-sm">
                                    Cerrar sesión
                                </button>
                            </Form>
                        </div>
                    )}
                </div>
            </header>
            <main className="main">
                {typeof toast === 'string' && (
                    <div className="toast" role="status">
                        {toast}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
