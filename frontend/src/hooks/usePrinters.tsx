import { useCallback, useEffect, useMemo, useState } from 'react';

import { api, ApiError, openPrintWindow } from '../services/api';
import type { Pass, Printer } from '../types';
import { useRealtime } from './useRealtime';
import { useTerminal } from './useTerminal';
import { useToast } from './useToast';

export function usePrinters() {
  const { terminal } = useTerminal();
  const { notify } = useToast();
  const [printers, setPrinters] = useState<Printer[]>([]);
  const [printingId, setPrintingId] = useState<number | null>(null);

  const load = useCallback(async () => {
    try {
      const list = await api.printers.list();
      setPrinters(list);
    } catch {
      // Silencioso si el rol no tiene acceso o no hay sesion.
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  useRealtime(['printers.changed', 'terminals.changed', 'database.changed'], () => {
    void load();
  });

  const activePrinters = useMemo(
    () => printers.filter((printer) => printer.active),
    [printers],
  );

  const defaultPrinter = useMemo(() => {
    if (terminal?.printer_id) {
      const assigned = activePrinters.find((p) => p.id === terminal.printer_id);
      if (assigned) return assigned;
    }
    return activePrinters.find((p) => p.is_default) ?? activePrinters[0] ?? null;
  }, [activePrinters, terminal?.printer_id]);

  const printPass = useCallback(
    async (
      pass: Pass | number,
      explicitPrinterId?: number | null,
    ): Promise<{ ok: boolean; error?: string; usedBrowser?: boolean }> => {
      const passId = typeof pass === 'number' ? pass : pass.id;
      const target =
        explicitPrinterId != null
          ? activePrinters.find((p) => p.id === explicitPrinterId) ?? defaultPrinter
          : defaultPrinter;

      if (!target || target.connection_type === 'BROWSER') {
        openPrintWindow(passId);
        return { ok: true, usedBrowser: true };
      }

      setPrintingId(passId);
      try {
        const res = await api.passes.printDirect(passId, target.id);
        if (res.mode === 'BROWSER') {
          openPrintWindow(passId);
          return { ok: true, usedBrowser: true };
        }
        notify(res.message, 'success');
        return { ok: true, usedBrowser: false };
      } catch (err) {
        const message =
          err instanceof ApiError ? err.message : 'No se pudo enviar el ticket a la impresora.';
        notify(message, 'error');
        return { ok: false, error: message };
      } finally {
        setPrintingId(null);
      }
    },
    [activePrinters, defaultPrinter, notify],
  );

  return {
    printers,
    activePrinters,
    defaultPrinter,
    printingId,
    printPass,
    reload: load,
  };
}
