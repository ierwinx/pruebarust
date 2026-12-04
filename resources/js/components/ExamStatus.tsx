export default function ExamStatus({ total, taken }: { total: number; taken: number }) {
    if (total === 0) return <span className="badge badge-muted">Sin registros</span>;
    if (taken === total) return <span className="badge badge-ok">Al día</span>;

    return <span className="badge badge-warn">{`Pendientes: ${total - taken}`}</span>;
}
