import { Link, usePage } from '@inertiajs/react';

import CopyButton from '@/components/CopyButton';
import DeleteButton from '@/components/DeleteButton';
import ExamStatus from '@/components/ExamStatus';
import { date, grade } from '@/format';
import AppLayout from '@/layouts/AppLayout';
import type { AlumnoResumen, Calificacion, SharedProps } from '@/types';

interface Props {
    alumno: AlumnoResumen & { fecha_nacimiento: string };
    calificaciones: Calificacion[];
    observaciones: string | null;
    boleta: string;
}

export default function Show({ alumno, calificaciones, observaciones, boleta }: Props) {
    const canManage = usePage<SharedProps>().props.auth?.gestionar ?? false;
    const name = `${alumno.nombre} ${alumno.apellidos}`;

    return (
        <AppLayout title={name}>
            <Link href="/alumnos" className="back">
                ← Volver a alumnos
            </Link>
            <div className="heading">
                <div>
                    <h1 className="title">{name}</h1>
                    <p className="subtitle">{`Matrícula ${alumno.matricula}`}</p>
                </div>
                <div className="actions">
                    {canManage && (
                        <Link href={`/alumnos/${alumno.id}/edit`} className="btn">
                            Editar alumno
                        </Link>
                    )}
                    <a href={boleta} className="btn" target="_blank" rel="noopener noreferrer">
                        Boleta PDF
                    </a>
                    <CopyButton value={boleta} label="Copiar enlace para la familia" />
                    <Link href={`/alumnos/${alumno.id}/calificaciones/create`} className="btn btn-primary">
                        Agregar calificación
                    </Link>
                </div>
            </div>

            <div className="card details">
                <div>
                    <div className="stat-label">Grado y grupo</div>
                    <div className="detail-value">{`${alumno.grado}° ${alumno.grupo}`}</div>
                </div>
                <div>
                    <div className="stat-label">Fecha de nacimiento</div>
                    <div className="detail-value">{date(alumno.fecha_nacimiento)}</div>
                </div>
                <div>
                    <div className="stat-label">Promedio</div>
                    <div className="detail-value">{grade(alumno.promedio)}</div>
                </div>
                <div>
                    <div className="stat-label">Exámenes</div>
                    <div className="detail-value">
                        <ExamStatus total={alumno.examenes} taken={alumno.presentados} />
                    </div>
                </div>
            </div>

            {observaciones && (
                <div className="card">
                    <div className="stat-label">Notas médicas</div>
                    <p className="notes">{observaciones}</p>
                </div>
            )}

            <div className="card">
                <div className="tbl-wrap">
                    <table className="tbl">
                        <thead>
                            <tr>
                                <th>Materia</th>
                                <th>Periodo</th>
                                <th>Examen</th>
                                <th>Fecha</th>
                                <th>Calificación</th>
                                <th className="cell-actions">Acciones</th>
                            </tr>
                        </thead>
                        <tbody>
                            {calificaciones.map((item) => (
                                <tr key={item.id}>
                                    <td>{item.materia}</td>
                                    <td>{item.periodo}</td>
                                    <td>
                                        {item.presento_examen ? (
                                            <span className="badge badge-ok">Presentado</span>
                                        ) : (
                                            <span className="badge badge-warn">Pendiente</span>
                                        )}
                                    </td>
                                    <td>{date(item.fecha_examen)}</td>
                                    <td>{grade(item.calificacion)}</td>
                                    <td className="cell-actions">
                                        <div className="actions">
                                            <Link href={`/calificaciones/${item.id}/edit`} className="btn btn-sm">
                                                Editar
                                            </Link>
                                            <DeleteButton
                                                href={`/calificaciones/${item.id}`}
                                                message="¿Eliminar esta calificación?"
                                            />
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
                {calificaciones.length === 0 && <p className="empty">Este alumno aún no tiene calificaciones.</p>}
            </div>
        </AppLayout>
    );
}
