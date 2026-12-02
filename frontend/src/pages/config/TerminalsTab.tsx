import { useCallback, useEffect, useState } from 'react';

import { Button } from '../../components/Button';
import { Select, TextInput } from '../../components/Field';
import { useAuth } from '../../hooks/useAuth';
import { useTerminal } from '../../hooks/useTerminal';
import { useRealtime } from '../../hooks/useRealtime';
import { useToast } from '../../hooks/useToast';
import { api, ApiError } from '../../services/api';
import type { Printer, Terminal } from '../../types';
import { formatDateTime } from '../../utils/format';

interface Draft {
  name: string;
  printer_name: string;
  printer_id: number | null;
}

function statusClass(status: string): string {
  if (status === 'ACTIVE') return 'status-ok';
  if (status === 'BLOCKED') return 'status-danger';
  return 'status-pending';
}

function statusLabel(status: string): string {
  if (status === 'ACTIVE') return 'Autorizada';
  if (status === 'BLOCKED') return 'Bloqueada';
  return 'Pendiente';
}

export function TerminalsTab() {
  const { can } = useAuth();
  const { terminal: currentTerminal } = useTerminal();
  const { notify } = useToast();
  const [terminals, setTerminals] = useState<Terminal[]>([]);
  const [printers, setPrinters] = useState<Printer[]>([]);
  const [drafts, setDrafts] = useState<Record<number, Draft>>({});
  const [savingId, setSavingId] = useState<number | null>(null);
  const [actionId, setActionId] = useState<number | null>(null);
  const [loadError, setLoadError] = useState('');

  const canManage = can('terminals.manage');

  const load = useCallback(async () => {
    try {
      const [rows, printerList] = await Promise.all([
        api.terminals.list(),
        api.printers.list().catch(() => [] as Printer[]),
      ]);
      setTerminals(rows);
      setPrinters(printerList.filter((p) => p.active));
      setDrafts((previous) => {
        const next = { ...previous };
        for (const row of rows) {
          if (!next[row.id]) {
            next[row.id] = {
              name: row.name,
              printer_name: row.printer_name,
              printer_id: row.printer_id ?? null,
            };
          }
        }
        return next;
      });
      setLoadError('');
    } catch (err) {
      setLoadError(err instanceof ApiError ? err.message : 'No se pudieron cargar las terminales.');
    }
  }, []);

  useEffect(() => {
    void load();
    const timer = window.setInterval(() => {
      void load();
    }, 20_000);
    return () => window.clearInterval(timer);
  }, [load]);

  useRealtime(['terminals.changed', 'printers.changed'], () => {
    void load();
  });

  const updateDraft = (id: number, patch: Partial<Draft>) => {
    setDrafts((previous) => {
      const terminal = terminals.find((row) => row.id === id);
      const base = previous[id] ?? {
        name: terminal?.name ?? '',
        printer_name: terminal?.printer_name ?? '',
        printer_id: terminal?.printer_id ?? null,
      };
      return { ...previous, [id]: { ...base, ...patch } };
    });
  };

  const save = async (terminal: Terminal) => {
    const draft = drafts[terminal.id];
    if (!draft) return;
    if (!draft.name.trim()) {
      notify('El nombre de la terminal es obligatorio.', 'error');
      return;
    }
    setSavingId(terminal.id);
    try {
      const selectedPrinter = printers.find((p) => p.id === draft.printer_id);
      const updated = await api.terminals.update(terminal.id, {
        name: draft.name,
        printer_id: draft.printer_id,
        printer_name: selectedPrinter ? selectedPrinter.name : draft.printer_name,
      });
      setTerminals((rows) => rows.map((row) => (row.id === updated.id ? updated : row)));
      setDrafts((previous) => ({
        ...previous,
        [updated.id]: {
          name: updated.name,
          printer_name: updated.printer_name,
          printer_id: updated.printer_id ?? null,
        },
      }));
      notify('Terminal actualizada.', 'success');
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo actualizar la terminal.',
        'error',
      );
    } finally {
      setSavingId(null);
    }
  };

  const setStatus = async (terminal: Terminal, status: 'ACTIVE' | 'BLOCKED') => {
    if (
      status === 'BLOCKED' &&
      !window.confirm(`¿Bloquear el acceso de la terminal "${terminal.name}"?`)
    ) {
      return;
    }
    setActionId(terminal.id);
    try {
      const updated =
        status === 'ACTIVE'
          ? await api.terminals.approve(terminal.id)
          : await api.terminals.block(terminal.id);
      setTerminals((rows) => rows.map((row) => (row.id === updated.id ? updated : row)));
      notify(
        status === 'ACTIVE' ? 'Terminal autorizada.' : 'Terminal bloqueada.',
        'success',
      );
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo cambiar el estado de la terminal.',
        'error',
      );
    } finally {
      setActionId(null);
    }
  };

  return (
    <div className="config-stack">
      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Terminales autorizadas</h2>
            <p className="section-description">
              Cada PC que use la aplicación se registra con su sistema, navegador, IP y pantalla.
              El administrador debe autorizarla antes de que pueda operar. Si asigna una impresora
              de red (IP:Puerto) o USB desde <strong>Configuración → Impresión</strong>, ese equipo
              imprimirá directo sin abrir diálogo del navegador.
            </p>
          </div>
          <span className="section-hint">Por equipo</span>
        </div>

        {loadError ? <div className="form-error">{loadError}</div> : null}

        <div className="table-wrap desktop-only-table">
          <table className="table terminal-table">
            <thead>
              <tr>
                <th>Terminal</th>
                <th>Equipo / conexión</th>
                <th>Impresora de esta PC</th>
                <th>Estado</th>
                <th>Acciones</th>
              </tr>
            </thead>
            <tbody>
              {terminals.map((terminal) => {
                const draft = drafts[terminal.id] ?? {
                  name: terminal.name,
                  printer_name: terminal.printer_name,
                  printer_id: terminal.printer_id ?? null,
                };
                const isCurrent = currentTerminal?.id === terminal.id;
                return (
                  <tr key={terminal.id}>
                    <td>
                      <TextInput
                        value={draft.name}
                        onChange={(event) =>
                          updateDraft(terminal.id, { name: event.target.value })
                        }
                        disabled={!canManage}
                        maxLength={60}
                        aria-label={`Nombre de ${terminal.name}`}
                      />
                      <span className="cell-sub">
                        {isCurrent ? 'ESTA PC · ' : ''}
                        {terminal.platform} · {terminal.browser}
                      </span>
                    </td>
                    <td>
                      <span className="cell-strong mono">{terminal.ip_address || 'IP no disponible'}</span>
                      <span className="cell-sub">
                        {terminal.screen || 'Pantalla no disponible'}
                      </span>
                      <span className="cell-sub">
                        {terminal.cpu_cores ? `${terminal.cpu_cores} núcleos` : 'CPU no disponible'}
                        {terminal.memory_gb ? ` · ${terminal.memory_gb} GB` : ''}
                      </span>
                      <span className="cell-sub">
                        {terminal.last_seen_at
                          ? `Visto: ${formatDateTime(terminal.last_seen_at)}`
                          : 'Sin contacto'}
                      </span>
                    </td>
                    <td>
                      <Select
                        value={draft.printer_id ?? ''}
                        onChange={(event) => {
                          const nextId = event.target.value ? Number(event.target.value) : null;
                          const matched = printers.find((p) => p.id === nextId);
                          updateDraft(terminal.id, {
                            printer_id: nextId,
                            printer_name: matched ? matched.name : '',
                          });
                        }}
                        disabled={!canManage}
                        aria-label={`Impresora de ${terminal.name}`}
                      >
                        <option value="">Usar impresora predeterminada</option>
                        {printers.map((printer) => (
                          <option key={printer.id} value={printer.id}>
                            {printer.name}
                            {printer.connection_type === 'NETWORK'
                              ? ` (${printer.host}:${printer.port})`
                              : printer.connection_type === 'LOCAL'
                                ? ` (USB/Win)`
                                : ' (Web)'}
                          </option>
                        ))}
                      </Select>
                      <span className="cell-sub">Del catálogo en Configuración → Impresión</span>
                    </td>
                    <td>
                      <div className="terminal-status-cell">
                        <span className={`status-badge ${statusClass(terminal.status)}`}>
                          {statusLabel(terminal.status)}
                        </span>
                        <span
                          className={`status-badge ${
                            terminal.online ? 'status-ok' : 'status-muted'
                          }`}
                        >
                          <span className="status-dot" />
                          {terminal.online ? 'En línea' : 'Sin conexión'}
                        </span>
                      </div>
                      {terminal.approved_by ? (
                        <span className="cell-sub">Por: {terminal.approved_by}</span>
                      ) : null}
                    </td>
                    <td>
                      <div className="cell-actions">
                        {canManage ? (
                          <Button
                            size="small"
                            variant="secondary"
                            onClick={() => save(terminal)}
                            loading={savingId === terminal.id}
                          >
                            Guardar
                          </Button>
                        ) : null}
                        {canManage && terminal.status !== 'ACTIVE' ? (
                          <Button
                            size="small"
                            onClick={() => setStatus(terminal, 'ACTIVE')}
                            loading={actionId === terminal.id}
                          >
                            Autorizar
                          </Button>
                        ) : null}
                        {canManage && terminal.status === 'ACTIVE' ? (
                          <Button
                            size="small"
                            variant="danger"
                            onClick={() => setStatus(terminal, 'BLOCKED')}
                            loading={actionId === terminal.id}
                          >
                            Bloquear
                          </Button>
                        ) : null}
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        <div className="mobile-card-list">
          {terminals.map((terminal) => {
            const draft = drafts[terminal.id] ?? {
              name: terminal.name,
              printer_name: terminal.printer_name,
            };
            const isCurrent = currentTerminal?.id === terminal.id;
            return (
              <article key={terminal.id} className="pass-mobile-card">
                <div className="pass-mobile-head">
                  <span className="mono cell-strong">
                    {isCurrent ? 'ESTE EQUIPO · ' : ''}
                    {terminal.ip_address || 'IP no disponible'}
                  </span>
                  <span className={`status-badge ${statusClass(terminal.status)}`}>
                    {statusLabel(terminal.status)}
                  </span>
                </div>
                <div className="pass-mobile-meta">
                  <span>
                    {terminal.platform} · {terminal.browser} ·{' '}
                    {terminal.online ? 'En línea' : 'Sin conexión'}
                  </span>
                  {terminal.last_seen_at ? (
                    <span>Visto: {formatDateTime(terminal.last_seen_at)}</span>
                  ) : null}
                </div>
                <div className="form-stack">
                  <TextInput
                    value={draft.name}
                    onChange={(event) => updateDraft(terminal.id, { name: event.target.value })}
                    disabled={!canManage}
                    placeholder="Nombre del equipo"
                    aria-label={`Nombre de ${terminal.name}`}
                  />
                  <Select
                    value={draft.printer_id ?? ''}
                    onChange={(event) => {
                      const nextId = event.target.value ? Number(event.target.value) : null;
                      const matched = printers.find((p) => p.id === nextId);
                      updateDraft(terminal.id, {
                        printer_id: nextId,
                        printer_name: matched ? matched.name : '',
                      });
                    }}
                    disabled={!canManage}
                    aria-label={`Impresora de ${terminal.name}`}
                  >
                    <option value="">Usar impresora predeterminada</option>
                    {printers.map((printer) => (
                      <option key={printer.id} value={printer.id}>
                        {printer.name}
                      </option>
                    ))}
                  </Select>
                </div>
                <div className="pass-mobile-actions">
                  {canManage ? (
                    <Button
                      size="small"
                      variant="secondary"
                      onClick={() => save(terminal)}
                      loading={savingId === terminal.id}
                    >
                      Guardar
                    </Button>
                  ) : null}
                  {canManage && terminal.status !== 'ACTIVE' ? (
                    <Button
                      size="small"
                      onClick={() => setStatus(terminal, 'ACTIVE')}
                      loading={actionId === terminal.id}
                    >
                      Autorizar
                    </Button>
                  ) : null}
                  {canManage && terminal.status === 'ACTIVE' ? (
                    <Button
                      size="small"
                      variant="danger"
                      onClick={() => setStatus(terminal, 'BLOCKED')}
                      loading={actionId === terminal.id}
                    >
                      Bloquear
                    </Button>
                  ) : null}
                </div>
              </article>
            );
          })}
        </div>

        {terminals.length === 0 ? (
          <div className="empty-inline">
            Aún no hay terminales registradas. Al iniciar sesión desde otra PC, aparecerá aquí
            como pendiente.
          </div>
        ) : null}

        <p className="card-note">
          Si deja «Usar impresora predeterminada», la terminal usará la impresora marcada como
          predeterminada en <strong>Configuración → Impresión</strong> (por ejemplo, una impresora
          de red IP:Puerto 9100). También puede asignar una impresora específica por equipo.
        </p>
      </section>
    </div>
  );
}
