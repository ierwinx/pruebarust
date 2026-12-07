import { Form, usePage } from '@inertiajs/react';

import CopyButton from '@/components/CopyButton';

import Field from '@/components/Field';
import AppLayout from '@/layouts/AppLayout';

export default function Show({ tiene_token }: { tiene_token: boolean }) {
    const token = usePage().flash.token as string | undefined;

    return (
        <AppLayout title="Mi cuenta">
            <h1 className="title">Mi cuenta</h1>

            <div className="card">
                <Form
                    action="/password"
                    method="put"
                    className="form"
                    resetOnSuccess
                    resetOnError={['current_password', 'password', 'password_confirmation']}
                >
                    {({ errors, processing }) => (
                        <>
                            <h2 className="section-title">Cambiar contraseña</h2>
                            <Field label="Contraseña actual" error={errors.current_password}>
                                <input
                                    className="input"
                                    type="password"
                                    name="current_password"
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <span />
                            <Field label="Nueva contraseña" error={errors.password}>
                                <input
                                    className="input"
                                    type="password"
                                    name="password"
                                    autoComplete="new-password"
                                    minLength={8}
                                    required
                                />
                            </Field>
                            <Field label="Confirmar nueva contraseña">
                                <input
                                    className="input"
                                    type="password"
                                    name="password_confirmation"
                                    autoComplete="new-password"
                                    required
                                />
                            </Field>
                            <p className="subtitle form-wide">
                                Al menos 8 caracteres, con mayúsculas, minúsculas y números. Se cerrarán tus sesiones en
                                otros dispositivos.
                            </p>
                            <div className="form-actions">
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Guardar contraseña
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>

            <div className="card">
                <Form action="/dispositivos" method="delete" className="form" resetOnSuccess resetOnError>
                    {({ errors, processing }) => (
                        <>
                            <h2 className="section-title">Cerrar sesión en otros dispositivos</h2>
                            <p className="subtitle form-wide">
                                Si iniciaste sesión en una computadora compartida, ciérrala desde aquí. Esta sesión
                                sigue abierta.
                            </p>
                            <Field label="Contraseña" error={errors.password}>
                                <input
                                    className="input"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <div className="form-actions">
                                <button type="submit" className="btn btn-danger" disabled={processing}>
                                    Cerrar otras sesiones
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>

            <div className="card">
                <div className="form">
                    <h2 className="section-title">Token para la API</h2>
                    <p className="subtitle form-wide">
                        Permite que otra aplicación lea, solo lectura, los alumnos de tus grupos en{' '}
                        <code>/api/alumnos</code> con el encabezado <code>Authorization: Bearer …</code>. Generar uno
                        nuevo invalida el anterior.
                    </p>
                    {token && (
                        <div className="token form-wide">
                            <p>Cópialo ahora: no volverá a mostrarse.</p>
                            <div className="token-row">
                                <code id="token-api" className="token-value">
                                    {token}
                                </code>
                                <CopyButton value={token} label="Copiar token" />
                            </div>
                        </div>
                    )}
                </div>
                <Form action="/token" method="post" className="form" resetOnSuccess resetOnError>
                    {({ errors, processing }) => (
                        <>
                            <Field label="Contraseña" error={errors.password}>
                                <input
                                    className="input"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <div className="form-actions">
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    {tiene_token ? 'Generar nuevo token' : 'Generar token'}
                                </button>
                            </div>
                        </>
                    )}
                </Form>
                {tiene_token && (
                    <Form action="/token" method="delete" className="form">
                        {({ processing }) => (
                            <div className="form-actions">
                                <button type="submit" className="btn btn-danger" disabled={processing}>
                                    Revocar token
                                </button>
                            </div>
                        )}
                    </Form>
                )}
            </div>
        </AppLayout>
    );
}
