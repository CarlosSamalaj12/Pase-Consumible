export type Role = 'RECEPCION' | 'CAJERO' | 'REPORTES' | 'ADMIN';
export type PassStatus = 'EMITIDO' | 'LIQUIDADO' | 'ANULADO';

export interface User {
  id: number;
  username: string;
  full_name: string;
  role: Role;
  active: boolean;
  created_at: string;
}

export interface ServiceType {
  id: number;
  name: string;
  price_adult: number;
  price_child: number;
  active: boolean;
  sort_order: number;
  created_at: string;
}

export interface Area {
  id: number;
  name: string;
  active: boolean;
  sort_order: number;
  created_at: string;
}

export interface PaymentMethod {
  id: number;
  name: string;
  active: boolean;
  sort_order: number;
  created_at: string;
}

export interface CatalogBundle {
  services: ServiceType[];
  areas: Area[];
  payment_methods: PaymentMethod[];
}

export interface Pass {
  id: number;
  folio: number;
  service_type_id: number;
  service_name: string;
  area_id: number;
  area_name: string;
  payment_method_id: number;
  payment_name: string;
  adults: number;
  children: number;
  price_adult: number;
  price_child: number;
  total: number;
  customer_name: string;
  requires_invoice: boolean;
  status: PassStatus;
  seller_id: number | null;
  seller_name: string;
  area_consumo: string | null;
  monto_cuenta: number | null;
  no_chk: string | null;
  liquidated_at: string | null;
  liquidated_by: string | null;
  cancelled_at: string | null;
  cancelled_by: string | null;
  cancel_reason: string | null;
  verified: boolean;
  verified_at: string | null;
  verified_by: string | null;
  print_count: number;
  reprint_count: number;
  created_at: string;
  business_date: string;
}

export interface PassTotals {
  passes: number;
  adults: number;
  children: number;
  charged_total: number;
  consumption_total: number;
}

export interface Reprint {
  id: number;
  pass_id: number;
  reprint_no: number;
  printed_by: string;
  created_at: string;
}

export interface PassListResponse {
  rows: Pass[];
  totals: PassTotals;
  daily: PassTotals;
}

export interface PassWithDaily {
  pass: Pass;
  daily: PassTotals;
}

export interface PassDetail {
  pass: Pass;
  daily: PassTotals;
  reprints: Reprint[];
}

export interface PrintTicket {
  pass: Pass;
  daily: PassTotals;
  is_reprint: boolean;
  reprint_no: number | null;
  copies: number;
  printed_at: string;
  printed_by: string;
  hotel: {
    name: string;
    subtitle: string;
    has_logo: boolean;
    logo_url: string | null;
    ticket_font_scale: number;
  };
}

export interface DashboardSummary {
  passes: number;
  emitted: number;
  liquidated: number;
  cancelled: number;
  adults: number;
  children: number;
  charged_total: number;
  consumption_total: number;
  difference: number;
  refunds_due: number;
  extra_paid: number;
  invoice_count: number;
}

export interface AreaBreakdown {
  area_name: string;
  passes: number;
  adults: number;
  children: number;
  charged_total: number;
  liquidated_passes: number;
  consumption_total: number;
}

export interface ServiceBreakdown {
  service_name: string;
  passes: number;
  adults: number;
  children: number;
  charged_total: number;
}

export interface PaymentBreakdown {
  payment_name: string;
  passes: number;
  charged_total: number;
}

export interface DashboardResponse {
  business_date: string;
  summary: DashboardSummary;
  by_area: AreaBreakdown[];
  by_service: ServiceBreakdown[];
  by_payment: PaymentBreakdown[];
  recent: Pass[];
}

export type DeploymentMode = 'LOCAL' | 'VPS';
export type PrinterConnectionType = 'LOCAL' | 'NETWORK' | 'BROWSER';
export type PrinterDeliveryMode = 'DIRECT' | 'BRIDGE';
export type CutMode = 'PARTIAL' | 'FULL' | 'NONE';

export interface Printer {
  id: number;
  name: string;
  connection_type: PrinterConnectionType;
  delivery_mode: PrinterDeliveryMode;
  host: string;
  port: number;
  local_printer_name: string;
  bridge_agent_id: number | null;
  print_logo: boolean;
  cut_mode: CutMode;
  open_cash_drawer: boolean;
  active: boolean;
  is_default: boolean;
  created_at: string;
}

export interface PrinterPayload {
  name: string;
  connection_type: PrinterConnectionType;
  delivery_mode: PrinterDeliveryMode;
  host: string;
  port: number;
  local_printer_name: string;
  bridge_agent_id: number | null;
  print_logo: boolean;
  cut_mode: CutMode;
  open_cash_drawer: boolean;
  active: boolean;
  is_default: boolean;
}

export interface PrintAgent {
  id: number;
  name: string;
  token: string;
  active: boolean;
  last_seen_at: string | null;
  reported_printers: string[];
  created_at: string;
  online: boolean;
}

export interface LocalDevicesResponse {
  server_printers: string[];
  agent_printers: {
    agent_id: number;
    agent_name: string;
    online: boolean;
    printers: string[];
  }[];
}

export interface DirectPrintResponse {
  mode: 'DIRECT' | 'BRIDGE' | 'BROWSER';
  printer_id: number | null;
  printer_name: string;
  message: string;
  ticket: PrintTicket;
}

export interface PublicBranding {
  hotel_name: string;
  hotel_subtitle: string;
  has_logo: boolean;
  logo_url: string | null;
  ticket_font_scale: number;
  copies_per_print: number;
  deployment_mode: DeploymentMode;
  auto_print_on_create: boolean;
}

export interface PassFilters {
  date_from?: string;
  date_to?: string;
  time_from?: string;
  time_to?: string;
  status?: string;
  verified?: string;
  service_type_id?: number | '';
  area_id?: number | '';
  payment_method_id?: number | '';
  seller_id?: number | '';
  q?: string;
  limit?: number;
  offset?: number;
}

export interface LoginResponse {
  token: string;
  user: User;
  permissions: string[];
}

export interface MeResponse {
  user: User;
  permissions: string[];
}

export interface PermissionDef {
  key: string;
  label: string;
  group: string;
}

export interface RolePermission {
  role: Role;
  permission: string;
  allowed: boolean;
}

export interface PermissionMatrix {
  roles: Role[];
  permissions: PermissionDef[];
  matrix: RolePermission[];
}

export interface SellerOption {
  id: number;
  name: string;
}

export interface Settings {
  database_path: string;
  database_size_bytes: number;
  port: number;
  bind_address: string;
  printer_name: string;
  open_browser: boolean;
  business_day_start_hour: number;
  hotel_name: string;
  hotel_subtitle: string;
  copies_per_print: number;
  ticket_font_scale: number;
  has_logo: boolean;
  logo_url: string | null;
  deployment_mode: DeploymentMode;
  auto_print_on_create: boolean;
  next_folio: number;
  config_path: string;
}

export interface DatabaseCheck {
  absolute_path: string;
  exists: boolean;
  is_file: boolean;
  size_bytes: number;
  users: number;
  passes: number;
  message: string;
}

export interface DatabaseSwitchResponse {
  message: string;
  settings: Settings;
}

export interface RealtimeEvent {
  event: string;
  data: unknown;
  at: string;
}

export type TerminalStatus = 'PENDING' | 'ACTIVE' | 'BLOCKED';

export interface Terminal {
  id: number;
  terminal_key: string;
  name: string;
  platform: string;
  browser: string;
  user_agent: string;
  ip_address: string;
  screen: string;
  language: string;
  timezone: string;
  cpu_cores: number | null;
  memory_gb: number | null;
  status: TerminalStatus;
  printer_name: string;
  printer_id: number | null;
  last_seen_at: string;
  approved_at: string | null;
  approved_by: string | null;
  created_at: string;
  online: boolean;
}

export interface RegisterTerminalPayload {
  key: string;
  name: string;
  platform: string;
  browser: string;
  user_agent: string;
  screen: string;
  language: string;
  timezone: string;
  cpu_cores: number | null;
  memory_gb: number | null;
}

export interface UpdateTerminalPayload {
  name: string;
  printer_name: string;
  printer_id: number | null;
}

export interface CreatePassPayload {
  service_type_id: number;
  area_id: number;
  payment_method_id: number;
  adults: number;
  children: number;
  customer_name: string;
  requires_invoice: boolean;
}

export interface UpdatePassPayload {
  service_type_id?: number;
  area_id?: number;
  payment_method_id?: number;
  adults?: number;
  children?: number;
  customer_name?: string;
  requires_invoice?: boolean;
}

export interface LiquidatePayload {
  area_consumo: string;
  monto_cuenta: number;
  no_chk?: string;
}

export interface ServicePayload {
  name: string;
  price_adult: number;
  price_child: number;
  active: boolean;
  sort_order: number;
}

export interface AreaPayload {
  name: string;
  active: boolean;
  sort_order: number;
}

export interface PaymentPayload {
  name: string;
  active: boolean;
  sort_order: number;
}

export interface CreateUserPayload {
  username: string;
  full_name: string;
  role: Role;
  password: string;
}

export interface UpdateUserPayload {
  full_name: string;
  role: Role;
  active: boolean;
}
