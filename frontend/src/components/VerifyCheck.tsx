import type { Pass } from '../types';
import { formatDateTime } from '../utils/format';

export function VerifyCheck({
  pass,
  canVerify,
  loading,
  onToggle,
}: {
  pass: Pass;
  canVerify: boolean;
  loading?: boolean;
  onToggle?: (next: boolean) => void;
}) {
  const title = pass.verified
    ? `Verificado por ${pass.verified_by ?? 'Reportes'}${
        pass.verified_at ? ` el ${formatDateTime(pass.verified_at)}` : ''
      }`
    : canVerify
      ? 'Marcar como verificado'
      : 'Pendiente de verificación por Reportes';

  return (
    <button
      type="button"
      className={`verify-check-btn ${pass.verified ? 'is-verified' : ''} ${
        canVerify ? '' : 'is-readonly'
      }`}
      disabled={!canVerify || loading}
      title={title}
      aria-label={title}
      aria-pressed={pass.verified}
      onClick={(event) => {
        event.stopPropagation();
        if (canVerify && onToggle) {
          onToggle(!pass.verified);
        }
      }}
    >
      <svg
        width="15"
        height="15"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="3"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        <polyline points="20 6 9 17 4 12" />
      </svg>
    </button>
  );
}
