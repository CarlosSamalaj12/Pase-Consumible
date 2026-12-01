import type { CSSProperties } from 'react';

import type { PrintTicket } from '../types';
import { formatDateTime, formatMoneyPlain } from '../utils/format';

function copyLabel(ticket: PrintTicket, index: number): string {
  if (ticket.copies <= 1) return 'COPIA CLIENTE';
  if (index === 0) return 'COPIA HOTEL';
  if (index === ticket.copies - 1) return 'COPIA CLIENTE';
  return `COPIA ${index + 1}`;
}

export function Ticket({ ticket, index }: { ticket: PrintTicket; index: number }) {
  const pass = ticket.pass;
  const adultsAndChildren = `A${ticket.daily.adults} N${ticket.daily.children}`;
  const scale = Math.min(135, Math.max(80, ticket.hotel.ticket_font_scale || 100)) / 100;
  const style = { '--ticket-scale': String(scale) } as CSSProperties;

  return (
    <article className="ticket-copy" style={style}>
      <header className="ticket-head">
        {ticket.hotel.has_logo && ticket.hotel.logo_url ? (
          <div className="ticket-logo-image-wrap">
            <img
              src={ticket.hotel.logo_url}
              alt={ticket.hotel.name}
              className="ticket-logo-image"
            />
          </div>
        ) : (
          <div className="ticket-logo" aria-hidden="true">
            JL
          </div>
        )}
        <div className="ticket-hotel">{ticket.hotel.name}</div>
        <div className="ticket-tagline">{ticket.hotel.subtitle}</div>
      </header>

      <div className="ticket-folio-line">
        <span>N° {pass.folio}</span>
        <span>{adultsAndChildren}</span>
      </div>

      {pass.status === 'ANULADO' ? (
        <div className="ticket-cancelled">*** PASE ANULADO ***</div>
      ) : null}

      <div className="ticket-service">{pass.service_name}</div>

      {ticket.is_reprint ? (
        <div className="ticket-reprint">
          ** REIMPRESIÓN **
          <span>
            No. {ticket.reprint_no ?? 1} · {formatDateTime(ticket.printed_at)}
          </span>
        </div>
      ) : null}

      <div className="ticket-lines">
        <div className="ticket-line">
          <span>FECHA:</span>
          <span>{formatDateTime(pass.created_at)}</span>
        </div>
        <div className="ticket-line">
          <span>FORMA PAGO:</span>
          <span>{pass.payment_name}</span>
        </div>
        <div className="ticket-rule" />
        <div className="ticket-line">
          <span>AREA:</span>
          <span>{pass.area_name}</span>
        </div>
        <div className="ticket-line">
          <span>ADULTOS:</span>
          <span>{pass.adults}</span>
        </div>
        <div className="ticket-line">
          <span>NIÑOS:</span>
          <span>{pass.children}</span>
        </div>
        <div className="ticket-line ticket-total">
          <span>TOTAL:</span>
          <span>Q {formatMoneyPlain(pass.total).padStart(9, ' ')}</span>
        </div>
        <div className="ticket-line ticket-name">
          <span>NOMBRE:</span>
          <span>{pass.customer_name}</span>
        </div>
        <div className="ticket-line">
          <span>FACTURA:</span>
          <span>{pass.requires_invoice ? 'SÍ' : 'NO'}</span>
        </div>
      </div>

      <footer className="ticket-foot">
        <div className="ticket-copy-label">{copyLabel(ticket, index)}</div>
        <div className="ticket-legend">*Este documento no es una Factura*</div>
        <div className="ticket-printed">Impreso: {formatDateTime(ticket.printed_at)}</div>
      </footer>
    </article>
  );
}

export function TicketCopies({ ticket }: { ticket: PrintTicket }) {
  return (
    <div className="ticket-copies">
      {Array.from({ length: Math.max(1, ticket.copies) }).map((_, index) => (
        <Ticket key={index} ticket={ticket} index={index} />
      ))}
    </div>
  );
}
