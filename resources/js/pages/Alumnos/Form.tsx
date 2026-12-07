import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import AppLayout from '@/layouts/AppLayout';
import type { Alumno } from '@/types';

interface Props {
    alumno: (Alumno & { fecha_nacimiento: string }) | null;
    observaciones: string | null;
}

export default function AlumnoForm({ alumno, observaciones }: Props) {
    const title = alumno ? 'Editar alumno' : 'Nuevo alumno';

    return (
        <AppLayout title={title}>
            <Link href="/alumnos" className="back">
                ← Volver a alumnos
            </Link>
            <h1 className="title">{title}</h1>
            <div className="card">
                <Form
                    action={alumno ? `/alumnos/${alumno.id}` : '/alumnos'}
                    method={alumno ? 'put' : 'post'}
                    className="form"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Matrícula" error={errors.matricula}>
                                <input
                                    className="input"
                                    name="matricula"
                                    maxLength={20}
                                    defaultValue={alumno?.matricula}
                                    required
                                />
                            </Field>
                            <Field label="Fecha de nacimiento" error={errors.fecha_nacimiento}>
                                <input
                                    className="input"
                                    type="date"
                                    name="fecha_nacimiento"
                                    defaultValue={alumno?.fecha_nacimiento}
                                    required
                                />
                            </Field>
                            <Field label="Nombre" error={errors.nombre}>
                                <input
                                    className="input"
                                    name="nombre"
                                    maxLength={80}
                                    defaultValue={alumno?.nombre}
                                    required
                                />
                            </Field>
                            <Field label="Apellidos" error={errors.apellidos}>
                                <input
                                    className="input"
                                    name="apellidos"
                                    maxLength={80}
                                    defaultValue={alumno?.apellidos}
                                    required
                                />
                            </Field>
                            <Field label="Grado" error={errors.grado}>
                                <select className="input" name="grado" defaultValue={alumno?.grado ?? 1}>
                                    {[1, 2, 3, 4, 5, 6].map((value) => (
                                        <option key={value} value={value}>
                                            {`${value}°`}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="Grupo" error={errors.grupo}>
                                <select className="input" name="grupo" defaultValue={alumno?.grupo ?? 'A'}>
                                    {['A', 'B', 'C'].map((value) => (
                                        <option key={value} value={value}>
                                            {value}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="Notas médicas (alergias, padecimientos)" error={errors.observaciones}>
                                <textarea
                                    className="input textarea"
                                    name="observaciones"
                                    maxLength={2000}
                                    defaultValue={observaciones ?? ''}
                                />
                            </Field>
                            <p className="subtitle form-wide">
                                Se guardan cifradas y solo las ven Dirección y los docentes del grupo.
                            </p>
                            <div className="form-actions">
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Guardar
                                </button>
                                <Link href="/alumnos" className="btn">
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
