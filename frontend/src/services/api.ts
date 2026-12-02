import type {
  Area,
  AreaPayload,
  CatalogBundle,
  CreatePassPayload,
  CreateUserPayload,
  DashboardResponse,
  DatabaseCheck,
  DatabaseSwitchResponse,
  DeploymentMode,
  DirectPrintResponse,
  LiquidatePayload,
  LocalDevicesResponse,
  LoginResponse,
  MeResponse,
  Pass,
  PassDetail,
  PassFilters,
  PassListResponse,
  PassWithDaily,
  PaymentMethod,
  PaymentPayload,
  PermissionMatrix,
  PrintAgent,
  Printer,
  PrinterPayload,
  PrintTicket,
  PublicBranding,
  Role,
  SellerOption,
  ServicePayload,
  ServiceType,
  RegisterTerminalPayload,
  Settings,
  Terminal,
  UpdatePassPayload,
  UpdateTerminalPayload,
  UpdateUserPayload,
  User,
} from '../types';
import { getTerminalKey } from '../terminal';

const TOKEN_KEY = 'pases.token';

export function getToken(): string {
  return localStorage.getItem(TOKEN_KEY) ?? '';
}

export function setToken(token: string | null): void {
  if (token) localStorage.setItem(TOKEN_KEY, token);
  else localStorage.removeItem(TOKEN_KEY);
}

export class ApiError extends Error {
  status: number;

  constructor(message: string, status: number) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
  }
}

function buildQuery(query?: Record<string, unknown>): string {
  if (!query) return '';
  const params = new URLSearchParams();
  Object.entries(query).forEach(([key, value]) => {
    if (value === undefined || value === null || value === '') return;
    params.set(key, String(value));
  });
  const serialized = params.toString();
  return serialized ? `?${serialized}` : '';
}

async function request<T>(path: string, options: RequestInit = {}): Promise<T> {
  const token = getToken();
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    ...(options.headers as Record<string, string> | undefined),
  };
  if (token) headers.Authorization = `Bearer ${token}`;
  const terminalKey = getTerminalKey();
  if (terminalKey) headers['X-Terminal-Key'] = terminalKey;

  const response = await fetch(`/api${path}`, { ...options, headers });
  const text = await response.text();
  let data: unknown = null;
  try {
    data = text ? JSON.parse(text) : null;
  } catch {
    data = null;
  }

  if (!response.ok) {
    if (response.status === 401 && !path.startsWith('/auth/login')) {
      window.dispatchEvent(new Event('pases:unauthorized'));
    }
    const message =
      typeof data === 'object' && data !== null && 'error' in data
        ? String((data as { error: unknown }).error)
        : `No se pudo completar la solicitud (${response.status}).`;
    throw new ApiError(message, response.status);
  }
  return data as T;
}

export const api = {
  public: {
    branding(): Promise<PublicBranding> {
      return request('/public/branding');
    },
  },

  dashboard: {
    today(date?: string): Promise<DashboardResponse> {
      return request(`/dashboard/today${buildQuery({ date })}`);
    },
  },

  login(username: string, password: string): Promise<LoginResponse> {
    return request('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    });
  },

  me(): Promise<MeResponse> {
    return request('/auth/me');
  },

  logout(): Promise<unknown> {
    return request('/auth/logout', { method: 'POST' });
  },

  changePassword(current_password: string, new_password: string): Promise<unknown> {
    return request('/auth/password', {
      method: 'PUT',
      body: JSON.stringify({ current_password, new_password }),
    });
  },

  passes: {
    list(filters?: PassFilters): Promise<PassListResponse> {
      return request(`/passes${buildQuery(filters as Record<string, unknown>)}`);
    },
    create(payload: CreatePassPayload): Promise<PassWithDaily> {
      return request('/passes', { method: 'POST', body: JSON.stringify(payload) });
    },
    detail(id: number): Promise<PassDetail> {
      return request(`/passes/${id}`);
    },
    update(id: number, payload: UpdatePassPayload): Promise<PassWithDaily> {
      return request(`/passes/${id}`, { method: 'PATCH', body: JSON.stringify(payload) });
    },
    liquidate(id: number, payload: LiquidatePayload): Promise<PassWithDaily> {
      return request(`/passes/${id}/cashier`, {
        method: 'PATCH',
        body: JSON.stringify(payload),
      });
    },
    cancel(id: number, reason?: string): Promise<PassWithDaily> {
      return request(`/passes/${id}/cancel`, {
        method: 'POST',
        body: JSON.stringify({ reason: reason || null }),
      });
    },
    setStatus(id: number, status: 'EMITIDO' | 'LIQUIDADO'): Promise<PassWithDaily> {
      return request(`/passes/${id}/status`, {
        method: 'PATCH',
        body: JSON.stringify({ status }),
      });
    },
    verify(id: number, verified: boolean): Promise<PassWithDaily> {
      return request(`/passes/${id}/verify`, {
        method: 'PATCH',
        body: JSON.stringify({ verified }),
      });
    },
    print(id: number): Promise<PrintTicket> {
      return request(`/passes/${id}/print`, { method: 'POST' });
    },
    printDirect(id: number, printer_id?: number | null): Promise<DirectPrintResponse> {
      return request(`/passes/${id}/print-direct`, {
        method: 'POST',
        body: JSON.stringify({ printer_id: printer_id ?? null }),
      });
    },
  },

  catalogs: {
    get(): Promise<CatalogBundle> {
      return request('/catalogs');
    },
    createService(payload: ServicePayload): Promise<ServiceType> {
      return request('/catalogs/services', {
        method: 'POST',
        body: JSON.stringify(payload),
      });
    },
    updateService(id: number, payload: ServicePayload): Promise<ServiceType> {
      return request(`/catalogs/services/${id}`, {
        method: 'PUT',
        body: JSON.stringify(payload),
      });
    },
    deleteService(id: number): Promise<unknown> {
      return request(`/catalogs/services/${id}`, { method: 'DELETE' });
    },
    createArea(payload: AreaPayload): Promise<Area> {
      return request('/catalogs/areas', {
        method: 'POST',
        body: JSON.stringify(payload),
      });
    },
    updateArea(id: number, payload: AreaPayload): Promise<Area> {
      return request(`/catalogs/areas/${id}`, {
        method: 'PUT',
        body: JSON.stringify(payload),
      });
    },
    deleteArea(id: number): Promise<unknown> {
      return request(`/catalogs/areas/${id}`, { method: 'DELETE' });
    },
    createPayment(payload: PaymentPayload): Promise<PaymentMethod> {
      return request('/catalogs/payment-methods', {
        method: 'POST',
        body: JSON.stringify(payload),
      });
    },
    updatePayment(id: number, payload: PaymentPayload): Promise<PaymentMethod> {
      return request(`/catalogs/payment-methods/${id}`, {
        method: 'PUT',
        body: JSON.stringify(payload),
      });
    },
    deletePayment(id: number): Promise<unknown> {
      return request(`/catalogs/payment-methods/${id}`, { method: 'DELETE' });
    },
  },

  reports: {
    query(filters?: PassFilters): Promise<PassListResponse> {
      return request(`/reports${buildQuery(filters as Record<string, unknown>)}`);
    },
    sellers(): Promise<SellerOption[]> {
      return request('/reports/sellers');
    },
  },

  settings: {
    get(): Promise<Settings> {
      return request('/settings');
    },
    update(payload: {
      printer_name: string;
      open_browser: boolean;
      business_day_start_hour: number;
      hotel_name: string;
      hotel_subtitle: string;
      copies_per_print: number;
      ticket_font_scale: number;
      deployment_mode?: DeploymentMode;
      auto_print_on_create?: boolean;
    }): Promise<Settings> {
      return request('/settings', { method: 'PATCH', body: JSON.stringify(payload) });
    },
    uploadLogo(content_type: string, data_base64: string): Promise<Settings> {
      return request('/settings/logo', {
        method: 'POST',
        body: JSON.stringify({ content_type, data_base64 }),
      });
    },
    deleteLogo(): Promise<Settings> {
      return request('/settings/logo', { method: 'DELETE' });
    },
    checkDatabase(path: string): Promise<DatabaseCheck> {
      return request('/settings/database/check', {
        method: 'POST',
        body: JSON.stringify({ path }),
      });
    },
    switchDatabase(path: string): Promise<DatabaseSwitchResponse> {
      return request('/settings/database', {
        method: 'POST',
        body: JSON.stringify({ path }),
      });
    },
    setFolio(next_folio: number): Promise<{ message: string; next_folio: number }> {
      return request('/settings/folio', {
        method: 'PUT',
        body: JSON.stringify({ next_folio }),
      });
    },
  },

  printers: {
    list(): Promise<Printer[]> {
      return request('/printers');
    },
    create(payload: PrinterPayload): Promise<Printer> {
      return request('/printers', { method: 'POST', body: JSON.stringify(payload) });
    },
    update(id: number, payload: PrinterPayload): Promise<Printer> {
      return request(`/printers/${id}`, { method: 'PUT', body: JSON.stringify(payload) });
    },
    delete(id: number): Promise<{ message: string }> {
      return request(`/printers/${id}`, { method: 'DELETE' });
    },
    test(id: number): Promise<{ message: string }> {
      return request(`/printers/${id}/test`, { method: 'POST' });
    },
    localDevices(): Promise<LocalDevicesResponse> {
      return request('/printers/local-devices');
    },
  },

  printAgents: {
    list(): Promise<PrintAgent[]> {
      return request('/print-agents');
    },
    create(name: string): Promise<PrintAgent> {
      return request('/print-agents', { method: 'POST', body: JSON.stringify({ name }) });
    },
    rotateToken(id: number): Promise<PrintAgent> {
      return request(`/print-agents/${id}/rotate-token`, { method: 'POST' });
    },
    delete(id: number): Promise<{ message: string }> {
      return request(`/print-agents/${id}`, { method: 'DELETE' });
    },
  },

  users: {
    list(): Promise<User[]> {
      return request('/users');
    },
    create(payload: CreateUserPayload): Promise<User> {
      return request('/users', { method: 'POST', body: JSON.stringify(payload) });
    },
    update(id: number, payload: UpdateUserPayload): Promise<User> {
      return request(`/users/${id}`, { method: 'PUT', body: JSON.stringify(payload) });
    },
    delete(id: number): Promise<User> {
      return request(`/users/${id}`, { method: 'DELETE' });
    },
    resetPassword(id: number, new_password: string): Promise<unknown> {
      return request(`/users/${id}/password`, {
        method: 'PUT',
        body: JSON.stringify({ new_password }),
      });
    },
  },

  terminals: {
    register(payload: RegisterTerminalPayload): Promise<Terminal> {
      return request('/terminals/register', {
        method: 'POST',
        body: JSON.stringify(payload),
      });
    },
    list(): Promise<Terminal[]> {
      return request('/terminals');
    },
    update(id: number, payload: UpdateTerminalPayload): Promise<Terminal> {
      return request(`/terminals/${id}`, {
        method: 'PUT',
        body: JSON.stringify(payload),
      });
    },
    approve(id: number): Promise<Terminal> {
      return request(`/terminals/${id}/approve`, { method: 'POST' });
    },
    block(id: number): Promise<Terminal> {
      return request(`/terminals/${id}/block`, { method: 'POST' });
    },
  },

  permissions: {
    get(): Promise<PermissionMatrix> {
      return request('/permissions');
    },
    update(
      updates: { role: Role; permission: string; allowed: boolean }[],
    ): Promise<PermissionMatrix> {
      return request('/permissions', {
        method: 'PUT',
        body: JSON.stringify({ updates }),
      });
    },
  },
};

export function openPrintWindow(pass: Pass | number): void {
  const id = typeof pass === 'number' ? pass : pass.id;
  window.open(`/imprimir/${id}?auto=1`, '_blank');
}
