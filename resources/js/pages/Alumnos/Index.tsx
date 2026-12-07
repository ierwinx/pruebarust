import { Link, router, usePage } from '@inertiajs/react';
import type { SyntheticEvent } from 'react';

import ConfirmDeleteButton from '@/components/ConfirmDeleteButton';
import ExamStatus from '@/components/ExamStatus';
import Field from '@/components/Field';
import { grade } from '@/format';
import AppLayout from '@/layouts/AppLayout';
import type { AlumnoResumen, SharedProps } from '@/types';

interface Props {
    alumnos: {
        data: AlumnoResumen[];
        from: number | null;
        to: number | null;
        total: number;
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    filtros: { buscar: string | null; grado: number | null; examen: string | null };
    resumen: { alumnos: number; promedio: number | null; pendientes: number };
}

export default function Index({ alumnos, filtros, resumen }: Props) {
    const canManage = usePage<SharedProps>().props.auth?.gestionar ?? false;

    function search(event: SyntheticEvent<HTMLFormElement>) {
        event.preventDefault();
        const values = [...new FormData(event.currentTarget)].filter(([, value]) => value !== '');
        router.get('/alumnos', Object.fromEntries(values));
    }

    return (
        <AppLayout title="Alumnos">
            <div className="heading">
                <h1 className="title">Alumnos</h1>
                {canManage && (
                    <Link href="/alumnos/create" className="btn btn-primary">
                        Nuevo alumno
                    </Link>
                )}
            </div>

            <div className="stats">
                <div className="card card-body">
                    <div className="stat-label">Alumnos inscritos</div>
                    <div className="stat-value">{resumen.alumnos}</div>
                </div>
                <div className="card card-body">
                    <div className="stat-label">Promedio general</div>
                    <div className="stat-value">{grade(resumen.promedio)}</div>
                </div>
                <div className="card card-body">
                    <div className="stat-label">Exámenes pendientes</div>
                    <div className="stat-value">{resumen.pendientes}</div>
                </div>
            </div>

            <div className="card">
                <form key={JSON.stringify(filtros)} className="filters" onSubmit={search}>
                    <div className="field-grow">
                        <Field label="Buscar">
                            <input
                                className="input"
                                name="buscar"
                                placeholder="Nombre, apellidos o matrícula"
                                defaultValue={filtros.buscar ?? ''}
                            />
                        </Field>
                    </div>
                    <Field label="Grado">
                        <select className="input" name="grado" defaultValue={filtros.grado ?? ''}>
                            <option value="">Todos</option>
                            {[1, 2, 3, 4, 5, 6].map((value) => (
                                <option key={value} value={value}>
                                    {`${value}°`}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label="Exámenes">
                        <select className="input" name="examen" defaultValue={filtros.examen ?? ''}>
                            <option value="">Todos</option>
                            <option value="pendiente">Con pendientes</option>
                            <option value="al_dia">Al día</option>
                        </select>
                    </Field>
                    <div className="actions">
                        <button type="submit" className="btn btn-primary">
                            Filtrar
                        </button>
                        <Link href="/alumnos" className="btn">
                            Limpiar
                        </Link>
                    </div>
                </form>

                <div className="tbl-wrap">
                    <table className="tbl">
                        <thead>
                            <tr>
                                <th>Matrícula</th>
                                <th>Alumno</th>
                                <th>Grado</th>
                                <th>Promedio</th>
                                <th>Exámenes</th>
                                <th className="cell-actions">Acciones</th>
                            </tr>
                        </thead>
                        <tbody>
                            {alumnos.data.map((alumno) => (
                                <tr key={alumno.id}>
                                    <td>{alumno.matricula}</td>
                                    <td>{`${alumno.apellidos}, ${alumno.nombre}`}</td>
                                    <td>{`${alumno.grado}° ${alumno.grupo}`}</td>
                                    <td>{grade(alumno.promedio)}</td>
                                    <td>
                                        <ExamStatus total={alumno.examenes} taken={alumno.presentados} />
                                    </td>
                                    <td className="cell-actions">
                                        <div className="actions">
                                            <Link href={`/alumnos/${alumno.id}`} className="btn btn-sm">
                                                Ver
                                            </Link>
                                            {canManage && (
                                                <>
                                                    <Link href={`/alumnos/${alumno.id}/edit`} className="btn btn-sm">
                                                        Editar
                                                    </Link>
                                                    <ConfirmDeleteButton
                                                        href={`/alumnos/${alumno.id}`}
                                                        title={`¿Eliminar a ${alumno.nombre} ${alumno.apellidos}?`}
                                                        message="También se borrarán sus calificaciones. Escribe tu contraseña para confirmar."
                                                    />
                                                </>
                                            )}
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>

                {alumnos.data.length === 0 ? (
                    <p className="empty">No se encontraron alumnos.</p>
                ) : (
                    <div className="pager">
                        <span>{`Mostrando ${alumnos.from} a ${alumnos.to} de ${alumnos.total}`}</span>
                        <div className="actions">
                            {alumnos.prev_page_url && (
                                <Link href={alumnos.prev_page_url} className="btn btn-sm">
                                    Anterior
                                </Link>
                            )}
                            {alumnos.next_page_url && (
                                <Link href={alumnos.next_page_url} className="btn btn-sm">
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
