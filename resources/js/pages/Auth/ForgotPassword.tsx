import { Form, Head, Link, usePage } from '@inertiajs/react';

import Field from '@/components/Field';

export default function ForgotPassword() {
    const { toast } = usePage().flash;

    return (
        <main className="auth">
            <Head title="Recuperar contraseña · Control Escolar" />
            <div className="card auth-card">
                <Form action="/forgot-password" method="post" className="auth-form">
                    {({ errors, processing }) => (
                        <>
                            <h1 className="auth-title">Recuperar contraseña</h1>
                            {typeof toast === 'string' && (
                                <div className="toast" role="status">
                                    {toast}
                                </div>
                            )}
                            <p className="subtitle">Te enviaremos un enlace al correo registrado en tu cuenta.</p>
                            <Field label="Usuario" error={errors.username}>
                                <input className="input" name="username" autoComplete="username" required autoFocus />
                            </Field>
                            <button type="submit" className="btn btn-primary" disabled={processing}>
                                Enviar enlace
                            </button>
                            <Link href="/login" className="back">
                                ← Volver a iniciar sesión
                            </Link>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
