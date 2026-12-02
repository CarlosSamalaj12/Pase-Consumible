import { useCallback, useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';

import { Button } from '../components/Button';
import { Field, TextInput } from '../components/Field';
import { PageHeader } from '../components/PageHeader';
import { StatusBadge } from '../components/StatusBadge';
import { useAuth } from '../hooks/useAuth';
import { usePrinters } from '../hooks/usePrinters';
import { useRealtime } from '../hooks/useRealtime';
import { api, ApiError } from '../services/api';
import type { DashboardResponse } from '../types';
import { formatMoney, formatTime, today } from '../utils/format';

function percent(part: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(100, Math.round((part / total) * 100));
}

export function DashboardPage() {
  const { can } = useAuth();
  const { printPass } = usePrinters();
  const navigate = useNavigate();
  const [date, setDate] = useState(today);
  const [data, setData] = useState<DashboardResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const response = await api.dashboard.today(date);
      setData(response);
      setError('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo cargar el dashboard.');
    } finally {
      setLoading(false);
    }
  }, [date]);

  useEffect(() => {
    void load();
  }, [load]);

  useRealtime(
    [
      'pass.created',
      'pass.updated',
      'pass.liquidated',
      'pass.cancelled',
      'pass.printed',
      'database.changed',
    ],
    () => {
      void load();
    },
  );

  const summary = data?.summary;
  const maxArea = Math.max(1, ...(data?.by_area.map((item) => item.charged_total) ?? [1]));
  const maxService = Math.max(1, ...(data?.by_service.map((item) => item.charged_total) ?? [1]));
  const totalPayment = data?.by_payment.reduce((acc, item) => acc + item.charged_total, 0) ?? 0;

  return (
    <div className="page">
      <PageHeader
        eyebrow="Tiempo real · Socket.IO"
        title="Dashboard de ventas"
        subtitle="Resumen en vivo por área, tipo de servicio, forma de pago y liquidaciones del día."
        actions={
          <div className="dashboard-header-controls">
            <Field label="Fecha operativa">
              <TextInput
                type="date"
                value={date}
                onChange={(event) => setDate(event.target.value)}
              />
            </Field>
            {can('passes.create') ? (
              <Button onClick={() => navigate('/recepcion')}>Emitir pase</Button>
            ) : null}
          </div>
        }
      />

      {error ? <div className="form-error">{error}</div> : null}

      <section className="dashboard-kpis" aria-label="Indicadores del día">
        <div className="kpi-card kpi-primary">
          <div className="kpi-label">Total cobrado</div>
          <div className="kpi-value mono">{formatMoney(summary?.charged_total ?? 0)}</div>
          <div className="kpi-meta">
            {summary?.passes ?? 0} pase(s) · A{summary?.adults ?? 0} N{summary?.children ?? 0}
          </div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Consumo en caja</div>
          <div className="kpi-value mono">{formatMoney(summary?.consumption_total ?? 0)}</div>
          <div className="kpi-meta">
            {summary?.liquidated ?? 0} consumido(s) · {summary?.emitted ?? 0} no consumido(s)
          </div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Reembolsos / Saldo</div>
          <div className="kpi-value mono">{formatMoney(summary?.refunds_due ?? 0)}</div>
          <div className="kpi-meta">
            Excedente consumido: {formatMoney(summary?.extra_paid ?? 0)}
          </div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Diferencia neta</div>
          <div
            className={`kpi-value mono ${(summary?.difference ?? 0) < 0 ? 'kpi-negative' : ''}`}
          >
            {formatMoney(summary?.difference ?? 0)}
          </div>
          <div className="kpi-meta">
            Factura solicitada: {summary?.invoice_count ?? 0} · Anulados: {summary?.cancelled ?? 0}
          </div>
        </div>
      </section>

      <div className="dashboard-grid">
        <section className="card">
          <div className="section-heading">
            <div>
              <h2>Desglose por área</h2>
              <p className="section-description">
                Ingresos, ocupación y consumo liquidado por ubicación del hotel.
              </p>
            </div>
            <span className="section-hint">En vivo</span>
          </div>

          {loading && !data ? (
            <div className="inline-loading">Cargando resumen…</div>
          ) : data && data.by_area.length > 0 ? (
            <div className="breakdown-list">
              {data.by_area.map((row) => (
                <div key={row.area_name} className="breakdown-item">
                  <div className="breakdown-top">
                    <div>
                      <div className="breakdown-name">{row.area_name}</div>
                      <div className="breakdown-sub">
                        {row.passes} pase(s) · {row.adults} adulto(s), {row.children} niño(s)
                        {row.liquidated_passes > 0
                          ? ` · ${row.liquidated_passes} liquidado(s) (${formatMoney(row.consumption_total)})`
                          : ''}
                      </div>
                    </div>
                    <div className="breakdown-amount mono">{formatMoney(row.charged_total)}</div>
                  </div>
                  <div className="breakdown-bar" aria-hidden="true">
                    <div
                      className="breakdown-bar-fill"
                      style={{ width: `${percent(row.charged_total, maxArea)}%` }}
                    />
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <div className="empty-inline">Sin movimientos registrados para esta fecha.</div>
          )}
        </section>

        <section className="card">
          <div className="section-heading">
            <div>
              <h2>Forma de pago</h2>
              <p className="section-description">Distribución de cobros en efectivo y tarjeta.</p>
            </div>
            <span className="section-hint">Cobrado</span>
          </div>

          {data && data.by_payment.length > 0 ? (
            <div className="payment-cards">
              {data.by_payment.map((row) => {
                const share = percent(row.charged_total, totalPayment);
                return (
                  <div key={row.payment_name} className="payment-tile">
                    <div className="payment-tile-head">
                      <span className="payment-tile-name">{row.payment_name}</span>
                      <span className="payment-tile-share mono">{share}%</span>
                    </div>
                    <div className="payment-tile-amount mono">
                      {formatMoney(row.charged_total)}
                    </div>
                    <div className="payment-tile-sub">{row.passes} pase(s)</div>
                    <div className="breakdown-bar" aria-hidden="true">
                      <div
                        className="breakdown-bar-fill breakdown-bar-brass"
                        style={{ width: `${share}%` }}
                      />
                    </div>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="empty-inline">Sin cobros registrados aún.</div>
          )}

          <div className="dashboard-divider" />

          <div className="section-heading">
            <div>
              <h2>Tipo de servicio</h2>
              <p className="section-description">Participación por tarifa emitida hoy.</p>
            </div>
          </div>

          {data && data.by_service.length > 0 ? (
            <div className="breakdown-list">
              {data.by_service.map((row) => (
                <div key={row.service_name} className="breakdown-item">
                  <div className="breakdown-top">
                    <div>
                      <div className="breakdown-name">{row.service_name}</div>
                      <div className="breakdown-sub">
                        {row.passes} pase(s) · A{row.adults} N{row.children}
                      </div>
                    </div>
                    <div className="breakdown-amount mono">{formatMoney(row.charged_total)}</div>
                  </div>
                  <div className="breakdown-bar" aria-hidden="true">
                    <div
                      className="breakdown-bar-fill breakdown-bar-amber"
                      style={{ width: `${percent(row.charged_total, maxService)}%` }}
                    />
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <div className="empty-inline">Sin servicios emitidos en esta fecha.</div>
          )}
        </section>
      </div>

      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Actividad reciente</h2>
            <p className="section-description">
              Últimos pases emitidos o liquidados en la fecha seleccionada.
            </p>
          </div>
          {can('cashier.view') ? (
            <Button size="small" variant="ghost" onClick={() => navigate('/caja')}>
              Ir a caja
            </Button>
          ) : null}
        </div>

        {data && data.recent.length > 0 ? (
          <>
            <div className="table-wrap desktop-only-table">
              <table className="table table-compact">
                <thead>
                  <tr>
                    <th>Folio</th>
                    <th>Hora</th>
                    <th>Cliente</th>
                    <th>Servicio</th>
                    <th>Área</th>
                    <th>Pago</th>
                    <th>A/N</th>
                    <th>Total</th>
                    <th>Consumo</th>
                    <th>Estado</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {data.recent.map((pass) => (
                    <tr key={pass.id}>
                      <td className="mono cell-strong">N° {pass.folio}</td>
                      <td className="mono">{formatTime(pass.created_at)}</td>
                      <td className="cell-strong">{pass.customer_name}</td>
                      <td>{pass.service_name}</td>
                      <td>{pass.area_name}</td>
                      <td>{pass.payment_name}</td>
                      <td className="mono">
                        {pass.adults}/{pass.children}
                      </td>
                      <td className="mono">{formatMoney(pass.total)}</td>
                      <td className="mono">
                        {pass.monto_cuenta !== null ? formatMoney(pass.monto_cuenta) : '—'}
                      </td>
                      <td>
                        <StatusBadge status={pass.status} />
                      </td>
                      <td>
                        {pass.print_count === 0 || can('passes.reprint') ? (
                          <button
                            type="button"
                            className="text-button"
                            onClick={() => void printPass(pass)}
                          >
                            {pass.print_count === 0 ? 'Imprimir' : 'Reimprimir'}
                          </button>
                        ) : null}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div className="mobile-card-list">
              {data.recent.map((pass) => (
                <article key={pass.id} className="pass-mobile-card">
                  <div className="pass-mobile-head">
                    <span className="mono cell-strong">N° {pass.folio}</span>
                    <StatusBadge status={pass.status} />
                  </div>
                  <div className="pass-mobile-name">{pass.customer_name}</div>
                  <div className="pass-mobile-meta">
                    <span>{pass.service_name}</span>
                    <span>
                      {pass.area_name} · {pass.payment_name}
                    </span>
                  </div>
                  <div className="pass-mobile-foot">
                    <span className="mono">
                      A{pass.adults} N{pass.children} · {formatTime(pass.created_at)}
                    </span>
                    <strong className="mono">{formatMoney(pass.total)}</strong>
                  </div>
                </article>
              ))}
            </div>
          </>
        ) : (
          <div className="empty-inline">Aún no hay actividad para mostrar en esta fecha.</div>
        )}
      </section>
    </div>
  );
}
