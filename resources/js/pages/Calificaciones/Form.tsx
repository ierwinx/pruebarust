import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import AppLayout from '@/layouts/AppLayout';
import type { Alumno, Calificacion } from '@/types';

interface Props {
    alumno: Alumno;
    calificacion: Calificacion | null;
    materias: string[];
}

export default function CalificacionForm({ alumno, calificacion, materias }: Props) {
    const title = calificacion ? 'Editar calificación' : 'Agregar calificación';
    const back = `/alumnos/${alumno.id}`;

    return (
        <AppLayout title={title}>
            <Link href={back} className="back">
                ← Volver al alumno
            </Link>
            <div>
                <h1 className="title">{title}</h1>
                <p className="subtitle">{`${alumno.nombre} ${alumno.apellidos} · ${alumno.matricula}`}</p>
            </div>
            <div className="card">
                <Form
                    action={calificacion ? `/calificaciones/${calificacion.id}` : `${back}/calificaciones`}
                    method={calificacion ? 'put' : 'post'}
                    className="form"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Materia" error={errors.materia}>
                                <select className="input" name="materia" defaultValue={calificacion?.materia}>
                                    {materias.map((value) => (
                                        <option key={value} value={value}>
                                            {value}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="Periodo" error={errors.periodo}>
                                <select className="input" name="periodo" defaultValue={calificacion?.periodo ?? 1}>
                                    {[1, 2, 3].map((value) => (
                                        <option key={value} value={value}>
                                            {value}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="¿Presentó examen?" error={errors.presento_examen}>
                                <select
                                    className="input"
                                    name="presento_examen"
                                    defaultValue={calificacion?.presento_examen ? '1' : '0'}
                                >
                                    <option value="0">No</option>
                                    <option value="1">Sí</option>
                                </select>
                            </Field>
                            <Field label="Fecha del examen" error={errors.fecha_examen}>
                                <input
                                    className="input"
                                    type="date"
                                    name="fecha_examen"
                                    defaultValue={calificacion?.fecha_examen ?? ''}
                                />
                            </Field>
                            <Field label="Calificación (0 a 10)" error={errors.calificacion}>
                                <input
                                    className="input"
                                    type="number"
                                    name="calificacion"
                                    min="0"
                                    max="10"
                                    step="0.1"
                                    defaultValue={calificacion?.calificacion ?? ''}
                                />
                            </Field>
                            <div className="form-actions">
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Guardar
                                </button>
                                <Link href={back} className="btn">
                                    Cancelar
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
