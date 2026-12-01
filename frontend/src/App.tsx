import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';

import { AppLayout } from './components/AppLayout';
import {
  HomeRedirect,
  ProtectedRoute,
  RequireAny,
} from './components/ProtectedRoute';
import { AuthProvider } from './hooks/useAuth';
import { BrandingProvider } from './hooks/useBranding';
import { RealtimeProvider } from './hooks/useRealtime';
import { TerminalProvider } from './hooks/useTerminal';
import { ToastProvider } from './hooks/useToast';
import { CajaPage } from './pages/CajaPage';
import { ConfiguracionPage } from './pages/ConfiguracionPage';
import { DashboardPage } from './pages/DashboardPage';
import { ImprimirPage } from './pages/ImprimirPage';
import { LoginPage } from './pages/LoginPage';
import { RecepcionPage } from './pages/RecepcionPage';
import { ReportesPage } from './pages/ReportesPage';

export default function App() {
  return (
    <BrowserRouter>
      <BrandingProvider>
        <AuthProvider>
          <TerminalProvider>
            <RealtimeProvider>
              <ToastProvider>
                <Routes>
                <Route path="/login" element={<LoginPage />} />

                <Route element={<ProtectedRoute />}>
                  <Route path="/imprimir/:id" element={<ImprimirPage />} />

                  <Route element={<AppLayout />}>
                    <Route index element={<HomeRedirect />} />
                    <Route
                      path="/dashboard"
                      element={
                        <RequireAny
                          permissions={[
                            'dashboard.view',
                            'passes.view',
                            'cashier.view',
                            'reports.view',
                          ]}
                        >
                          <DashboardPage />
                        </RequireAny>
                      }
                    />
                    <Route
                      path="/recepcion"
                      element={
                        <RequireAny permissions={['passes.view', 'passes.create']}>
                          <RecepcionPage />
                        </RequireAny>
                      }
                    />
                    <Route
                      path="/caja"
                      element={
                        <RequireAny permissions={['cashier.view']}>
                          <CajaPage />
                        </RequireAny>
                      }
                    />
                    <Route
                      path="/reportes"
                      element={
                        <RequireAny permissions={['reports.view']}>
                          <ReportesPage />
                        </RequireAny>
                      }
                    />
                    <Route
                      path="/configuracion"
                      element={
                        <RequireAny
                          permissions={[
                            'settings.view',
                            'catalogs.view',
                            'catalogs.manage',
                            'users.view',
                            'users.manage',
                            'permissions.manage',
                            'terminals.view',
                            'terminals.manage',
                          ]}
                        >
                          <ConfiguracionPage />
                        </RequireAny>
                      }
                    />
                  </Route>
                </Route>

                <Route path="*" element={<Navigate to="/" replace />} />
                </Routes>
              </ToastProvider>
            </RealtimeProvider>
          </TerminalProvider>
        </AuthProvider>
      </BrandingProvider>
    </BrowserRouter>
  );
}
