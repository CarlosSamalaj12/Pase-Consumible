import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';

import { api } from '../services/api';
import type { PublicBranding } from '../types';

const DEFAULT_BRANDING: PublicBranding = {
  hotel_name: 'JARDINES DEL LAGO',
  hotel_subtitle: 'Pase Consumible',
  has_logo: false,
  logo_url: null,
  ticket_font_scale: 100,
  copies_per_print: 2,
  deployment_mode: 'LOCAL',
  auto_print_on_create: false,
};

interface BrandingContextValue {
  branding: PublicBranding;
  reload: () => Promise<void>;
}

const BrandingContext = createContext<BrandingContextValue>({
  branding: DEFAULT_BRANDING,
  reload: async () => undefined,
});

export function BrandingProvider({ children }: { children: ReactNode }) {
  const [branding, setBranding] = useState<PublicBranding>(DEFAULT_BRANDING);

  const reload = useCallback(async () => {
    try {
      const next = await api.public.branding();
      setBranding(next);
    } catch {
      // Mantener los valores actuales si el servidor no responde aún.
    }
  }, []);

  useEffect(() => {
    void reload();
    const onChanged = () => {
      void reload();
    };
    window.addEventListener('pases:branding-changed', onChanged);
    return () => window.removeEventListener('pases:branding-changed', onChanged);
  }, [reload]);

  const value = useMemo(() => ({ branding, reload }), [branding, reload]);
  return <BrandingContext.Provider value={value}>{children}</BrandingContext.Provider>;
}

export function useBranding(): BrandingContextValue {
  return useContext(BrandingContext);
}
