import { statusLabel } from '../utils/format';

export function StatusBadge({ status }: { status: string }) {
  const tone =
    status === 'LIQUIDADO' ? 'ok' : status === 'ANULADO' ? 'danger' : 'pending';
  return (
    <span className={`status-badge status-${tone}`}>
      <span className="status-dot" />
      {statusLabel(status)}
    </span>
  );
}
