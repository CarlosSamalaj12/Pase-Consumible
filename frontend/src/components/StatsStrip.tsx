import type { PassTotals } from '../types';
import { formatMoney } from '../utils/format';

export function StatsStrip({
  totals,
  showDailies = false,
}: {
  totals: PassTotals;
  showDailies?: boolean;
}) {
  const difference = totals.consumption_total - totals.charged_total;

  return (
    <div className={`stats-strip ${showDailies ? 'stats-daily' : ''}`}>
      <div className="stat-card">
        <div className="stat-card-body">
          <div className="stat-label">{showDailies ? 'Pases hoy' : 'Pases'}</div>
          <div className="stat-value">{String(totals.passes).padStart(2, '0')}</div>
        </div>
        <div className="stat-icon stat-icon-primary" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
            <path d="M4 7a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v3a2 2 0 0 0 0 4v3a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-3a2 2 0 0 0 0-4V7Z" />
          </svg>
        </div>
      </div>

      <div className="stat-card">
        <div className="stat-card-body">
          <div className="stat-label">Adultos / Niños</div>
          <div className="stat-value mono stat-value-compact">
            A{totals.adults} · N{totals.children}
          </div>
        </div>
        <div className="stat-icon stat-icon-neutral" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
            <circle cx="9" cy="8" r="3" />
            <path d="M3 19a6 6 0 0 1 12 0" />
            <circle cx="17" cy="9" r="2.2" />
            <path d="M16 14a4.5 4.5 0 0 1 5 4.5" />
          </svg>
        </div>
      </div>

      <div className="stat-card">
        <div className="stat-card-body">
          <div className="stat-label">{showDailies ? 'Cobrado hoy' : 'Cobrado'}</div>
          <div className="stat-value stat-value-primary">{formatMoney(totals.charged_total)}</div>
        </div>
        <div className="stat-icon stat-icon-primary" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
            <rect x="3" y="6" width="18" height="12" rx="2" />
            <circle cx="12" cy="12" r="2.5" />
          </svg>
        </div>
      </div>

      <div className="stat-card">
        <div className="stat-card-body">
          <div className="stat-label">Consumo caja</div>
          <div className="stat-value">{formatMoney(totals.consumption_total)}</div>
        </div>
        <div className="stat-icon stat-icon-amber" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
            <path d="M6 3h12v18l-3-2-3 2-3-2-3 2V3Z" />
            <path d="M9 8h6M9 12h6" />
          </svg>
        </div>
      </div>

      <div className="stat-card stat-accent">
        <div className="stat-card-body">
          <div className="stat-label">Diferencia</div>
          <div className={`stat-value ${difference < 0 ? 'stat-value-danger' : ''}`}>
            {formatMoney(difference)}
          </div>
        </div>
        <div className="stat-icon stat-icon-terracotta" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
            <path d="M4 17 10 11l4 4 6-7" />
            <path d="M15 8h5v5" />
          </svg>
        </div>
      </div>
    </div>
  );
}
