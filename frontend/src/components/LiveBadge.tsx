import { useRealtimeStatus } from '../hooks/useRealtime';

export function LiveBadge() {
  const status = useRealtimeStatus();
  const label =
    status === 'online' ? 'En vivo' : status === 'connecting' ? 'Conectando' : 'Sin conexión';
  return (
    <span className={`live-badge live-${status}`} title="Actualización en tiempo real">
      <span className="live-dot" />
      {label}
    </span>
  );
}
