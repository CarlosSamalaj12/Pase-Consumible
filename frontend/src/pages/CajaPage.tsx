import { useCallback, useEffect, useMemo, useState } from 'react';

import { Button } from '../components/Button';
import { Field, Select, TextArea, TextInput, Toggle } from '../components/Field';
import { Modal } from '../components/Modal';
import { PageHeader } from '../components/PageHeader';
import { StatsStrip } from '../components/StatsStrip';
import { StatusBadge } from '../components/StatusBadge';
import { VerifyCheck } from '../components/VerifyCheck';
import { useAuth } from '../hooks/useAuth';
import { usePrinters } from '../hooks/usePrinters';
import { useRealtime } from '../hooks/useRealtime';
import { useToast } from '../hooks/useToast';
import { api, ApiError, openPrintWindow } from '../services/api';
import type { CatalogBundle, Pass, PassListResponse } from '../types';
import {
  formatDateTime,
  formatMoney,
  formatTime,
  today,
} from '../utils/format';

type ModalMode = 'detail' | 'liquidate' | 'cancel' | 'edit';

interface ActivePass {
  pass: Pass;
  mode: ModalMode;
}

interface CajaFilters {
  date_from: string;
  date_to: string;
  status: string;
  service_type_id: number | '';
  area_id: number | '';
  payment_method_id: number | '';
  q: string;
}

const EMPTY_TOTALS = {
  passes: 0,
  adults: 0,
  children: 0,
  charged_total: 0,
  consumption_total: 0,
};

function ReadOnly({ label, value }: { label: string; value: string }) {
  return (
    <div className="readonly-item">
      <span className="readonly-label">{label}</span>
      <span className="readonly-value">{value}</span>
    </div>
  );
}

function PassModal({
  active,
  catalogs,
  onClose,
  onChanged,
}: {
  active: ActivePass;
  catalogs: CatalogBundle | null;
  onClose: () => void;
  onChanged: () => void;
}) {
  const { pass, mode } = active;
  const areas = catalogs?.areas ?? [];
  const { notify } = useToast();
  const { activePrinters, defaultPrinter, printingId, printPass } = usePrinters();
  const [selectedPrinterId, setSelectedPrinterId] = useState<number | null>(null);
  const [areaConsumo, setAreaConsumo] = useState(
    pass.area_consumo ?? pass.area_name,
  );
  const [monto, setMonto] = useState(
    pass.monto_cuenta !== null ? String(pass.monto_cuenta) : '',
  );
  const [noChk, setNoChk] = useState(pass.no_chk ?? '');
  const [reason, setReason] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const [editService, setEditService] = useState(pass.service_type_id);
  const [editArea, setEditArea] = useState(pass.area_id);
  const [editPayment, setEditPayment] = useState(pass.payment_method_id);
  const [editAdults, setEditAdults] = useState(pass.adults);
  const [editChildren, setEditChildren] = useState(pass.children);
  const [editName, setEditName] = useState(pass.customer_name);
  const [editInvoice, setEditInvoice] = useState(pass.requires_invoice);

  const title =
    mode === 'liquidate'
      ? `Liquidar pase N° ${pass.folio}`
      : mode === 'cancel'
        ? `Anular pase N° ${pass.folio}`
        : mode === 'edit'
          ? `Editar pase N° ${pass.folio}`
          : `Pase N° ${pass.folio}`;

  const liquidate = async () => {
    setError('');
    const amount = Number(monto);
    if (!areaConsumo) {
      setError('Seleccione el área donde consumió el cliente.');
      return;
    }
    if (!Number.isFinite(amount) || amount < 0) {
      setError('Ingrese un monto de cuenta válido.');
      return;
    }
    setSaving(true);
    try {
      await api.passes.liquidate(pass.id, {
        area_consumo: areaConsumo,
        monto_cuenta: amount,
        no_chk: noChk.trim() || undefined,
      });
      notify(`Consumo del pase N° ${pass.folio} registrado.`, 'success');
      onChanged();
      onClose();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo liquidar el pase.');
    } finally {
      setSaving(false);
    }
  };

  const cancel = async () => {
    setError('');
    setSaving(true);
    try {
      await api.passes.cancel(pass.id, reason.trim() || undefined);
      notify(`Pase N° ${pass.folio} anulado.`, 'success');
      onChanged();
      onClose();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo anular el pase.');
    } finally {
      setSaving(false);
    }
  };

  const saveEdit = async () => {
    setError('');
    if (!editName.trim()) {
      setError('El nombre del cliente es obligatorio.');
      return;
    }
    if (editAdults < 1) {
      setError('Debe haber al menos un adulto.');
      return;
    }
    setSaving(true);
    try {
      await api.passes.update(pass.id, {
        service_type_id: editService,
        area_id: editArea,
        payment_method_id: editPayment,
        adults: editAdults,
        children: editChildren,
        customer_name: editName,
        requires_invoice: editInvoice,
      });
      notify(`Pase N° ${pass.folio} actualizado.`, 'success');
      onChanged();
      onClose();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo actualizar el pase.');
    } finally {
      setSaving(false);
    }
  };

  const totalDifference =
    pass.monto_cuenta !== null ? pass.monto_cuenta - pass.total : null;

  return (
    <Modal
      open
      title={title}
      subtitle="Los datos originales del pase son de solo lectura."
      onClose={onClose}
      size="wide"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            Cerrar
          </Button>
          {mode === 'liquidate' ? (
            <Button onClick={liquidate} loading={saving}>
              {pass.status === 'LIQUIDADO' ? 'Actualizar liquidación' : 'Liquidar consumo'}
            </Button>
          ) : null}
          {mode === 'cancel' ? (
            <Button variant="danger" onClick={cancel} loading={saving}>
              Confirmar anulación
            </Button>
          ) : null}
          {mode === 'edit' ? (
            <Button onClick={saveEdit} loading={saving}>
              Guardar cambios
            </Button>
          ) : null}
          {mode === 'detail' ? (
            <>
              <Button variant="ghost" onClick={() => openPrintWindow(pass)}>
                Vista previa web
              </Button>
              <Button
                variant="secondary"
                loading={printingId === pass.id}
                onClick={async () => {
                  const res = await printPass(
                    pass,
                    selectedPrinterId ?? defaultPrinter?.id ?? null,
                  );
                  if (!res.ok && res.error) setError(res.error);
                }}
              >
                {pass.print_count === 0 ? 'Imprimir' : 'Reimprimir'}
              </Button>
            </>
          ) : null}
        </>
      }
    >
      <div className="modal-status-row">
        <StatusBadge status={pass.status} />
        <span className="modal-status-note">
          Emitido {formatDateTime(pass.created_at)} por {pass.seller_name}
        </span>
      </div>

      <div className="readonly-grid">
        <ReadOnly label="Folio" value={`N° ${pass.folio}`} />
        <ReadOnly label="Quien emitió" value={pass.seller_name} />
        <ReadOnly label="Servicio" value={pass.service_name} />
        <ReadOnly label="Cliente" value={pass.customer_name} />
        <ReadOnly label="Área" value={pass.area_name} />
        <ReadOnly label="Forma de pago" value={pass.payment_name} />
        <ReadOnly label="Adultos / Niños" value={`${pass.adults} / ${pass.children}`} />
        <ReadOnly label="Total del pase" value={formatMoney(pass.total)} />
        <ReadOnly label="Factura" value={pass.requires_invoice ? 'SÍ' : 'NO'} />
        <ReadOnly
          label="Consumo registrado"
          value={pass.monto_cuenta !== null ? formatMoney(pass.monto_cuenta) : 'No consumido'}
        />
        <ReadOnly label="No. CHK" value={pass.no_chk ?? '—'} />
        <ReadOnly
          label="Verificado"
          value={
            pass.verified
              ? `SÍ · ${pass.verified_by ?? 'Reportes'} (${formatDateTime(pass.verified_at)})`
              : 'Pendiente'
          }
        />
        <ReadOnly
          label="Diferencia (consumo - pase)"
          value={totalDifference !== null ? formatMoney(totalDifference) : '—'}
        />
        <ReadOnly
          label="Impresiones"
          value={`${pass.print_count} total · ${pass.reprint_count} reimpresión(es)`}
        />
      </div>

      {mode === 'edit' ? (
        <div className="settle-box">
          <p className="callout callout-warn">
            Está editando los datos originales del pase. El cambio se refleja en Recepción, Caja y
            Reportes, y requiere el permiso <span className="mono">passes.edit</span>.
          </p>
          <div className="field-grid">
            <Field label="Servicio" required>
              <Select
                value={editService}
                onChange={(event) => setEditService(Number(event.target.value))}
              >
                {(catalogs?.services ?? [])
                  .filter((service) => service.active || service.id === pass.service_type_id)
                  .map((service) => (
                    <option key={service.id} value={service.id}>
                      {service.name} · {formatMoney(service.price_adult)} /{' '}
                      {formatMoney(service.price_child)}
                    </option>
                  ))}
              </Select>
            </Field>
            <Field label="Área" required>
              <Select
                value={editArea}
                onChange={(event) => setEditArea(Number(event.target.value))}
              >
                {(catalogs?.areas ?? [])
                  .filter((area) => area.active || area.id === pass.area_id)
                  .map((area) => (
                    <option key={area.id} value={area.id}>
                      {area.name}
                    </option>
                  ))}
              </Select>
            </Field>
          </div>
          <div className="field-grid">
            <Field label="Forma de pago" required>
              <Select
                value={editPayment}
                onChange={(event) => setEditPayment(Number(event.target.value))}
              >
                {(catalogs?.payment_methods ?? [])
                  .filter(
                    (payment) => payment.active || payment.id === pass.payment_method_id,
                  )
                  .map((payment) => (
                    <option key={payment.id} value={payment.id}>
                      {payment.name}
                    </option>
                  ))}
              </Select>
            </Field>
            <Field label="Nombre del cliente" required>
              <TextInput
                value={editName}
                onChange={(event) => setEditName(event.target.value)}
                maxLength={90}
              />
            </Field>
          </div>
          <div className="field-grid">
            <Field label="Adultos" required>
              <TextInput
                type="number"
                inputMode="numeric"
                min={1}
                max={99}
                value={editAdults}
                onChange={(event) => setEditAdults(Number(event.target.value))}
              />
            </Field>
            <Field label="Niños">
              <TextInput
                type="number"
                inputMode="numeric"
                min={0}
                max={99}
                value={editChildren}
                onChange={(event) => setEditChildren(Number(event.target.value))}
              />
            </Field>
          </div>
          <div className="invoice-row">
            <div>
              <div className="field-label">¿Requiere factura?</div>
              <div className="field-hint">Actualice el indicador si es necesario.</div>
            </div>
            <Toggle checked={editInvoice} onChange={setEditInvoice} />
          </div>
        </div>
      ) : null}

      {mode === 'liquidate' ? (
        <div className="settle-box">
          <div className="section-heading">
            <h3>Registro de consumo</h3>
            <span className="section-hint">Solo estos campos</span>
          </div>
          {pass.status === 'LIQUIDADO' ? (
            <p className="callout callout-info">
              Este pase ya fue liquidado por {pass.liquidated_by ?? 'caja'}. Puede corregir los
              datos si es necesario.
            </p>
          ) : null}
          <div className="field-grid">
            <Field label="Área donde consumió" required>
              <Select
                value={areaConsumo}
                onChange={(event) => setAreaConsumo(event.target.value)}
              >
                {areas.map((area) => (
                  <option key={area.id} value={area.name}>
                    {area.name}
                    {area.active ? '' : ' (inactiva)'}
                  </option>
                ))}
              </Select>
            </Field>
            <Field label="Monto total de la cuenta" required>
              <TextInput
                type="number"
                inputMode="decimal"
                min="0"
                step="0.01"
                value={monto}
                onChange={(event) => setMonto(event.target.value)}
                placeholder="0.00"
              />
            </Field>
          </div>
          <Field label="No. CHK / Comanda">
            <TextInput
              value={noChk}
              onChange={(event) => setNoChk(event.target.value)}
              placeholder="Número de comanda de comida"
              maxLength={40}
            />
          </Field>
        </div>
      ) : null}

      {mode === 'cancel' ? (
        <div className="settle-box">
          <p className="callout callout-danger">
            La anulación no elimina el pase: queda registrado con su usuario y motivo. Esta acción
            no se puede revertir.
          </p>
          <Field label="Motivo de anulación">
            <TextArea
              rows={3}
              value={reason}
              onChange={(event) => setReason(event.target.value)}
              placeholder="Detalle opcional"
              maxLength={140}
            />
          </Field>
        </div>
      ) : null}

      {mode === 'detail' && pass.status === 'ANULADO' ? (
        <p className="callout callout-danger">
          Anulado por {pass.cancelled_by ?? '—'} el {formatDateTime(pass.cancelled_at)}.
          {pass.cancel_reason ? ` Motivo: ${pass.cancel_reason}` : ''}
        </p>
      ) : null}

      {mode === 'detail' && pass.status === 'LIQUIDADO' ? (
        <p className="callout callout-info">
          Liquidado por {pass.liquidated_by ?? '—'} el {formatDateTime(pass.liquidated_at)} en{' '}
          {pass.area_consumo ?? '—'} · Consumo {formatMoney(pass.monto_cuenta)}.
        </p>
      ) : null}

      {mode === 'detail' && activePrinters.length > 0 ? (
        <div className="print-selector-box">
          <Field label="Impresora para imprimir / reimprimir">
            <Select
              value={selectedPrinterId ?? defaultPrinter?.id ?? ''}
              onChange={(event) =>
                setSelectedPrinterId(event.target.value ? Number(event.target.value) : null)
              }
            >
              {activePrinters.map((printer) => (
                <option key={printer.id} value={printer.id}>
                  {printer.name}
                  {printer.connection_type === 'NETWORK'
                    ? ` · ${printer.host}:${printer.port}`
                    : printer.connection_type === 'LOCAL'
                      ? ' · USB/Win'
                      : ' · Navegador'}
                </option>
              ))}
            </Select>
          </Field>
        </div>
      ) : null}

      {error ? <div className="form-error">{error}</div> : null}
    </Modal>
  );
}

export function CajaPage() {
  const { can, canAny, user } = useAuth();
  const { printPass } = usePrinters();
  const { notify } = useToast();
  const [catalogs, setCatalogs] = useState<CatalogBundle | null>(null);
  const [filters, setFilters] = useState<CajaFilters>({
    date_from: today(),
    date_to: today(),
    status: '',
    service_type_id: '',
    area_id: '',
    payment_method_id: '',
    q: '',
  });
  const [data, setData] = useState<PassListResponse | null>(null);
  const [active, setActive] = useState<ActivePass | null>(null);
  const [showMoreFilters, setShowMoreFilters] = useState(false);
  const [statusBusyId, setStatusBusyId] = useState<number | null>(null);
  const [verifyBusyId, setVerifyBusyId] = useState<number | null>(null);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    try {
      const response = await api.passes.list({ ...filters, limit: 300 });
      setData(response);
      setError('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudieron cargar los pases.');
    } finally {
      setLoading(false);
    }
  }, [filters]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void load();
    }, 220);
    return () => window.clearTimeout(timer);
  }, [load]);

  useEffect(() => {
    api.catalogs
      .get()
      .then(setCatalogs)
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

  const areas = useMemo(() => catalogs?.areas ?? [], [catalogs]);
  const todayDate = today();
  const canModifyLiquidation = (pass: Pass) =>
    pass.status !== 'ANULADO' &&
    can('cashier.liquidate') &&
    (user?.role === 'ADMIN' || pass.business_date === todayDate);

  const statusCounts = useMemo(() => {
    const rows = data?.rows ?? [];
    return {
      all: rows.length,
      emitted: rows.filter((p) => p.status === 'EMITIDO').length,
      liquidated: rows.filter((p) => p.status === 'LIQUIDADO').length,
      cancelled: rows.filter((p) => p.status === 'ANULADO').length,
    };
  }, [data]);

  const updateFilter = <K extends keyof CajaFilters>(key: K, value: CajaFilters[K]) => {
    setFilters((current) => ({ ...current, [key]: value }));
  };

  const handleStatusChange = async (pass: Pass, nextStatus: 'EMITIDO' | 'LIQUIDADO') => {
    if (pass.status === nextStatus) return;
    setStatusBusyId(pass.id);
    try {
      await api.passes.setStatus(pass.id, nextStatus);
      notify(
        nextStatus === 'LIQUIDADO'
          ? `Pase N° ${pass.folio} marcado como Consumido.`
          : `Pase N° ${pass.folio} devuelto a No consumido.`,
        'success',
      );
      await load();
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo actualizar el estado del pase.',
        'error',
      );
    } finally {
      setStatusBusyId(null);
    }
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

  return (
    <div className="page">
      <PageHeader
        eyebrow="Caja · Tiempo real"
        title="Consumo y liquidación"
        subtitle="Cambie el estado de No consumido a Consumido o registre área, cuenta y No. CHK."
      />

      <StatsStrip totals={data?.totals ?? EMPTY_TOTALS} />

      <section className="caja-toolbar">
        <div className="status-pill-bar" role="tablist" aria-label="Filtrar por estado">
          {[
            { value: '', label: 'Todos', count: filters.status === '' ? statusCounts.all : null },
            {
              value: 'EMITIDO',
              label: 'No consumidos',
              count:
                filters.status === '' || filters.status === 'EMITIDO'
                  ? statusCounts.emitted
                  : null,
            },
            {
              value: 'LIQUIDADO',
              label: 'Consumidos',
              count:
                filters.status === '' || filters.status === 'LIQUIDADO'
                  ? statusCounts.liquidated
                  : null,
            },
            {
              value: 'ANULADO',
              label: 'Anulados',
              count:
                filters.status === '' || filters.status === 'ANULADO'
                  ? statusCounts.cancelled
                  : null,
            },
          ].map((pill) => (
            <button
              key={pill.label}
              type="button"
              role="tab"
              aria-selected={filters.status === pill.value}
              className={`status-filter-pill ${filters.status === pill.value ? 'is-active' : ''}`}
              onClick={() => updateFilter('status', pill.value)}
            >
              <span>{pill.label}</span>
              {pill.count !== null ? (
                <span className="status-filter-count mono">{pill.count}</span>
              ) : null}
            </button>
          ))}
        </div>

        <div className="search-bar-row">
          <div className="search-input-wrap">
            <svg
              className="search-input-icon"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              aria-hidden="true"
            >
              <circle cx="11" cy="11" r="7" />
              <path d="m20 20-3.5-3.5" />
            </svg>
            <input
              type="text"
              className="search-input"
              value={filters.q}
              onChange={(event) => updateFilter('q', event.target.value)}
              placeholder="Buscar folio, cliente, quien emitió o No. CHK..."
            />
            {filters.q ? (
              <button
                type="button"
                className="search-clear-btn"
                onClick={() => updateFilter('q', '')}
                aria-label="Limpiar búsqueda"
              >
                ×
              </button>
            ) : null}
          </div>
          <Button
            variant={showMoreFilters ? 'primary' : 'ghost'}
            onClick={() => setShowMoreFilters((prev) => !prev)}
            className="filters-toggle-btn"
          >
            {showMoreFilters ? 'Ocultar filtros' : 'Filtros'}
          </Button>
        </div>

        <div className={`card filter-card collapsible-filters ${showMoreFilters ? 'is-open' : ''}`}>
          <div className="filter-grid filter-grid-caja">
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
                {areas.map((area) => (
                  <option key={area.id} value={area.id}>
                    {area.name}
                  </option>
                ))}
              </Select>
            </Field>
            <Field label="Pago">
              <Select
                value={filters.payment_method_id}
                onChange={(event) =>
                  updateFilter(
                    'payment_method_id',
                    event.target.value ? Number(event.target.value) : '',
                  )
                }
              >
                <option value="">Todos</option>
                {catalogs?.payment_methods.map((payment) => (
                  <option key={payment.id} value={payment.id}>
                    {payment.name}
                  </option>
                ))}
              </Select>
            </Field>
          </div>
        </div>
      </section>

      {error ? <div className="form-error">{error}</div> : null}

      <section className="card table-card">
        <div className="section-heading">
          <h2>Pases del período</h2>
          <span className="section-hint">
            {data ? `${data.totals.passes} pase(s)` : 'Cargando…'}
          </span>
        </div>

        <div className="table-wrap desktop-only-table">
          <table className="table">
            <thead>
              <tr>
                <th>Folio</th>
                <th>Hora</th>
                <th>Cliente</th>
                <th>Quien Emitió</th>
                <th>Servicio</th>
                <th>Área</th>
                <th>Pago</th>
                <th>A/N</th>
                <th>Total</th>
                <th>Consumo</th>
                <th>No. CHK</th>
                <th>Estado</th>
                <th>Verificado</th>
                <th>Acciones</th>
              </tr>
            </thead>
            <tbody>
              {(data?.rows ?? []).map((pass) => {
                const canPrint =
                  (pass.print_count === 0 && canAny(['passes.view', 'cashier.view'])) ||
                  (pass.print_count > 0 && can('passes.reprint'));
                const canChangeStatus = canModifyLiquidation(pass);
                const canVerify = can('reports.verify');
                return (
                  <tr
                    key={pass.id}
                    className="row-clickable"
                    onClick={() => setActive({ pass, mode: 'detail' })}
                  >
                    <td className="mono cell-strong">{pass.folio}</td>
                    <td className="mono">{formatTime(pass.created_at)}</td>
                    <td>
                      <span className="cell-strong">{pass.customer_name}</span>
                      <span className="cell-sub">{pass.requires_invoice ? 'Factura' : 'Sin factura'}</span>
                    </td>
                    <td>
                      <span className="seller-pill">{pass.seller_name}</span>
                    </td>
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
                    <td className="mono">{pass.no_chk ?? '—'}</td>
                    <td onClick={(event) => event.stopPropagation()}>
                      {canChangeStatus ? (
                        <select
                          className={`status-inline-select ${
                            pass.status === 'LIQUIDADO' ? 'is-consumed' : 'is-pending'
                          }`}
                          value={pass.status}
                          disabled={statusBusyId === pass.id}
                          aria-label={`Estado del pase ${pass.folio}`}
                          onChange={(event) =>
                            void handleStatusChange(
                              pass,
                              event.target.value as 'EMITIDO' | 'LIQUIDADO',
                            )
                          }
                        >
                          <option value="EMITIDO">No consumido</option>
                          <option value="LIQUIDADO">Consumido</option>
                        </select>
                      ) : (
                        <StatusBadge status={pass.status} />
                      )}
                    </td>
                    <td className="verify-cell" onClick={(event) => event.stopPropagation()}>
                      <VerifyCheck
                        pass={pass}
                        canVerify={canVerify}
                        loading={verifyBusyId === pass.id}
                        onToggle={(next) => void handleToggleVerify(pass, next)}
                      />
                    </td>
                    <td className="cell-actions" onClick={(event) => event.stopPropagation()}>
                      <button
                        type="button"
                        className="text-button"
                        onClick={() => setActive({ pass, mode: 'detail' })}
                      >
                        Ver
                      </button>
                      {canChangeStatus ? (
                        <button
                          type="button"
                          className="text-button text-accent"
                          onClick={() => setActive({ pass, mode: 'liquidate' })}
                        >
                          Liquidar
                        </button>
                      ) : null}
                      {pass.status !== 'ANULADO' && can('passes.edit') ? (
                        <button
                          type="button"
                          className="text-button"
                          onClick={() => setActive({ pass, mode: 'edit' })}
                        >
                          Editar
                        </button>
                      ) : null}
                      {canPrint ? (
                        <button
                          type="button"
                          className="text-button"
                          onClick={() => void printPass(pass)}
                        >
                          {pass.print_count === 0 ? 'Imprimir' : 'Reimprimir'}
                        </button>
                      ) : null}
                      {pass.status !== 'ANULADO' && can('passes.cancel') ? (
                        <button
                          type="button"
                          className="text-button text-danger"
                          onClick={() => setActive({ pass, mode: 'cancel' })}
                        >
                          Anular
                        </button>
                      ) : null}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        <div className="mobile-card-list">
          {(data?.rows ?? []).map((pass) => {
            const canPrint =
              (pass.print_count === 0 && canAny(['passes.view', 'cashier.view'])) ||
              (pass.print_count > 0 && can('passes.reprint'));
            const diff = pass.monto_cuenta !== null ? pass.monto_cuenta - pass.total : null;
            return (
              <article
                key={pass.id}
                className={`pass-mobile-card ${pass.status === 'LIQUIDADO' ? 'is-settled' : ''}`}
                onClick={() => setActive({ pass, mode: 'detail' })}
              >
                <div className="pass-mobile-head">
                  <span className="folio-pill mono">
                    N° {pass.folio} · {formatTime(pass.created_at)}
                  </span>
                  <div
                    style={{ display: 'flex', alignItems: 'center', gap: '0.4rem' }}
                    onClick={(event) => event.stopPropagation()}
                  >
                    {canModifyLiquidation(pass) ? (
                      <select
                        className={`status-inline-select ${
                          pass.status === 'LIQUIDADO' ? 'is-consumed' : 'is-pending'
                        }`}
                        value={pass.status}
                        disabled={statusBusyId === pass.id}
                        aria-label={`Estado del pase ${pass.folio}`}
                        onChange={(event) =>
                          void handleStatusChange(
                            pass,
                            event.target.value as 'EMITIDO' | 'LIQUIDADO',
                          )
                        }
                      >
                        <option value="EMITIDO">No consumido</option>
                        <option value="LIQUIDADO">Consumido</option>
                      </select>
                    ) : (
                      <StatusBadge status={pass.status} />
                    )}
                    <VerifyCheck
                      pass={pass}
                      canVerify={can('reports.verify')}
                      loading={verifyBusyId === pass.id}
                      onToggle={(next) => void handleToggleVerify(pass, next)}
                    />
                  </div>
                </div>
                <div className="pass-mobile-title-row">
                  <div className="pass-mobile-name">{pass.customer_name}</div>
                  {diff !== null && diff > 0 ? (
                    <span className="diff-badge diff-extra mono">
                      +{formatMoney(diff)} excedente
                    </span>
                  ) : null}
                  {diff !== null && diff < 0 ? (
                    <span className="diff-badge diff-refund mono">
                      Reembolso {formatMoney(Math.abs(diff))}
                    </span>
                  ) : null}
                </div>
                <div className="pass-mobile-meta">
                  <span>
                    {pass.service_name} · {pass.area_name} · {pass.payment_name} · A{pass.adults} N
                    {pass.children}
                  </span>
                  <span>
                    Quien emitió: <strong>{pass.seller_name}</strong>
                    {pass.verified ? ` · Verificado ✓` : ''}
                  </span>
                </div>
                <div className="pass-mobile-metrics">
                  <div>
                    <span className="readonly-label">Pase prepago</span>
                    <strong className="mono">{formatMoney(pass.total)}</strong>
                  </div>
                  <div>
                    <span className="readonly-label">Consumo</span>
                    <strong
                      className={`mono ${
                        pass.monto_cuenta !== null ? 'metric-ok' : 'metric-pending'
                      }`}
                    >
                      {pass.monto_cuenta !== null ? formatMoney(pass.monto_cuenta) : 'Pendiente'}
                    </strong>
                  </div>
                  <div>
                    <span className="readonly-label">No. CHK</span>
                    <strong className="mono">{pass.no_chk ?? '—'}</strong>
                  </div>
                </div>
                <div
                  className="pass-mobile-actions-grid"
                  onClick={(event) => event.stopPropagation()}
                >
                  {canModifyLiquidation(pass) ? (
                    <Button
                      className="mobile-primary-cta"
                      onClick={() => setActive({ pass, mode: 'liquidate' })}
                    >
                      {pass.status === 'LIQUIDADO' ? 'Actualizar consumo' : 'Liquidar consumo'}
                    </Button>
                  ) : null}
                  {canPrint ? (
                    <Button
                      variant="secondary"
                      className="mobile-secondary-cta"
                      onClick={() => void printPass(pass)}
                    >
                      {pass.print_count === 0 ? 'Imprimir' : 'Ticket'}
                    </Button>
                  ) : null}
                </div>
                {(pass.status !== 'ANULADO' && (can('passes.edit') || can('passes.cancel'))) ? (
                  <div
                    className="pass-mobile-subactions"
                    onClick={(event) => event.stopPropagation()}
                  >
                    {can('passes.edit') ? (
                      <button
                        type="button"
                        className="text-button"
                        onClick={() => setActive({ pass, mode: 'edit' })}
                      >
                        Editar pase
                      </button>
                    ) : null}
                    {can('passes.cancel') ? (
                      <button
                        type="button"
                        className="text-button text-danger"
                        onClick={() => setActive({ pass, mode: 'cancel' })}
                      >
                        Anular pase
                      </button>
                    ) : null}
                  </div>
                ) : null}
              </article>
            );
          })}
        </div>

        {!loading && data?.rows.length === 0 ? (
          <div className="empty-inline">No hay pases con los filtros seleccionados.</div>
        ) : null}
      </section>

      {active ? (
        <PassModal
          active={active}
          catalogs={catalogs}
          onClose={() => setActive(null)}
          onChanged={() => void load()}
        />
      ) : null}
    </div>
  );
}
