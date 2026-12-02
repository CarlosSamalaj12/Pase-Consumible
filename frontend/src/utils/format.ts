export function formatMoney(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) return '—';
  return `Q ${value.toLocaleString('es-GT', {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

export function formatMoneyPlain(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) return '0.00';
  return value.toFixed(2);
}

export function formatDate(value: string | null | undefined): string {
  if (!value) return '—';
  const datePart = value.slice(0, 10);
  const [year, month, day] = datePart.split('-');
  if (!year || !month || !day) return value;
  return `${day}-${month}-${year}`;
}

export function formatDateTime(value: string | null | undefined): string {
  if (!value) return '—';
  const [date, time] = value.split(' ');
  return `${formatDate(date)}${time ? ` ${time.slice(0, 8)}` : ''}`;
}

export function formatTime(value: string | null | undefined): string {
  if (!value) return '—';
  return value.slice(11, 19) || '—';
}

export function today(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, '0');
  const day = String(now.getDate()).padStart(2, '0');
  return `${now.getFullYear()}-${month}-${day}`;
}

export function formatBytes(bytes: number): string {
  if (!bytes) return '0 KB';
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function statusLabel(status: string): string {
  switch (status) {
    case 'EMITIDO':
      return 'No consumido';
    case 'LIQUIDADO':
      return 'Consumido';
    case 'ANULADO':
      return 'Anulado';
    default:
      return status;
  }
}

export function passDateRangeLabel(from: string, to: string): string {
  if (from === to) return formatDate(from);
  return `${formatDate(from)} al ${formatDate(to)}`;
}
