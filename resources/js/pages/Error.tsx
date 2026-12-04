interface Props {
    error: {
        status: number;
        message: string;
    };
}

const messages: Record<number, string> = {
    403: 'No tienes permiso para realizar esta acción.',
    404: 'La página que buscas no existe.',
};

export default function Error({ error }: Props) {
    return (
        <main className="error-page">
            <span className="error-code">{error.status}</span>
            <p>{messages[error.status] ?? 'Ocurrió un error inesperado.'}</p>
            <a href="/alumnos" className="back">
                Volver al inicio
            </a>
        </main>
    );
}
