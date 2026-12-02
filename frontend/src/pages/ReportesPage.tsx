import { useCallback, useEffect, useState } from 'react';

import { Button } from '../components/Button';
import { Field, Select, TextInput } from '../components/Field';
import { PageHeader } from '../components/PageHeader';
import { StatsStrip } from '../components/StatsStrip';
import { StatusBadge } from '../components/StatusBadge';
import { VerifyCheck } from '../components/VerifyCheck';
import { useAuth } from '../hooks/useAuth';
import { useRealtime } from '../hooks/useRealtime';
import { useToast } from '../hooks/useToast';
import { api, ApiError } from '../services/api';
import { exportPassesToExcel } from '../services/exportExcel';
import type { CatalogBundle, Pass, PassListResponse, SellerOption } from '../types';
import { formatDateTime, formatMoney, today } from '../utils/format';

interface ReportFilters {
  date_from: string;
  date_to: string;
  time_from: string;
  time_to: string;
  status: string;
  verified: string;
  service_type_id: number | '';
  area_id: number | '';
  payment_method_id: number | '';
  seller_id: number | '';
  q: string;
}

const EMPTY_TOTALS = {
  passes: 0,
  adults: 0,
  children: 0,
  charged_total: 0,
  consumption_total: 0,
};

function initialFilters(): ReportFilters {
  return {
    date_from: today(),
    date_to: today(),
    time_from: '',
    time_to: '',
    status: '',
    verified: '',
    service_type_id: '',
    area_id: '',
    payment_method_id: '',
    seller_id: '',
    q: '',
  };
}

export function ReportesPage() {
  const { can, user } = useAuth();
  const { notify } = useToast();
  const [filters, setFilters] = useState<ReportFilters>(initialFilters);
  const [catalogs, setCatalogs] = useState<CatalogBundle | null>(null);
  const [sellers, setSellers] = useState<SellerOption[]>([]);
  const [data, setData] = useState<PassListResponse | null>(null);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);
  const [exporting, setExporting] = useState(false);
  const [verifyBusyId, setVerifyBusyId] = useState<number | null>(null);
  const [showFilters, setShowFilters] = useState(false);

  const load = useCallback(async () => {
    try {
      const response = await api.reports.query({ ...filters, limit: 1000 });
      setData(response);
      setError('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo cargar el reporte.');
    } finally {
      setLoading(false);
    }
  }, [filters]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void load();
    }, 240);
    return () => window.clearTimeout(timer);
  }, [load]);

  useEffect(() => {
    Promise.all([api.catalogs.get(), api.reports.sellers()])
      .then(([bundle, sellerList]) => {
        setCatalogs(bundle);
        setSellers(sellerList);
      })
      .catch(() => undefined);
  }, []);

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

  const updateFilter = <K extends keyof ReportFilters>(key: K, value: ReportFilters[K]) => {
    setFilters((current) => ({ ...current, [key]: value }));
  };

  const handleToggleVerify = async (pass: Pass, nextVerified: boolean) => {
    setVerifyBusyId(pass.id);
    try {
      await api.passes.verify(pass.id, nextVerified);
      notify(
        nextVerified
          ? `Pase N° ${pass.folio} marcado como verificado.`
          : `Verificación removida del pase N° ${pass.folio}.`,
        'success',
      );
      await load();
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo actualizar la verificación.',
        'error',
      );
    } finally {
      setVerifyBusyId(null);
    }
  };

  const handleExport = async () => {
    if (!data || data.rows.length === 0) {
      notify('No hay datos para exportar con los filtros actuales.', 'info');
      return;
    }
    setExporting(true);
    try {
      const full = await api.reports.query({ ...filters, limit: 10_000 });
      await exportPassesToExcel({
        rows: full.rows,
        totals: full.totals,
        dateFrom: filters.date_from,
        dateTo: filters.date_to,
        generatedBy: user?.full_name ?? 'Sistema',
      });
      notify(`Reporte exportado con ${full.rows.length} pase(s).`, 'success');
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo generar el archivo de Excel.',
        'error',
      );
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="page">
      <PageHeader
        eyebrow="Reportes"
        title="Corte de pases"
        subtitle="Filtre por fecha, horario, servicio, área, pago, estado o vendedor."
        actions={
          <div className="page-actions-group">
            <Button
              variant="ghost"
              className="mobile-only-inline-btn"
              onClick={() => setShowFilters((prev) => !prev)}
            >
              {showFilters ? 'Ocultar filtros' : 'Filtros'}
            </Button>
            <Button variant="ghost" onClick={() => setFilters(initialFilters())}>
              Limpiar
            </Button>
            {can('reports.export') ? (
              <Button variant="secondary" onClick={handleExport} loading={exporting}>
                Exportar a Excel
              </Button>
            ) : null}
          </div>
        }
      />

      <section className={`card filter-card collapsible-filters ${showFilters ? 'is-open' : ''}`}>
        <div className="filter-grid filter-grid-report">
          <Field label="Desde">
            <TextInput
              type="date"
              value={filters.date_from}
              onChange={(event) => updateFilter('date_from', event.target.value)}
            />
          </Field>
          <Field label="Hasta">
            <TextInput
              type="date"
              value={filters.date_to}
              onChange={(event) => updateFilter('date_to', event.target.value)}
            />
          </Field>
          <Field label="Hora desde">
            <TextInput
              type="time"
              value={filters.time_from}
              onChange={(event) => updateFilter('time_from', event.target.value)}
            />
          </Field>
          <Field label="Hora hasta">
            <TextInput
              type="time"
              value={filters.time_to}
              onChange={(event) => updateFilter('time_to', event.target.value)}
            />
          </Field>
          <Field label="Servicio">
            <Select
              value={filters.service_type_id}
              onChange={(event) =>
                updateFilter(
                  'service_type_id',
                  event.target.value ? Number(event.target.value) : '',
                )
              }
            >
              <option value="">Todos</option>
              {catalogs?.services.map((service) => (
                <option key={service.id} value={service.id}>
                  {service.name}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Área">
            <Select
              value={filters.area_id}
              onChange={(event) =>
                updateFilter('area_id', event.target.value ? Number(event.target.value) : '')
              }
            >
              <option value="">Todas</option>
              {catalogs?.areas.map((area) => (
                <option key={area.id} value={area.id}>
                  {area.name}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Forma de pago">
            <Select
              value={filters.payment_method_id}
              onChange={(event) =>
                updateFilter(
                  'payment_method_id',
                  event.target.value ? Number(event.target.value) : '',
                )
              }
            >
              <option value="">Todas</option>
              {catalogs?.payment_methods.map((payment) => (
                <option key={payment.id} value={payment.id}>
                  {payment.name}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Estado">
            <Select
              value={filters.status}
              onChange={(event) => updateFilter('status', event.target.value)}
            >
              <option value="">Todos</option>
              <option value="EMITIDO">No consumido</option>
              <option value="LIQUIDADO">Consumido</option>
              <option value="ANULADO">Anulado</option>
            </Select>
          </Field>
          <Field label="Verificado">
            <Select
              value={filters.verified}
              onChange={(event) => updateFilter('verified', event.target.value)}
            >
              <option value="">Todos</option>
              <option value="1">Verificados</option>
              <option value="0">Sin verificar</option>
            </Select>
          </Field>
          <Field label="Quien emitió">
            <Select
              value={filters.seller_id}
              onChange={(event) =>
                updateFilter('seller_id', event.target.value ? Number(event.target.value) : '')
              }
            >
              <option value="">Todos</option>
              {sellers.map((seller) => (
                <option key={seller.id} value={seller.id}>
                  {seller.name}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Buscar">
            <TextInput
              value={filters.q}
              onChange={(event) => updateFilter('q', event.target.value)}
              placeholder="Nombre, folio o No. CHK"
            />
          </Field>
        </div>

        <div className="filter-footnote">
          Diferencia = consumo registrado − total cobrado por los pases. Un valor negativo indica
          reembolso pendiente.
        </div>
      </section>

      {error ? <div className="form-error">{error}</div> : null}

      <StatsStrip totals={data?.totals ?? EMPTY_TOTALS} />

      <section className="card table-card">
        <div className="section-heading">
          <h2>Detalle de pases</h2>
          <span className="section-hint">
            {loading ? 'Cargando…' : `${data?.totals.passes ?? 0} registro(s)`}
          </span>
        </div>

        <div className="table-wrap desktop-only-table">
          <table className="table">
            <thead>
              <tr>
                <th>Folio</th>
                <th>Fecha y hora</th>
                <th>Cliente</th>
                <th>Servicio</th>
                <th>Área</th>
                <th>Pago</th>
                <th>A/N</th>
                <th>Total</th>
                <th>Factura</th>
                <th>Consumo</th>
                <th>Área consumo</th>
                <th>No. CHK</th>
                <th>Estado</th>
                <th>Quien Emitió</th>
                <th>Verificado</th>
              </tr>
            </thead>
            <tbody>
              {(data?.rows ?? []).map((pass) => (
                <tr key={pass.id}>
                  <td className="mono cell-strong">{pass.folio}</td>
                  <td className="mono">{formatDateTime(pass.created_at)}</td>
                  <td className="cell-strong">{pass.customer_name}</td>
                  <td>{pass.service_name}</td>
                  <td>{pass.area_name}</td>
                  <td>{pass.payment_name}</td>
                  <td className="mono">
                    {pass.adults}/{pass.children}
                  </td>
                  <td className="mono">{formatMoney(pass.total)}</td>
                  <td className="mono">{pass.requires_invoice ? 'SÍ' : 'NO'}</td>
                  <td className="mono">
                    {pass.monto_cuenta !== null ? formatMoney(pass.monto_cuenta) : '—'}
                  </td>
                  <td>{pass.area_consumo ?? '—'}</td>
                  <td className="mono">{pass.no_chk ?? '—'}</td>
                  <td>
                    <StatusBadge status={pass.status} />
                  </td>
                  <td>
                    <span className="seller-pill">{pass.seller_name}</span>
                  </td>
                  <td className="verify-cell">
                    <VerifyCheck
                      pass={pass}
                      canVerify={can('reports.verify')}
                      loading={verifyBusyId === pass.id}
                      onToggle={(next) => void handleToggleVerify(pass, next)}
                    />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div className="mobile-card-list">
          {(data?.rows ?? []).map((pass) => (
            <article key={pass.id} className="pass-mobile-card">
              <div className="pass-mobile-head">
                <span className="mono cell-strong">N° {pass.folio}</span>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.4rem' }}>
                  <StatusBadge status={pass.status} />
                  <VerifyCheck
                    pass={pass}
                    canVerify={can('reports.verify')}
                    loading={verifyBusyId === pass.id}
                    onToggle={(next) => void handleToggleVerify(pass, next)}
                  />
                </div>
              </div>
              <div className="pass-mobile-name">{pass.customer_name}</div>
              <div className="pass-mobile-meta">
                <span>{formatDateTime(pass.created_at)}</span>
                <span>
                  {pass.service_name} · {pass.area_name} · {pass.payment_name}
                </span>
                <span>
                  Quien emitió: <strong>{pass.seller_name}</strong> · Factura:{' '}
                  {pass.requires_invoice ? 'SÍ' : 'NO'}
                  {pass.verified ? ' · Verificado ✓' : ''}
                </span>
              </div>
              <div className="pass-mobile-metrics">
                <div>
                  <span className="readonly-label">Cobrado</span>
                  <strong className="mono">{formatMoney(pass.total)}</strong>
                </div>
                <div>
                  <span className="readonly-label">Consumo</span>
                  <strong className="mono">
                    {pass.monto_cuenta !== null ? formatMoney(pass.monto_cuenta) : '—'}
                  </strong>
                </div>
                <div>
                  <span className="readonly-label">No. CHK</span>
                  <strong className="mono">{pass.no_chk ?? '—'}</strong>
                </div>
              </div>
            </article>
          ))}
        </div>

        {!loading && data?.rows.length === 0 ? (
          <div className="empty-inline">No hay pases para el período y filtros seleccionados.</div>
        ) : null}
      </section>
    </div>
  );
}
