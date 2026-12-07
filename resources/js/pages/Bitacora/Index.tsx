import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Pagina } from '@/types';

interface Entrada {
    id: number;
    accion: string;
    detalle: string;
    ip: string | null;
    created_at: string;
    user: { username: string } | null;
}

const ACCIONES: Record<string, string> = {
    login_fallido: 'Login fallido',
    password_cambiado: 'Contraseña cambiada',
    password_restablecido: 'Contraseña restablecida',
    sesiones_cerradas: 'Sesiones cerradas',
    alumno_eliminado: 'Alumno eliminado',
    calificacion_cambiada: 'Calificación',
    token_api_generado: 'Token API generado',
    token_api_revocado: 'Token API revocado',
};

const fecha = new Intl.DateTimeFormat('es-MX', { dateStyle: 'short', timeStyle: 'medium' });

export default function Index({ entradas }: { entradas: Pagina<Entrada> }) {
    return (
        <AppLayout title="Bitácora">
            <h1 className="title">Bitácora de seguridad</h1>
            <div className="card">
                <div className="tbl-wrap">
                    <table className="tbl">
                        <thead>
                            <tr>
                                <th>Fecha</th>
                                <th>Usuario</th>
                                <th>Acción</th>
                                <th>Detalle</th>
                                <th>IP</th>
                            </tr>
                        </thead>
                        <tbody>
                            {entradas.data.map((entrada) => (
                                <tr key={entrada.id}>
                                    <td>{fecha.format(new Date(entrada.created_at))}</td>
                                    <td>{entrada.user?.username ?? '—'}</td>
                                    <td>
                                        <span className="badge badge-muted">
                                            {ACCIONES[entrada.accion] ?? entrada.accion}
                                        </span>
                                    </td>
                                    <td>{entrada.detalle}</td>
                                    <td>{entrada.ip ?? '—'}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
                {entradas.data.length === 0 ? (
                    <p className="empty">Aún no hay eventos registrados.</p>
                ) : (
                    <div className="pager">
                        <span>{`Mostrando ${entradas.from} a ${entradas.to} de ${entradas.total}`}</span>
                        <div className="actions">
                            {entradas.prev_page_url && (
                                <Link href={entradas.prev_page_url} className="btn btn-sm">
                                    Anterior
                                </Link>
                            )}
                            {entradas.next_page_url && (
                                <Link href={entradas.next_page_url} className="btn btn-sm">
                                    Siguiente
                                </Link>
                            )}
                        </div>
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
