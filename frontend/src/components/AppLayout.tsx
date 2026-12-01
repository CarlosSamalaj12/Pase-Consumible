import { useMemo, useState, type ReactNode } from 'react';
import { NavLink, Outlet, useNavigate } from 'react-router-dom';

import { useAuth } from '../hooks/useAuth';
import { useBranding } from '../hooks/useBranding';
import { useToast } from '../hooks/useToast';
import { api, ApiError } from '../services/api';
import { capitalized } from '../utils/permissions';
import { BrandMark } from './BrandMark';
import { Button } from './Button';
import { Field, TextInput } from './Field';
import { InstallAppButton } from './InstallAppButton';
import { LiveBadge } from './LiveBadge';
import { Modal } from './Modal';

interface NavItem {
  to: string;
  label: string;
  shortLabel: string;
  caption: string;
  permissions: string[];
  icon: ReactNode;
}

const NAV_ITEMS: NavItem[] = [
  {
    to: '/dashboard',
    label: 'Dashboard',
    shortLabel: 'Inicio',
    caption: 'Ventas del día en vivo',
    permissions: ['dashboard.view', 'passes.view', 'cashier.view', 'reports.view'],
    icon: (
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
        <rect x="3" y="3" width="7" height="9" rx="1" />
        <rect x="14" y="3" width="7" height="5" rx="1" />
        <rect x="14" y="12" width="7" height="9" rx="1" />
        <rect x="3" y="16" width="7" height="5" rx="1" />
      </svg>
    ),
  },
  {
    to: '/recepcion',
    label: 'Recepción',
    shortLabel: 'Emitir',
    caption: 'Emisión de pases',
    permissions: ['passes.view', 'passes.create'],
    icon: (
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
        <path d="M4 7a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v3a2 2 0 0 0 0 4v3a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-3a2 2 0 0 0 0-4V7Z" />
        <path d="M12 9v6M9 12h6" />
      </svg>
    ),
  },
  {
    to: '/caja',
    label: 'Caja',
    shortLabel: 'Caja',
    caption: 'Consumo y liquidación',
    permissions: ['cashier.view'],
    icon: (
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
        <rect x="3" y="5" width="18" height="14" rx="2" />
        <path d="M3 10h18M7 15h4" />
      </svg>
    ),
  },
  {
    to: '/reportes',
    label: 'Reportes',
    shortLabel: 'Reportes',
    caption: 'Cortes y exportación',
    permissions: ['reports.view'],
    icon: (
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
        <path d="M5 19V9M12 19V5M19 19v-7M3 19h18" />
      </svg>
    ),
  },
  {
    to: '/configuracion',
    label: 'Configuración',
    shortLabel: 'Ajustes',
    caption: 'Catálogos y sistema',
    permissions: [
      'settings.view',
      'settings.manage',
      'catalogs.manage',
      'users.manage',
      'permissions.manage',
      'database.manage',
      'terminals.view',
      'terminals.manage',
    ],
    icon: (
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
        <circle cx="12" cy="12" r="3" />
        <path d="M19.4 15a1.6 1.6 0 0 0 .3 1.8l.1.1a2 2 0 0 1-2.8 2.8l-.1-.1a1.6 1.6 0 0 0-1.8-.3 1.6 1.6 0 0 0-1 1.5V21a2 2 0 0 1-4 0v-.1a1.6 1.6 0 0 0-1-1.5 1.6 1.6 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.6 1.6 0 0 0 .3-1.8 1.6 1.6 0 0 0-1.5-1H3a2 2 0 0 1 0-4h.1a1.6 1.6 0 0 0 1.5-1 1.6 1.6 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.6 1.6 0 0 0 1.8.3h.1a1.6 1.6 0 0 0 .9-1.5V3a2 2 0 0 1 4 0v.1a1.6 1.6 0 0 0 1 1.5 1.6 1.6 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.6 1.6 0 0 0-.3 1.8v.1a1.6 1.6 0 0 0 1.5.9H21a2 2 0 0 1 0 4h-.1a1.6 1.6 0 0 0-1.5 1Z" />
      </svg>
    ),
  },
];

export function AppLayout() {
  const { user, canAny, logout } = useAuth();
  const { branding } = useBranding();
  const { notify } = useToast();
  const navigate = useNavigate();
  const [passwordOpen, setPasswordOpen] = useState(false);
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [savingPassword, setSavingPassword] = useState(false);
  const [passwordError, setPasswordError] = useState('');

  const visibleNav = useMemo(
    () => NAV_ITEMS.filter((item) => canAny(item.permissions)),
    [canAny],
  );

  const dateLabel = useMemo(
    () =>
      new Date().toLocaleDateString('es-GT', {
        weekday: 'long',
        day: '2-digit',
        month: 'long',
        year: 'numeric',
      }),
    [],
  );

  const handleLogout = () => {
    logout();
    navigate('/login', { replace: true });
  };

  const handlePassword = async () => {
    setPasswordError('');
    setSavingPassword(true);
    try {
      await api.changePassword(currentPassword, newPassword);
      notify('Contraseña actualizada.', 'success');
      setPasswordOpen(false);
      setCurrentPassword('');
      setNewPassword('');
    } catch (error) {
      setPasswordError(
        error instanceof ApiError ? error.message : 'No se pudo cambiar la contraseña.',
      );
    } finally {
      setSavingPassword(false);
    }
  };

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="sidebar-brand">
          <BrandMark />
          <div className="brand-copy">
            <div className="brand-name">{branding.hotel_name}</div>
            <div className="brand-caption">{branding.hotel_subtitle}</div>
          </div>
        </div>

        <div className="sidebar-live-pill">
          <LiveBadge />
        </div>

        <nav className="sidebar-nav" aria-label="Módulos">
          {visibleNav.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              className={({ isActive }) => `nav-link ${isActive ? 'is-active' : ''}`}
            >
              <span className="nav-icon" aria-hidden="true">
                {item.icon}
              </span>
              <span className="nav-text">
                <span className="nav-label">{item.label}</span>
                <span className="nav-caption">{item.caption}</span>
              </span>
            </NavLink>
          ))}
        </nav>

        <div className="sidebar-footer">
          <div className="sidebar-note">Socket.IO · Térmica 80 mm</div>
        </div>
      </aside>

      <div className="main-area">
        <header className="topbar">
          <div className="topbar-mobile-brand">
            <BrandMark size="small" />
            <div className="topbar-mobile-copy">
              <span className="topbar-mobile-title">{branding.hotel_name}</span>
              <LiveBadge />
            </div>
          </div>
          <div className="topbar-date">{dateLabel}</div>
          <div className="topbar-user">
            <div className="user-chip">
              <span className="user-name">{user?.full_name}</span>
              <span className="user-role">{capitalized(user?.role ?? '')}</span>
            </div>
            <InstallAppButton />
            <button type="button" className="text-button" onClick={() => setPasswordOpen(true)}>
              Contraseña
            </button>
            <button type="button" className="text-button" onClick={handleLogout}>
              Salir
            </button>
          </div>
        </header>

        <main className="content">
          <Outlet />
        </main>
      </div>

      <nav className="mobile-bottom-nav" aria-label="Navegación principal móvil">
        {visibleNav.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            className={({ isActive }) => `bottom-nav-link ${isActive ? 'is-active' : ''}`}
          >
            <span className="bottom-nav-icon-pill" aria-hidden="true">
              <span className="bottom-nav-icon">{item.icon}</span>
            </span>
            <span className="bottom-nav-label">{item.shortLabel}</span>
          </NavLink>
        ))}
      </nav>

      <Modal
        open={passwordOpen}
        title="Cambiar contraseña"
        subtitle={`Usuario: ${user?.username ?? ''}`}
        onClose={() => setPasswordOpen(false)}
        size="narrow"
        footer={
          <>
            <Button variant="ghost" onClick={() => setPasswordOpen(false)}>
              Cancelar
            </Button>
            <Button
              onClick={handlePassword}
              loading={savingPassword}
              disabled={!currentPassword || newPassword.length < 6}
            >
              Guardar contraseña
            </Button>
          </>
        }
      >
        <div className="form-stack">
          <Field label="Contraseña actual" required>
            <TextInput
              type="password"
              value={currentPassword}
              onChange={(event) => setCurrentPassword(event.target.value)}
              autoComplete="current-password"
            />
          </Field>
          <Field label="Nueva contraseña" hint="Mínimo 6 caracteres." required>
            <TextInput
              type="password"
              value={newPassword}
              onChange={(event) => setNewPassword(event.target.value)}
              autoComplete="new-password"
            />
          </Field>
          {passwordError ? <div className="form-error">{passwordError}</div> : null}
        </div>
      </Modal>
    </div>
  );
}
