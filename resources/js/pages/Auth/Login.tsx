import { Form, Head } from '@inertiajs/react';

import Field from '@/components/Field';

export default function Login() {
    return (
        <main className="auth">
            <Head title="Iniciar sesión · Control Escolar" />
            <div className="card auth-card">
                <Form action="/login" method="post" className="auth-form" resetOnError={['password']}>
                    {({ errors, processing }) => (
                        <>
                            <h1 className="auth-title">Control Escolar</h1>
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
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
