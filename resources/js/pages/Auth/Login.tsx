import { Form, Head, Link, usePage } from '@inertiajs/react';

import Field from '@/components/Field';

export default function Login() {
    const { toast } = usePage().flash;

    return (
        <main className="auth">
            <Head title="Iniciar sesión · Control Escolar" />
            <div className="card auth-card">
                <Form action="/login" method="post" className="auth-form" resetOnError={['password']}>
                    {({ errors, processing }) => (
                        <>
                            <h1 className="auth-title">Control Escolar</h1>
                            {typeof toast === 'string' && (
                                <div className="toast" role="status">
                                    {toast}
                                </div>
                            )}
                            <Field label="Usuario" error={errors.username}>
                                <input className="input" name="username" autoComplete="username" required autoFocus />
                            </Field>
                            <Field label="Contraseña" error={errors.password}>
                                <input
                                    className="input"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <button type="submit" className="btn btn-primary" disabled={processing}>
                                Iniciar sesión
                            </button>
                            <Link href="/forgot-password" className="back">
                                ¿Olvidaste tu contraseña?
                            </Link>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
