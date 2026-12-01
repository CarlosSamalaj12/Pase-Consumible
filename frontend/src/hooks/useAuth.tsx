import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';

import { api, getToken, setToken } from '../services/api';
import type { User } from '../types';
import { hasAnyPermission, hasPermission } from '../utils/permissions';

interface AuthContextValue {
  user: User | null;
  permissions: string[];
  ready: boolean;
  login: (username: string, password: string) => Promise<void>;
  logout: () => void;
  refresh: () => Promise<void>;
  can: (permission: string) => boolean;
  canAny: (permissions: string[]) => boolean;
}

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<User | null>(null);
  const [permissions, setPermissions] = useState<string[]>([]);
  const [ready, setReady] = useState(false);

  const clearSession = useCallback(() => {
    setToken(null);
    setUser(null);
    setPermissions([]);
  }, []);

  useEffect(() => {
    let active = true;
    const onUnauthorized = () => clearSession();
    window.addEventListener('pases:unauthorized', onUnauthorized);

    async function boot() {
      if (!getToken()) {
        if (active) setReady(true);
        return;
      }
      try {
        const session = await api.me();
        if (!active) return;
        setUser(session.user);
        setPermissions(session.permissions);
      } catch {
        if (active) clearSession();
      } finally {
        if (active) setReady(true);
      }
    }

    void boot();
    return () => {
      active = false;
      window.removeEventListener('pases:unauthorized', onUnauthorized);
    };
  }, [clearSession]);

  const login = useCallback(async (username: string, password: string) => {
    const session = await api.login(username, password);
    setToken(session.token);
    setUser(session.user);
    setPermissions(session.permissions);
  }, []);

  const logout = useCallback(() => {
    void api.logout().catch(() => undefined);
    clearSession();
  }, [clearSession]);

  const refresh = useCallback(async () => {
    const session = await api.me();
    setUser(session.user);
    setPermissions(session.permissions);
  }, []);

  const value = useMemo<AuthContextValue>(
    () => ({
      user,
      permissions,
      ready,
      login,
      logout,
      refresh,
      can: (permission: string) => hasPermission(permissions, permission),
      canAny: (keys: string[]) => hasAnyPermission(permissions, keys),
    }),
    [user, permissions, ready, login, logout, refresh],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthContextValue {
  const context = useContext(AuthContext);
  if (!context) throw new Error('useAuth debe usarse dentro de AuthProvider');
  return context;
}
