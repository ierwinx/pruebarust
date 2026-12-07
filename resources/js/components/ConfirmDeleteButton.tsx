import { Form } from '@inertiajs/react';
import { useId, useRef } from 'react';

import Field from '@/components/Field';

export default function ConfirmDeleteButton({
    href,
    title,
    message,
}: {
    href: string;
    title: string;
    message: string;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const titleId = useId();

    return (
        <>
            <button type="button" className="btn btn-sm btn-danger" onClick={() => dialog.current?.showModal()}>
                Eliminar
            </button>
            <dialog ref={dialog} className="dialog" aria-labelledby={titleId}>
                <Form
                    action={href}
                    method="delete"
                    className="dialog-form"
                    options={{ preserveScroll: true }}
                    resetOnError={['password']}
                >
                    {({ errors, processing }) => (
                        <>
                            <h1 id={titleId} className="dialog-title">
                                {title}
                            </h1>
                            <p className="subtitle">{message}</p>
                            <Field label="Contraseña" error={errors.password}>
                                <input
                                    className="input"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                    autoFocus
                                />
                            </Field>
                            <div className="actions">
                                <button type="button" className="btn" onClick={() => dialog.current?.close()}>
                                    Cancelar
                                </button>
                                <button type="submit" className="btn btn-danger" disabled={processing}>
                                    Eliminar
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </dialog>
        </>
    );
}
