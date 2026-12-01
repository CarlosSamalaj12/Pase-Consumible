import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { io, type Socket } from 'socket.io-client';

import { getToken } from '../services/api';
import type { RealtimeEvent } from '../types';
import { useAuth } from './useAuth';

export type RealtimeStatus = 'connecting' | 'online' | 'offline';

type Listener = (event: RealtimeEvent) => void;

interface RealtimeContextValue {
  status: RealtimeStatus;
  subscribe: (listener: Listener) => () => void;
}

const RealtimeContext = createContext<RealtimeContextValue | null>(null);

export function RealtimeProvider({ children }: { children: ReactNode }) {
  const { user } = useAuth();
  const [status, setStatus] = useState<RealtimeStatus>('connecting');
  const listeners = useRef<Set<Listener>>(new Set());

  useEffect(() => {
    if (!user) {
      setStatus('offline');
      return;
    }

    const token = getToken();
    if (!token) {
      setStatus('offline');
      return;
    }

    setStatus('connecting');
    const socket: Socket = io({
      path: '/socket.io',
      auth: { token },
      query: { token },
      transports: ['websocket', 'polling'],
      reconnection: true,
      reconnectionAttempts: Infinity,
      reconnectionDelay: 1000,
      reconnectionDelayMax: 15000,
    });

    socket.on('connect', () => {
      setStatus('online');
    });

    socket.on('disconnect', () => {
      setStatus('offline');
    });

    socket.on('connect_error', () => {
      setStatus('offline');
    });

    socket.io.on('reconnect_attempt', () => {
      setStatus('connecting');
    });

    socket.on('realtime', (event: RealtimeEvent) => {
      if (!event || !event.event) return;
      if (event.event === 'settings.changed') {
        window.dispatchEvent(new Event('pases:branding-changed'));
      }
      listeners.current.forEach((listener) => {
        try {
          listener(event);
        } catch {
          // Un suscriptor defectuoso no debe interrumpir a los demás.
        }
      });
    });

    return () => {
      socket.removeAllListeners();
      socket.disconnect();
    };
  }, [user]);

  const subscribe = useCallback((listener: Listener) => {
    listeners.current.add(listener);
    return () => {
      listeners.current.delete(listener);
    };
  }, []);

  const value = useMemo(() => ({ status, subscribe }), [status, subscribe]);
  return <RealtimeContext.Provider value={value}>{children}</RealtimeContext.Provider>;
}

export function useRealtimeStatus(): RealtimeStatus {
  const context = useContext(RealtimeContext);
  return context?.status ?? 'offline';
}

/** Suscribe un handler a una lista de eventos en tiempo real vía Socket.IO. */
export function useRealtime(events: string[], handler: (event: RealtimeEvent) => void): void {
  const context = useContext(RealtimeContext);
  const handlerRef = useRef(handler);
  handlerRef.current = handler;
  const key = events.join('|');

  useEffect(() => {
    if (!context) return;
    const unsubscribe = context.subscribe((event) => {
      if (events.length === 0 || events.includes(event.event)) {
        handlerRef.current(event);
      }
    });
    return unsubscribe;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [context, key]);
}
