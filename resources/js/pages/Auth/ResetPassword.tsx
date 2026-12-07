import { Form, Head, Link } from '@inertiajs/react';

import Field from '@/components/Field';

interface Props {
    token: string;
    usuario: string;
    vigente: boolean;
}

export default function ResetPassword({ token, usuario, vigente }: Props) {
    return (
        <main className="auth">
            <Head title="Nueva contraseña · Control Escolar" />
            <div className="card auth-card">
                {vigente ? (
                    <Form
                        action="/reset-password"
                        method="post"
                        className="auth-form"
                        resetOnError={['password', 'password_confirmation']}
                    >
                        {({ errors, processing }) => (
                            <>
                                <h1 className="auth-title">Nueva contraseña</h1>
                                <input type="hidden" name="token" value={token} />
                                <Field label="Usuario" error={errors.email ?? errors.username}>
                                    <input
                                        className="input"
                                        name="username"
                                        value={usuario}
                                        autoComplete="username"
                                        readOnly
                                    />
                                </Field>
                                <Field label="Nueva contraseña" error={errors.password}>
                                    <input
                                        className="input"
                                        type="password"
                                        name="password"
                                        autoComplete="new-password"
                                        minLength={8}
                                        required
                                        autoFocus
                                    />
                                </Field>
                                <Field label="Confirmar contraseña">
                                    <input
                                        className="input"
                                        type="password"
                                        name="password_confirmation"
                                        autoComplete="new-password"
                                        required
                                    />
                                </Field>
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    Guardar contraseña
                                </button>
                            </>
                        )}
                    </Form>
                ) : (
                    <div className="auth-form">
                        <h1 className="auth-title">Enlace vencido</h1>
                        <p className="subtitle">Este enlace ya se usó o expiró. Pide uno nuevo.</p>
                        <Link href="/forgot-password" className="btn btn-primary">
                            Pedir otro enlace
                        </Link>
                    </div>
                )}
            </div>
        </main>
    );
}
