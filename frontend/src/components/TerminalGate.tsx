import { useState } from 'react';

import { useAuth } from '../hooks/useAuth';
import { useTerminal } from '../hooks/useTerminal';
import { ApiError } from '../services/api';
import { BrandMark } from './BrandMark';
import { Button } from './Button';

function statusCopy(status: string): { title: string; description: string } {
  if (status === 'BLOCKED') {
    return {
      title: 'Terminal bloqueada',
      description:
        'El administrador bloqueó el acceso de este equipo. Solicite que la reactive para poder operar.',
    };
  }
  return {
    title: 'Terminal pendiente de autorización',
    description:
      'Este equipo todavía no está autorizado para usar el sistema. El administrador debe aprobarlo desde Configuración → Terminales.',
  };
}

export function TerminalGate() {
  const { user, can, logout } = useAuth();
  const { terminal, error, loading, refresh, approveCurrent } = useTerminal();
  const [approving, setApproving] = useState(false);
  const [actionError, setActionError] = useState('');

  const canManage = can('terminals.manage');
  const isBlocked = terminal?.status === 'BLOCKED';
  const copy = statusCopy(terminal?.status ?? 'PENDING');
  const visibleError = actionError || error;

  const retry = async () => {
    setActionError('');
    await refresh();
  };

  const approve = async () => {
    setApproving(true);
    setActionError('');
    try {
      await approveCurrent();
    } catch (err) {
      setActionError(
        err instanceof ApiError ? err.message : 'No se pudo autorizar este equipo.',
      );
    } finally {
      setApproving(false);
    }
  };

  return (
    <div className="terminal-gate">
      <div className="terminal-gate-card card">
        <div className="terminal-gate-brand">
          <BrandMark size="large" />
          <div>
            <div className="eyebrow">Control de terminales</div>
            <h1 className="terminal-gate-title">{copy.title}</h1>
          </div>
        </div>

        <p className="terminal-gate-description">{copy.description}</p>

        {terminal ? (
          <>
            <div className="terminal-facts">
              <div className="terminal-fact">
                <span>Equipo</span>
                <strong>{terminal.name}</strong>
              </div>
              <div className="terminal-fact">
                <span>Sistema</span>
                <strong>
                  {terminal.platform} · {terminal.browser}
                </strong>
              </div>
              <div className="terminal-fact">
                <span>Dirección IP</span>
                <strong className="mono">{terminal.ip_address || 'No disponible'}</strong>
              </div>
              <div className="terminal-fact">
                <span>Pantalla</span>
                <strong>{terminal.screen || 'No disponible'}</strong>
              </div>
              <div className="terminal-fact">
                <span>Zona horaria</span>
                <strong>{terminal.timezone || 'No disponible'}</strong>
              </div>
              <div className="terminal-fact">
                <span>Usuario</span>
                <strong>{user?.full_name}</strong>
              </div>
            </div>

            <div className="terminal-gate-status">
              <span
                className={`status-badge ${
                  isBlocked ? 'status-danger' : 'status-pending'
                }`}
              >
                {isBlocked ? 'Bloqueada' : 'Pendiente'}
              </span>
              <span className="terminal-gate-note">
                {terminal.last_seen_at
                  ? `Último contacto: ${terminal.last_seen_at}`
                  : 'Sin contacto registrado'}
              </span>
            </div>
          </>
        ) : null}

        {visibleError ? <div className="form-error">{visibleError}</div> : null}

        <div className="terminal-gate-actions">
          <Button variant="secondary" onClick={retry} loading={loading}>
            Reintentar
          </Button>
          {canManage && terminal ? (
            <Button onClick={approve} loading={approving}>
              {isBlocked ? 'Reactivar este terminal' : 'Autorizar este terminal'}
            </Button>
          ) : null}
          <Button variant="ghost" onClick={logout}>
            Cerrar sesión
          </Button>
        </div>

        {canManage ? (
          <p className="card-note">
            Como administrador, también puede autorizar otros equipos desde Configuración →
            Terminales una vez que este equipo esté activo.
          </p>
        ) : (
          <p className="card-note">
            Cuando el administrador autorice este equipo, la aplicación se abrirá automáticamente.
          </p>
        )}
      </div>
    </div>
  );
}
