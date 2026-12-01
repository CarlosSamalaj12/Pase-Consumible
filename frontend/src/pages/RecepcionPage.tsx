import { useCallback, useEffect, useMemo, useState, type FormEvent } from 'react';

import { Button } from '../components/Button';
import { Field, Select, TextInput, Toggle } from '../components/Field';
import { Modal } from '../components/Modal';
import { PageHeader } from '../components/PageHeader';
import { StatsStrip } from '../components/StatsStrip';
import { StatusBadge } from '../components/StatusBadge';
import { useAuth } from '../hooks/useAuth';
import { useBranding } from '../hooks/useBranding';
import { usePrinters } from '../hooks/usePrinters';
import { useRealtime } from '../hooks/useRealtime';
import { useToast } from '../hooks/useToast';
import { api, ApiError, openPrintWindow } from '../services/api';
import type { CatalogBundle, PassListResponse, PassWithDaily } from '../types';
import { formatDateTime, formatMoney, formatTime, today } from '../utils/format';

interface FormState {
  service_type_id: number;
  area_id: number;
  payment_method_id: number;
  adults: number;
  children: number;
  customer_name: string;
  requires_invoice: boolean;
}

const EMPTY_FORM: FormState = {
  service_type_id: 0,
  area_id: 0,
  payment_method_id: 0,
  adults: 1,
  children: 0,
  customer_name: '',
  requires_invoice: false,
};

function PaymentIcon({ name }: { name: string }) {
  const upper = name.toUpperCase();
  if (upper.includes('TARJETA') || upper.includes('CARD')) {
    return (
      <svg className="chip-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
        <rect x="2.5" y="5.5" width="19" height="13" rx="2" />
        <path d="M2.5 10h19M6.5 14.5h4" />
      </svg>
    );
  }
  return (
    <svg className="chip-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
      <rect x="2.5" y="6" width="19" height="12" rx="2" />
      <circle cx="12" cy="12" r="2.5" />
    </svg>
  );
}

function StepperCard({
  label,
  priceHint,
  value,
  onChange,
  min = 0,
  max = 99,
}: {
  label: string;
  priceHint: string;
  value: number;
  onChange: (value: number) => void;
  min?: number;
  max?: number;
}) {
  return (
    <div className="stepper-card">
      <div className="stepper-info">
        <span className="stepper-label">{label}</span>
        <span className="stepper-hint mono">{priceHint}</span>
      </div>
      <div className="stepper-actions">
        <button
          type="button"
          className="stepper-btn stepper-minus"
          onClick={() => onChange(Math.max(min, value - 1))}
          disabled={value <= min}
          aria-label={`Restar ${label}`}
        >
          −
        </button>
        <span className="stepper-value mono">{value}</span>
        <button
          type="button"
          className="stepper-btn stepper-plus"
          onClick={() => onChange(Math.min(max, value + 1))}
          disabled={value >= max}
          aria-label={`Sumar ${label}`}
        >
          +
        </button>
      </div>
    </div>
  );
}

export function RecepcionPage() {
  const { can, canAny, user } = useAuth();
  const { branding } = useBranding();
  const { activePrinters, defaultPrinter, printingId, printPass } = usePrinters();
  const { notify } = useToast();
  const [catalogs, setCatalogs] = useState<CatalogBundle | null>(null);
  const [data, setData] = useState<PassListResponse | null>(null);
  const [form, setForm] = useState<FormState>(EMPTY_FORM);
  const [created, setCreated] = useState<PassWithDaily | null>(null);
  const [selectedPrinterId, setSelectedPrinterId] = useState<number | null>(null);
  const [printError, setPrintError] = useState('');
  const [error, setError] = useState('');
  const [loadError, setLoadError] = useState('');
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (selectedPrinterId === null && defaultPrinter) {
      setSelectedPrinterId(defaultPrinter.id);
    }
  }, [defaultPrinter, selectedPrinterId]);

  const loadCatalogs = useCallback(async () => {
    const bundle = await api.catalogs.get();
    setCatalogs(bundle);
    setForm((current) => ({
      ...current,
      service_type_id: bundle.services.some(
        (service) => service.active && service.id === current.service_type_id,
      )
        ? current.service_type_id
        : bundle.services.find((service) => service.active)?.id ?? 0,
      area_id: bundle.areas.some((area) => area.active && area.id === current.area_id)
        ? current.area_id
        : bundle.areas.find((area) => area.active)?.id ?? 0,
      payment_method_id: bundle.payment_methods.some(
        (payment) => payment.active && payment.id === current.payment_method_id,
      )
        ? current.payment_method_id
        : bundle.payment_methods.find((payment) => payment.active)?.id ?? 0,
    }));
  }, []);

  const loadPasses = useCallback(async () => {
    const response = await api.passes.list({
      date_from: today(),
      date_to: today(),
      limit: 8,
    });
    setData(response);
  }, []);

  useEffect(() => {
    let active = true;
    Promise.all([loadCatalogs(), loadPasses()])
      .catch((err) => {
        if (active) {
          setLoadError(err instanceof ApiError ? err.message : 'No se pudieron cargar los datos.');
        }
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [loadCatalogs, loadPasses]);

  useRealtime(
    [
      'pass.created',
      'pass.updated',
      'pass.cancelled',
      'pass.liquidated',
      'pass.printed',
      'catalog.changed',
      'settings.changed',
      'database.changed',
    ],
    (event) => {
      if (event.event === 'catalog.changed') void loadCatalogs().catch(() => undefined);
      void loadPasses().catch(() => undefined);
    },
  );

  const activeServices = useMemo(
    () => catalogs?.services.filter((service) => service.active) ?? [],
    [catalogs],
  );
  const activeAreas = useMemo(
    () => catalogs?.areas.filter((area) => area.active) ?? [],
    [catalogs],
  );
  const activePayments = useMemo(
    () => catalogs?.payment_methods.filter((payment) => payment.active) ?? [],
    [catalogs],
  );

  const selectedService = activeServices.find((service) => service.id === form.service_type_id);
  const selectedArea = activeAreas.find((area) => area.id === form.area_id);
  const selectedPayment = activePayments.find((payment) => payment.id === form.payment_method_id);
  const adultSubtotal = selectedService ? form.adults * selectedService.price_adult : 0;
  const childSubtotal = selectedService ? form.children * selectedService.price_child : 0;
  const total = adultSubtotal + childSubtotal;

  const updateForm = <K extends keyof FormState>(key: K, value: FormState[K]) => {
    setForm((current) => ({ ...current, [key]: value }));
  };

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError('');
    if (!form.service_type_id || !form.area_id || !form.payment_method_id) {
      setError('Seleccione servicio, área y forma de pago.');
      return;
    }
    if (!form.customer_name.trim()) {
      setError('El nombre del cliente es obligatorio.');
      return;
    }
    setSubmitting(true);
    try {
      const response = await api.passes.create({
        service_type_id: form.service_type_id,
        area_id: form.area_id,
        payment_method_id: form.payment_method_id,
        adults: form.adults,
        children: form.children,
        customer_name: form.customer_name,
        requires_invoice: form.requires_invoice,
      });
      setCreated(response);
      setPrintError('');
      setForm((current) => ({
        ...current,
        adults: 1,
        children: 0,
        customer_name: '',
        requires_invoice: false,
      }));
      notify(`Pase N° ${response.pass.folio} emitido.`, 'success');
      await loadPasses();

      const targetPrinter =
        activePrinters.find((p) => p.id === (selectedPrinterId ?? defaultPrinter?.id)) ??
        defaultPrinter;
      if (
        branding.auto_print_on_create &&
        targetPrinter &&
        targetPrinter.connection_type !== 'BROWSER'
      ) {
        const result = await printPass(response.pass, targetPrinter.id);
        if (!result.ok && result.error) {
          setPrintError(result.error);
        }
      }
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo emitir el pase.');
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="page">
      <PageHeader
        eyebrow="Recepción · Emisión rápida"
        title="Emitir pase"
        subtitle="Flujo guiado en 3 pasos con cálculo instantáneo, folio único y sincronización en vivo."
        actions={
          <div className="header-note">
            <span className="header-note-label">Recepcionista</span>
            <span className="header-note-value">{user?.full_name}</span>
          </div>
        }
      />

      {loadError ? <div className="form-error">{loadError}</div> : null}

      <StatsStrip
        totals={
          data?.daily ?? {
            passes: 0,
            adults: 0,
            children: 0,
            charged_total: 0,
            consumption_total: 0,
          }
        }
        showDailies
      />

      <div className="recepcion-grid">
        <form id="pass-create-form" className="card form-card" onSubmit={submit}>
          {loading ? <div className="inline-loading">Cargando catálogos…</div> : null}

          <section className="form-section">
            <div className="section-heading">
              <div className="step-heading">
                <span className="step-num">1</span>
                <h2>Tipo de servicio</h2>
              </div>
              <span className="section-hint">Adulto / Niño</span>
            </div>
            <div className="service-grid">
              {activeServices.map((service) => {
                const isSelected = service.id === form.service_type_id;
                return (
                  <button
                    key={service.id}
                    type="button"
                    className={`service-option ${isSelected ? 'is-selected' : ''}`}
                    onClick={() => updateForm('service_type_id', service.id)}
                  >
                    <div className="service-option-copy">
                      <span className="service-name">{service.name}</span>
                      <span className="service-prices mono">
                        {formatMoney(service.price_adult)}
                        <span className="service-sep">/</span>
                        {formatMoney(service.price_child)}
                      </span>
                    </div>
                    <span className="service-check" aria-hidden="true">
                      {isSelected ? '✓' : ''}
                    </span>
                  </button>
                );
              })}
              {!loading && activeServices.length === 0 ? (
                <div className="empty-inline">
                  No hay servicios activos. Revise Configuración → Catálogos.
                </div>
              ) : null}
            </div>
          </section>

          <section className="form-section">
            <div className="section-heading">
              <div className="step-heading">
                <span className="step-num">2</span>
                <h2>Área y forma de pago</h2>
              </div>
              <span className="section-hint">Selección en 1 toque</span>
            </div>

            <Field label="Área de consumo" required>
              <div className="chip-group" role="radiogroup" aria-label="Área">
                {activeAreas.map((area) => (
                  <button
                    key={area.id}
                    type="button"
                    className={`chip-option ${form.area_id === area.id ? 'is-selected' : ''}`}
                    onClick={() => updateForm('area_id', area.id)}
                  >
                    {area.name}
                  </button>
                ))}
              </div>
            </Field>

            <Field label="Forma de pago" required>
              <div className="chip-group chip-group-payments" role="radiogroup" aria-label="Forma de pago">
                {activePayments.map((payment) => (
                  <button
                    key={payment.id}
                    type="button"
                    className={`chip-option chip-option-icon ${
                      form.payment_method_id === payment.id ? 'is-selected' : ''
                    }`}
                    onClick={() => updateForm('payment_method_id', payment.id)}
                  >
                    <PaymentIcon name={payment.name} />
                    <span>{payment.name}</span>
                  </button>
                ))}
              </div>
            </Field>
          </section>

          <section className="form-section">
            <div className="section-heading">
              <div className="step-heading">
                <span className="step-num">3</span>
                <h2>Huéspedes y cliente</h2>
              </div>
              <span className="section-hint">Datos del ticket</span>
            </div>

            <div className="field-grid">
              <StepperCard
                label="Adultos"
                priceHint={`${formatMoney(selectedService?.price_adult ?? 0)} c/u`}
                value={form.adults}
                min={1}
                onChange={(value) => updateForm('adults', value)}
              />
              <StepperCard
                label="Niños"
                priceHint={`${formatMoney(selectedService?.price_child ?? 0)} c/u`}
                value={form.children}
                onChange={(value) => updateForm('children', value)}
              />
            </div>

            <div className="client-invoice-grid">
              <Field label="Nombre del cliente" hint="Se normaliza automáticamente a MAYÚSCULAS." required>
                <TextInput
                  value={form.customer_name}
                  onChange={(event) => updateForm('customer_name', event.target.value)}
                  placeholder="EJ. CARLOS MENDOZA"
                  maxLength={90}
                  autoComplete="off"
                  className="input-uppercase"
                />
              </Field>

              <Field label="¿Requiere factura?">
                <div className="invoice-toggle-wrap">
                  <Toggle
                    checked={form.requires_invoice}
                    onChange={(value) => updateForm('requires_invoice', value)}
                  />
                </div>
              </Field>
            </div>

            {error ? <div className="form-error">{error}</div> : null}
          </section>
        </form>

        <aside className="summary-column">
          <div className="summary-card">
            <div className="summary-card-head">
              <span className="eyebrow">Resumen del pase</span>
              <span className="summary-live-tag">
                <span className="summary-live-dot" />
                EN VIVO
              </span>
            </div>
            <div className="summary-service">
              {selectedService?.name ?? 'Seleccione un servicio'}
            </div>

            <div className="summary-dashed-rule" />

            <dl className="summary-lines">
              <div>
                <dt>
                  {form.adults}× Adulto ({formatMoney(selectedService?.price_adult ?? 0)})
                </dt>
                <dd className="mono">{formatMoney(adultSubtotal)}</dd>
              </div>
              {form.children > 0 ? (
                <div>
                  <dt>
                    {form.children}× Niño ({formatMoney(selectedService?.price_child ?? 0)})
                  </dt>
                  <dd className="mono">{formatMoney(childSubtotal)}</dd>
                </div>
              ) : null}
            </dl>

            <div className="summary-meta-list mono">
              <div>Área: {selectedArea?.name ?? '—'}</div>
              <div>Pago: {selectedPayment?.name ?? '—'}</div>
              <div>Cliente: {form.customer_name.trim().toUpperCase() || 'SIN NOMBRE'}</div>
              <div>Factura: {form.requires_invoice ? 'SÍ' : 'NO'}</div>
            </div>

            <div className="summary-dashed-rule" />

            <div className="summary-total">
              <span>Total a pagar</span>
              <strong>{formatMoney(total)}</strong>
            </div>

            <Button
              type="submit"
              form="pass-create-form"
              size="large"
              className="btn-full"
              loading={submitting}
              disabled={!can('passes.create')}
            >
              Emitir pase (2 copias)
            </Button>
            <p className="summary-note">
              Genera folio correlativo único y prepara 2 copias térmicas de 80 mm (Hotel y Cliente).
            </p>
          </div>

          <div className="card recent-card">
            <div className="section-heading">
              <h2>Últimos pases emitidos</h2>
              <span className="section-hint">Hoy</span>
            </div>

            {data && data.rows.length > 0 ? (
              <div className="recent-feed">
                {data.rows.map((pass) => {
                  const canPrint =
                    canAny(['passes.view', 'passes.reprint']) &&
                    (pass.print_count === 0 || can('passes.reprint'));
                  return (
                    <div key={pass.id} className="recent-row">
                      <div className="recent-row-main">
                        <div className="recent-row-title">
                          <span className="mono">N° {pass.folio}</span> · {pass.customer_name}
                        </div>
                        <div className="recent-row-meta">
                          <StatusBadge status={pass.status} />
                          <span className="mono">{formatMoney(pass.total)}</span>
                          <span className="mono">
                            A{pass.adults} N{pass.children} · {formatTime(pass.created_at)}
                          </span>
                        </div>
                      </div>
                      {canPrint ? (
                        <button
                          type="button"
                          className="recent-print-btn"
                          onClick={() => void printPass(pass)}
                          disabled={printingId === pass.id}
                          title={pass.print_count === 0 ? 'Imprimir pase' : 'Reimprimir pase'}
                          aria-label={pass.print_count === 0 ? 'Imprimir pase' : 'Reimprimir pase'}
                        >
                          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9">
                            <path d="M6 9V4h12v5M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2" />
                            <rect x="6" y="14" width="12" height="6" />
                          </svg>
                        </button>
                      ) : null}
                    </div>
                  );
                })}
              </div>
            ) : (
              <div className="empty-inline">Aún no hay pases emitidos hoy.</div>
            )}
          </div>
        </aside>
      </div>

      <Modal
        open={created !== null}
        title={created ? `Pase N° ${created.pass.folio} emitido` : 'Pase emitido'}
        subtitle="Entregue la copia del cliente para su consumo y reembolso en caja."
        onClose={() => {
          setCreated(null);
          setPrintError('');
        }}
        closeOnBackdrop={false}
        footer={
          <>
            <Button
              variant="ghost"
              onClick={() => {
                setCreated(null);
                setPrintError('');
              }}
            >
              Listo
            </Button>
            {created ? (
              <Button variant="secondary" onClick={() => openPrintWindow(created.pass)}>
                Vista previa web
              </Button>
            ) : null}
            {created ? (
              <Button
                loading={printingId === created.pass.id}
                onClick={async () => {
                  setPrintError('');
                  const res = await printPass(
                    created.pass,
                    selectedPrinterId ?? defaultPrinter?.id ?? null,
                  );
                  if (!res.ok && res.error) setPrintError(res.error);
                }}
              >
                {(() => {
                  const chosen =
                    activePrinters.find((p) => p.id === (selectedPrinterId ?? defaultPrinter?.id)) ??
                    defaultPrinter;
                  return chosen && chosen.connection_type !== 'BROWSER'
                    ? 'Imprimir directo (2 copias)'
                    : 'Imprimir 2 copias';
                })()}
              </Button>
            ) : null}
          </>
        }
      >
        {created ? (
          <div className="ticket-summary">
            <div className="ticket-summary-top">
              <div>
                <div className="eyebrow">Folio asignado</div>
                <div className="ticket-summary-folio">N° {created.pass.folio}</div>
              </div>
              <div className="ticket-summary-daily">
                <span>A{created.daily.adults}</span>
                <span>N{created.daily.children}</span>
              </div>
            </div>
            <dl className="summary-lines">
              <div>
                <dt>Cliente</dt>
                <dd>{created.pass.customer_name}</dd>
              </div>
              <div>
                <dt>Servicio</dt>
                <dd>{created.pass.service_name}</dd>
              </div>
              <div>
                <dt>Área / Pago</dt>
                <dd>
                  {created.pass.area_name} · {created.pass.payment_name}
                </dd>
              </div>
              <div>
                <dt>Emitido</dt>
                <dd>{formatDateTime(created.pass.created_at)}</dd>
              </div>
              <div>
                <dt>Total</dt>
                <dd className="mono">{formatMoney(created.pass.total)}</dd>
              </div>
            </dl>
            {activePrinters.length > 0 ? (
              <div className="print-selector-box">
                <Field label="Impresora de destino">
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
                            ? ` · USB/Win`
                            : ' · Navegador'}
                        {printer.delivery_mode === 'BRIDGE' ? ' (Puente VPS)' : ''}
                      </option>
                    ))}
                  </Select>
                </Field>
              </div>
            ) : null}
            {printError ? (
              <div className="form-error">
                {printError} Puede usar el botón «Vista previa web» como respaldo.
              </div>
            ) : null}
          </div>
        ) : null}
      </Modal>
    </div>
  );
}
