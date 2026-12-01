import { useState, useSyncExternalStore } from 'react';

import { canInstall, promptInstall, subscribeInstallPrompt } from '../pwa';

export function InstallAppButton() {
  const available = useSyncExternalStore(subscribeInstallPrompt, canInstall, () => false);
  const [installing, setInstalling] = useState(false);

  if (!available) return null;

  const install = async () => {
    setInstalling(true);
    try {
      await promptInstall();
    } catch (error) {
      console.warn('No se pudo abrir la instalación de la aplicación.', error);
    } finally {
      setInstalling(false);
    }
  };

  return (
    <button
      type="button"
      className="install-button"
      onClick={install}
      disabled={installing}
      title="Instalar Pases en este dispositivo"
      aria-label="Instalar la aplicación"
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path
          d="M12 3v11m0 0 4-4m-4 4-4-4M4 17v3h16v-3"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
      <span className="install-button-label">{installing ? 'Instalando…' : 'Instalar app'}</span>
    </button>
  );
}
