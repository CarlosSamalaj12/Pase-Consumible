import { useEffect, useRef, useState } from 'react';
import { useNavigate, useParams, useSearchParams } from 'react-router-dom';

import { Button } from '../components/Button';
import { TicketCopies } from '../components/Ticket';
import { useBranding } from '../hooks/useBranding';
import { useTerminal } from '../hooks/useTerminal';
import { api, ApiError } from '../services/api';
import type { PrintTicket, PublicBranding } from '../types';

function stampNow(): string {
  const now = new Date();
  const pad = (value: number) => String(value).padStart(2, '0');
  return (
    `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())} ` +
    `${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`
  );
}

function sampleTicket(branding: PublicBranding): PrintTicket {
  const stamp = stampNow();
  return {
    pass: {
      id: 0,
      folio: 14798,
      service_type_id: 1,
      service_name: 'PASE CONSUMIBLE',
      area_id: 2,
      area_name: 'RESTAURANTE',
      payment_method_id: 1,
      payment_name: 'EFECTIVO',
      adults: 2,
      children: 0,
      price_adult: 50,
      price_child: 0,
      total: 100,
      customer_name: 'CLIENTE DE PRUEBA',
      requires_invoice: false,
      status: 'EMITIDO',
      seller_id: 1,
      seller_name: 'PRUEBA DE IMPRESIÓN',
      area_consumo: null,
      monto_cuenta: null,
      no_chk: null,
      liquidated_at: null,
      liquidated_by: null,
      cancelled_at: null,
      cancelled_by: null,
      cancel_reason: null,
      verified: false,
      verified_at: null,
      verified_by: null,
      print_count: 0,
      reprint_count: 0,
      created_at: stamp,
      business_date: stamp.slice(0, 10),
    },
    daily: {
      passes: 13,
      adults: 13,
      children: 0,
      charged_total: 1200,
      consumption_total: 0,
    },
    is_reprint: false,
    reprint_no: null,
    copies: branding.copies_per_print || 2,
    printed_at: stamp,
    printed_by: 'PRUEBA DE IMPRESIÓN',
    hotel: {
      name: branding.hotel_name || 'JARDINES DEL LAGO',
      subtitle: branding.hotel_subtitle || 'Prueba de ticket 80 mm',
      has_logo: branding.has_logo,
      logo_url: branding.logo_url,
      ticket_font_scale: branding.ticket_font_scale || 100,
    },
  };
}

export function ImprimirPage() {
  const { id } = useParams<{ id: string }>();
  const [searchParams] = useSearchParams();
  const navigate = useNavigate();
  const { branding } = useBranding();
  const { terminal } = useTerminal();
  const isTest = id === 'prueba';
  const auto = searchParams.get('auto') === '1';
  const [ticket, setTicket] = useState<PrintTicket | null>(null);
  const [error, setError] = useState('');
  const requested = useRef(false);

  useEffect(() => {
    if (isTest) {
      setTicket(sampleTicket(branding));
      document.title = 'Prueba de impresión · 80 mm';
      return;
    }

    if (requested.current) return;
    requested.current = true;

    const numericId = Number(id);
    if (!Number.isFinite(numericId) || numericId <= 0) {
      setError('El pase indicado no es válido.');
      return;
    }

    api.passes
      .print(numericId)
      .then((response) => {
        setTicket(response);
        document.title = `Pase N° ${response.pass.folio} · Jardines del Lago`;
      })
      .catch((err) => {
        setError(err instanceof ApiError ? err.message : 'No se pudo preparar la impresión.');
      });
  }, [id, isTest, branding]);

  useEffect(() => {
    if (!ticket || !auto) return;
    const timer = window.setTimeout(() => window.print(), 700);
    return () => window.clearTimeout(timer);
  }, [ticket, auto]);

  const closeWindow = () => {
    window.close();
    window.setTimeout(() => {
      if (window.history.length > 1) navigate(-1);
      else navigate('/', { replace: true });
    }, 120);
  };

  return (
    <div className="print-page">
      <div className="print-toolbar no-print">
        <div>
          <h1>{isTest ? 'Prueba de impresión' : 'Impresión de pase'}</h1>
          <p>
            Ticket térmico de 80 mm
            {ticket ? ` · ${ticket.copies} copia(s)` : ''}
            {terminal?.printer_name ? ` · ${terminal.printer_name}` : ''}
            {ticket?.is_reprint ? ` · REIMPRESIÓN No. ${ticket.reprint_no}` : ''}
          </p>
        </div>
        <div className="print-actions">
          <Button variant="ghost" onClick={closeWindow}>
            Cerrar
          </Button>
          <Button onClick={() => window.print()} disabled={!ticket}>
            Imprimir
          </Button>
        </div>
      </div>

      {ticket?.is_reprint ? (
        <div className="print-notice no-print">
          Este ticket se marcará como <strong>REIMPRESIÓN No. {ticket.reprint_no}</strong> y quedará
          registrado a nombre de {ticket.printed_by}.
        </div>
      ) : null}

      {error ? (
        <div className="print-error">
          <div className="form-error">{error}</div>
          <Button variant="ghost" onClick={closeWindow}>
            Volver
          </Button>
        </div>
      ) : null}

      {!ticket && !error ? <div className="print-loading">Preparando el ticket…</div> : null}

      {ticket ? (
        <>
          <div className="print-paper">
            <TicketCopies ticket={ticket} />
          </div>
          <p className="print-help no-print">
            {terminal?.printer_name ? (
              <>
                Impresora configurada para esta terminal: <strong>{terminal.printer_name}</strong>.
                {' '}Elija esa impresora, papel de 80 mm, márgenes ninguno y escala 100 %.{' '}
              </>
            ) : (
              <>
                Esta terminal no tiene impresora asignada. Elija la impresora térmica, papel de 80
                mm, márgenes ninguno y escala 100 %.{' '}
              </>
            )}
            Cada copia saldrá en una página separada.
          </p>
        </>
      ) : null}
    </div>
  );
}
