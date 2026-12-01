import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';

import { TerminalGate } from '../components/TerminalGate';
import { api, ApiError } from '../services/api';
import { collectTerminalInfo } from '../terminal';
import type { Terminal } from '../types';
import { useAuth } from './useAuth';

interface TerminalContextValue {
  terminal: Terminal | null;
  loading: boolean;
  error: string;
  refresh: () => Promise<Terminal | null>;
  approveCurrent: () => Promise<void>;
}

const TerminalContext = createContext<TerminalContextValue | null>(null);

export function TerminalProvider({ children }: { children: ReactNode }) {
  const { user } = useAuth();
  const [terminal, setTerminal] = useState<Terminal | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const refresh = useCallback(async (): Promise<Terminal | null> => {
    if (!user) {
      setTerminal(null);
      setLoading(false);
      setError('');
      return null;
    }
    setLoading(true);
    try {
      const result = await api.terminals.register(collectTerminalInfo());
      setTerminal(result);
      setError('');
      return result;
    } catch (err) {
      setError(
        err instanceof ApiError
          ? err.message
          : 'No se pudo registrar este equipo ante el servidor.',
      );
      return null;
    } finally {
      setLoading(false);
    }
  }, [user]);

  useEffect(() => {
    if (!user) {
      setTerminal(null);
      setError('');
      setLoading(false);
      return;
    }

    let active = true;
    void refresh();

    const timer = window.setInterval(() => {
      if (active) void refresh();
    }, 60_000);

    const checkPresence = () => {
      if (active && document.visibilityState === 'visible') void refresh();
    };
    window.addEventListener('focus', checkPresence);
    document.addEventListener('visibilitychange', checkPresence);

    return () => {
      active = false;
      window.clearInterval(timer);
      window.removeEventListener('focus', checkPresence);
      document.removeEventListener('visibilitychange', checkPresence);
    };
  }, [user, refresh]);

  const approveCurrent = useCallback(async () => {
    if (!terminal) return;
    const updated = await api.terminals.approve(terminal.id);
    setTerminal(updated);
    setError('');
  }, [terminal]);

  const value = useMemo<TerminalContextValue>(
    () => ({ terminal, loading, error, refresh, approveCurrent }),
    [terminal, loading, error, refresh, approveCurrent],
  );

  if (!user) return <>{children}</>;
  if (!terminal && !error) {
    return (
      <div className="loading-screen">
        <div className="loading-mark">JL</div>
        <div>Verificando autorización de este equipo…</div>
      </div>
    );
  }
  if (!terminal || terminal.status !== 'ACTIVE') {
    return (
      <TerminalContext.Provider value={value}>
        <TerminalGate />
      </TerminalContext.Provider>
    );
  }

  return <TerminalContext.Provider value={value}>{children}</TerminalContext.Provider>;
}

export function useTerminal(): TerminalContextValue {
  const context = useContext(TerminalContext);
  if (!context) throw new Error('useTerminal debe usarse dentro de TerminalProvider');
  return context;
}
