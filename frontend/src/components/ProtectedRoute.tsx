import type { ReactNode } from 'react';
import { Navigate, Outlet, useLocation } from 'react-router-dom';

import { useAuth } from '../hooks/useAuth';
import { BrandMark } from './BrandMark';

export function LoadingScreen({ label = 'Cargando…' }: { label?: string }) {
  return (
    <div className="loading-screen">
      <div className="loading-mark-wrap">
        <BrandMark size="large" />
      </div>
      <p>{label}</p>
    </div>
  );
}

export function ProtectedRoute() {
  const { user, ready } = useAuth();
  const location = useLocation();

  if (!ready) return <LoadingScreen label="Verificando sesión…" />;
  if (!user) {
    return <Navigate to="/login" replace state={{ from: location.pathname }} />;
  }
  return <Outlet />;
}

export function RequireAny({ permissions, children }: { permissions: string[]; children: ReactNode }) {
  const { canAny, ready } = useAuth();
  if (!ready) return <LoadingScreen />;
  if (!canAny(permissions)) {
    return (
      <div className="empty-state access-denied">
        <div className="empty-mark">—</div>
        <h2>Acceso restringido</h2>
        <p>Su rol no tiene permiso para ver este módulo. Consulte con el administrador.</p>
      </div>
    );
  }
  return <>{children}</>;
}

export function HomeRedirect() {
  const { canAny } = useAuth();
  if (canAny(['dashboard.view'])) return <Navigate to="/dashboard" replace />;
  if (canAny(['passes.create', 'passes.view'])) return <Navigate to="/recepcion" replace />;
  if (canAny(['cashier.view'])) return <Navigate to="/caja" replace />;
  if (canAny(['reports.view'])) return <Navigate to="/reportes" replace />;
  if (canAny(['settings.view', 'catalogs.manage', 'users.manage', 'permissions.manage'])) {
    return <Navigate to="/configuracion" replace />;
  }
  return <Navigate to="/login" replace />;
}
