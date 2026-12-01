import { useState } from 'react';

import { PageHeader } from '../components/PageHeader';
import { useAuth } from '../hooks/useAuth';
import { CatalogsTab } from './config/CatalogsTab';
import { GeneralTab } from './config/GeneralTab';
import { PermissionsTab } from './config/PermissionsTab';
import { PrintTab } from './config/PrintTab';
import { TerminalsTab } from './config/TerminalsTab';
import { UsersTab } from './config/UsersTab';

type TabId = 'general' | 'terminales' | 'catalogos' | 'usuarios' | 'permisos' | 'impresion';

const TABS: { id: TabId; label: string; permissions: string[] }[] = [
  { id: 'general', label: 'General y base de datos', permissions: ['settings.view'] },
  {
    id: 'terminales',
    label: 'Terminales',
    permissions: ['terminals.view', 'terminals.manage'],
  },
  {
    id: 'catalogos',
    label: 'Catálogos',
    permissions: ['catalogs.view', 'catalogs.manage'],
  },
  { id: 'usuarios', label: 'Usuarios', permissions: ['users.view', 'users.manage'] },
  { id: 'permisos', label: 'Permisos', permissions: ['permissions.manage'] },
  { id: 'impresion', label: 'Impresión', permissions: ['settings.view'] },
];

export function ConfiguracionPage() {
  const { canAny } = useAuth();
  const availableTabs = TABS.filter((tab) => canAny(tab.permissions));
  const [tab, setTab] = useState<TabId>(availableTabs[0]?.id ?? 'general');
  const activeTab = availableTabs.some((item) => item.id === tab)
    ? tab
    : (availableTabs[0]?.id ?? 'general');

  return (
    <div className="page">
      <PageHeader
        eyebrow="Configuración"
        title="Sistema"
        subtitle="Terminales, catálogos, base de datos, impresión, usuarios y permisos del hotel."
      />

      <div className="tabs" role="tablist">
        {availableTabs.map((item) => (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={activeTab === item.id}
            className={`tab ${activeTab === item.id ? 'is-active' : ''}`}
            onClick={() => setTab(item.id)}
          >
            {item.label}
          </button>
        ))}
      </div>

      {activeTab === 'general' ? <GeneralTab /> : null}
      {activeTab === 'terminales' ? <TerminalsTab /> : null}
      {activeTab === 'catalogos' ? <CatalogsTab /> : null}
      {activeTab === 'usuarios' ? <UsersTab /> : null}
      {activeTab === 'permisos' ? <PermissionsTab /> : null}
      {activeTab === 'impresion' ? <PrintTab /> : null}
    </div>
  );
}
