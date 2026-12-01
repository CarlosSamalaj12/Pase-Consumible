# Pase Consumible · Jardines del Lago

Sistema web local y en red para gestionar **Pase Consumible** (tickets de ingreso consumibles/reembolsables), liquidación en caja, dashboard de ventas en vivo, reportería con exportación a Excel e impresión térmica de **80 mm**, reemplazando la operación anterior en Excel VBA.

- **Backend:** Rust (`Axum` + `SQLite` en modo `WAL` + `Socket.IO` con `socketioxide`)
- **Frontend:** React + TypeScript + Vite (**100% Responsive Mobile-First & Desktop**, PWA instalable)
- **Tiempo real:** **Socket.IO** (`/socket.io`, con reconexión automática) y respaldo WebSocket (`/ws`)
- **Impresión térmica dual (Local y VPS):** motor nativo **ESC/POS 80 mm** (logo en mapa de bits, corte parcial/completo, apertura opcional de cajón en efectivo, 2 copias) con soporte de impresoras de **Red (IP:Puerto TCP)**, **Locales (USB / Windows)** y respaldo web; incluye el binario nativo **`pases-print-agent.exe`** para imprimir desde un VPS hacia impresoras privadas del hotel sin abrir puertos ni VPN.
- **Arranque silencioso en Windows:** scripts `.bat` + `.vbs` sin ventana de consola e inicio automático con Windows

---

## 1. Árbol de carpetas

```text
PASE CONSUMIBLE/
├─ backend/                          # Servicio Rust (API REST + SPA + Socket.IO + WebSocket)
│  ├─ Cargo.toml
│  ├─ src/
│  │  ├─ main.rs                     # Arranque, puerto, Socket.IO, SPA y apagado seguro
│  │  ├─ config.rs                   # data/config.json, logo, escala térmica y rutas
│  │  ├─ state.rs                    # Estado compartido, SocketIo, bus y permisos
│  │  ├─ error.rs                    # ApiError → respuestas HTTP en español
│  │  ├─ realtime.rs                 # Socket.IO (/socket.io) + respaldo WebSocket (/ws)
│  │  ├─ db/
│  │  │  ├─ mod.rs                   # Pool r2d2, WAL, busy_timeout, cambio en caliente
│  │  │  └─ migrations.rs            # Migraciones automáticas (v1 + v2 terminales) y semillas
│  │  ├─ printing/                   # Motor ESC/POS 80 mm, TCP/WinSpool y Hub de Agentes Puente
│  │  ├─ bin/pases_print_agent.rs    # Binario puente local (VPS → impresoras LAN/USB)
│  │  ├─ models/                     # auth, catalog, dashboard, pass, permission, printer, terminal, user
│  │  ├─ repositories/               # SQL: catalog, dashboard, pass, permission, printer, terminal, user
│  │  ├─ services/                   # Reglas de negocio: auth, catalog, dashboard, pass,
│  │  │                              # printer, report, settings, terminal, user
│  │  ├─ handlers/                   # Controladores HTTP por dominio + health
│  │  ├─ routes/mod.rs               # Router modular por recurso
│  │  ├─ middleware/
│  │  │  ├─ auth.rs                  # JWT y extractor AuthUser
│  │  │  └─ terminal.rs              # Guardia de terminales autorizadas
│  │  └─ utils/                      # Fechas/corte del día, Argon2, validaciones
│  └─ target/release/                # Ejecutable compilado + carpeta dist/ del frontend
├─ frontend/
│  ├─ package.json · vite.config.ts · tsconfig*.json · index.html
│  ├─ public/                        # manifest.webmanifest, sw.js, íconos PWA
│  └─ src/
│     ├─ main.tsx · App.tsx          # Rutas y providers (Branding, Auth, Terminal, Socket.IO)
│     ├─ terminal.ts · pwa.ts        # Identificación de terminal y soporte PWA
│     ├─ components/                 # AppLayout (Sidebar + Bottom Nav), BrandMark, Ticket,
│     │                              # Modal (Bottom Sheet móvil), TerminalGate, badges…
│     ├─ pages/
│     │  ├─ LoginPage.tsx
│     │  ├─ DashboardPage.tsx        # Dashboard de ventas del día en vivo
│     │  ├─ RecepcionPage.tsx        # Emisión rápida con selectores táctiles
│     │  ├─ CajaPage.tsx             # Liquidación (tabla desktop / tarjetas móvil)
│     │  ├─ ReportesPage.tsx         # Filtros avanzados y exportación ExcelJS
│     │  ├─ ConfiguracionPage.tsx
│     │  ├─ ImprimirPage.tsx         # Vista de impresión térmica 80 mm
│     │  └─ config/                  # General (Logo/DB/Folio), Terminales, Catálogos,
│     │                              # Usuarios, Permisos, Impresión
│     ├─ services/
│     │  ├─ api.ts                   # Cliente tipado, JWT, X-Terminal-Key y errores
│     │  └─ exportExcel.ts           # Exportación .xlsx con ExcelJS bajo demanda
│     ├─ hooks/                      # useAuth, useBranding, useRealtime (Socket.IO),
│     │                              # useTerminal, useToast
│     ├─ types/index.ts
│     ├─ utils/                      # Formato de fechas/moneda y permisos
│     └─ styles/                     # global.css (vintage responsive) + print.css (80 mm)
├─ scripts/
│  ├─ build.bat                      # npm install/build + cargo release + copia dist
│  ├─ run-server.bat                 # Ejecuta el exe con log (invocado oculto por VBS)
│  ├─ start-service.bat / .vbs       # Arranque silencioso sin consola + verificación health
│  ├─ start-console.bat              # Arranque con consola visible para diagnóstico
│  ├─ stop-service.bat
│  ├─ restart-service.bat
│  ├─ status.bat                     # Comprueba si el servicio responde en el puerto 8090
│  ├─ install-autostart.bat / .vbs   # Acceso directo en la carpeta Inicio de Windows
│  └─ uninstall-autostart.bat / .vbs
├─ docs/schema.sql                   # Esquema SQLite de referencia (v1 + v2) y semillas
├─ data/                             # Generado en ejecución: config.json, *.sqlite, hotel-logo.*
├─ logs/                             # service.log
└─ README.md
```

---

## 2. Esquema SQLite

El DDL completo y las semillas iniciales están en [`docs/schema.sql`](docs/schema.sql). El backend ejecuta las migraciones automáticamente al arrancar o al cambiar la ruta del archivo `.sqlite`/`.db`.

| Tabla | Propósito |
|---|---|
| `users` | Usuarios con rol, hash Argon2 y estado activo. |
| `service_types` | Servicios y tarifas adulto/niño editables (`PASE CONSUMIBLE`, `DESAYUNO`, etc.). |
| `areas` | Áreas/ubicaciones del hotel (`FLOR DE CAFÉ`, `RESTAURANTE`, `ELDECK`). |
| `payment_methods` | Formas de pago (`EFECTIVO`, `TARJETA`). |
| `role_permissions` | Matriz editable rol × permiso. |
| `folio_counters` | Correlativo atómico único (fila única `id = 1`). |
| `passes` | Pases con **snapshots** históricos de tarifas/catálogos, total, factura, estado, liquidación de caja (`area_consumo`, `monto_cuenta`, `no_chk`), anulación y conteo de impresiones. |
| `pass_reprints` | Bitácora auditable de reimpresiones (número, usuario, fecha). |
| `terminals` | Equipos/dispositivos registrados (identificador, nombre editable, plataforma, navegador, IP, pantalla, impresora asignada `printer_id`, estado `PENDING` / `ACTIVE` / `BLOCKED` y última actividad). |
| `printers` | Catálogo de impresoras térmicas 80 mm (`LOCAL` USB/Windows, `NETWORK` IP:Puerto TCP o `BROWSER`), modo de envío (`DIRECT` / `BRIDGE`), logo, corte y cajón de dinero. |
| `print_agents` | Agentes Puente locales nombrados (token, estado en línea e impresoras de Windows reportadas) para conectar servidores en VPS con la red del hotel. |
| `schema_migrations` | Control de versión del esquema aplicado (actualmente `v3`). |

Decisiones clave:

- **Correlativo atómico:** `UPDATE folio_counters … RETURNING` dentro de una transacción `BEGIN IMMEDIATE` junto al `INSERT` del pase. Evita duplicados incluso con múltiples recepciones emitiendo al mismo tiempo.
- **Integridad histórica:** cada pase guarda nombre y tarifa vigentes al momento de emitirse; editar precios en catálogos nunca altera el historial.
- **Estados:** `EMITIDO → LIQUIDADO` o `ANULADO`, todos con trazabilidad de usuario y fecha/hora.
- **Acumulados diarios (`A# N#`):** suman adultos y niños de la fecha operativa (`business_date`) excluyendo pases anulados.
- **Impresión y reimpresión:** la primera impresión cuenta como original; a partir de la segunda se imprime `** REIMPRESIÓN **` con número y fecha/hora y se audita en `pass_reprints`.

---

## 3. Diseño Responsive y Experiencia Mobile-First

Sistema visual **minimalista, sobrio y vintage profesional** diseñado con **StitchMCP** (paleta crema cálido `#F7F4EE`, hueso `#EFECE4`, marfil `#FCFBF8`, bordes `#DDD6C7`, tinta carbón `#1F2421`, verde bosque `#2F4F3E`, terracota `#8C4A32` y latón `#9A7B3E`; tipografías **Playfair Display**, **Plus Jakarta Sans** y **JetBrains Mono** con respaldo local sin internet):

- **Escritorio (`>= 1024px`):** barra lateral con logo del hotel e indicador **En vivo**, tarjetas KPI con íconos, tablas limpias de datos, modales centrados y resumen estilo recibo fijo en Recepción.
- **Móvil (`< 768px`):**
  - **Barra inferior fija traslúcida (*frosted Bottom Navigation Bar*)** con píldora activa alrededor del ícono seleccionado para Inicio (Dashboard), Emitir (Recepción), Caja, Reportes y Ajustes.
  - **Tarjetas compactas (Cards)** en lugar de tablas horizontales para Dashboard, Recepción, Caja (con etiquetas de Excedente/Reembolso y botonera táctil `Liquidar consumo` + `Ticket`), Reportes y Terminales.
  - **Filtros rápidos en 1 toque y filtros avanzados plegables** en Caja y Reportes para ver los pases de inmediato sin scroll excesivo.
  - **Bottom Sheets / Drawers** cómodos con una mano para liquidar consumos, ver detalles, editar o anular pases.
  - **Controles táctiles (`min-height: 44px`)**, selectores rápidos tipo chip y teclados numéricos/decimales (`inputMode="numeric"` / `"decimal"`).
- **PWA instalable (`Pase Consumible`):** incluye `manifest.webmanifest` y service worker (`sw.js`, caché `pases-jardines-v2` con estrategia **network-first** para reflejar actualizaciones al instante sin atrapar versiones viejas).

---

## 4. Compilación y primer arranque

Requisitos: **Windows 10/11**, **Node.js 18+** y **Rust estable** (MSVC). Si existe una instalación portátil en `.toolchain/`, los scripts la detectan automáticamente.

```bat
scripts\build.bat
scripts\start-service.bat
```

Abra `http://localhost:8090` (o `http://IP-DEL-SERVIDOR:8090` desde tablets, celulares o PCs en la red local).

Acceso inicial:

```text
Usuario:    admin
Contraseña: admin123
```

> Cambie la contraseña desde el botón **Contraseña** en la barra superior antes de operar en producción.

### Desarrollo local

```bat
:: Terminal 1 (Backend Rust)
cd backend
cargo run

:: Terminal 2 (Frontend Vite con proxy a /api, /socket.io y /ws)
cd frontend
npm run dev
```

Variables de entorno opcionales para pruebas (no se persisten en `config.json`): `PASES_PORT`, `PASES_BIND`, `PASES_DB`, `PASES_NO_BROWSER=1`.

---

## 5. Arranque automático y silencioso en Windows (sin consola visible)

1. Compile el proyecto con `scripts\build.bat`.
2. Inicie el servicio en segundo plano con `scripts\start-service.bat` (lanza `scripts\start-service.vbs` usando `WScript.Shell.Run ..., 0, False`, sin ventana de terminal visible) y espera hasta 45 segundos a que `/api/health` responda.
3. Active el arranque automático al iniciar Windows con `scripts\install-autostart.bat`, que crea un acceso directo en la carpeta **Inicio** apuntando a `wscript.exe` con `start-service.vbs`.

Scripts de operación:

| Acción | Comando |
|---|---|
| Compilar todo (frontend + release Rust) | `scripts\build.bat` |
| Iniciar oculto (sin consola) | `scripts\start-service.bat` |
| Diagnóstico con consola visible | `scripts\start-console.bat` |
| Consultar estado (puerto 8090) | `scripts\status.bat` |
| Detener servicio | `scripts\stop-service.bat` |
| Reiniciar servicio | `scripts\restart-service.bat` |
| Instalar inicio automático con Windows | `scripts\install-autostart.bat` |
| Quitar inicio automático | `scripts\uninstall-autostart.bat` |
| Revisar registro de eventos/errores | `logs\service.log` |

---

## 6. Módulos implementados

### A. Dashboard de Ventas del Día (Tiempo Real)
- Actualización instantánea vía **Socket.IO** sin recargar la página.
- KPIs del día: total cobrado, pases emitidos, acumulados `A# N#`, consumo registrado en caja, liquidados/pendientes, reembolsos a favor, excedentes, diferencia neta y pases con factura.
- **Desglose por Área:** pases, adultos, niños, monto cobrado y consumo liquidado por cada área (`RESTAURANTE`, `FLOR DE CAFÉ`, `ELDECK`, etc.).
- **Desglose por Forma de Pago y Tipo de Servicio** con barras proporcionales y actividad reciente.

### B. Recepción (Emisión Rápida en 3 Pasos)
- **Paso 1 — Tipo de servicio:** tarjetas grandes con tarifa Adulto/Niño e insignia verde (`✓`) en la selección activa.
- **Paso 2 — Área y forma de pago:** selectores rápidos tipo chip en 1 toque con íconos de efectivo/tarjeta.
- **Paso 3 — Huéspedes y cliente:** tarjetas stepper (`−` / `+`) con precio unitario visible, nombre normalizado automáticamente a `MAYÚSCULAS` e interruptor `SÍ / NO` de factura.
- Panel lateral de **resumen estilo recibo en vivo**, folio correlativo atómico, lista rápida de últimos pases emitidos con botón de impresión e impresión inmediata de 2 copias.

### C. Caja (Liquidación / Consumo)
- Píldoras de filtro rápido con conteo en vivo (`Todos`, `Pendientes`, `Liquidados`, `Anulados`), buscador táctil con botón de limpieza (`×`), filtros avanzados plegables en móvil y actualización en vivo por Socket.IO.
- Tabla en escritorio y tarjetas táctiles en móvil con cálculo automático de excedente/reembolso y acciones directas (`Liquidar consumo`, `Ticket`).
- El cajero captura únicamente **Área donde consumió** (`area_consumo`), **Monto total de la cuenta** (`monto_cuenta`) y **No. CHK / Comanda** (`no_chk`).
- **Restricción estricta:** los datos originales del pase permanecen en solo lectura salvo que el administrador habilite explícitamente el permiso `passes.edit` para ese rol.

### D. Reportes y Exportación a Excel
- Filtros por rango de fechas, rango de horarios, servicio, área, forma de pago, estado, vendedor y búsqueda libre (plegables en móvil).
- Exportación a **Excel (`.xlsx`)** mediante **ExcelJS** con estilos, formato de moneda, autofiltro y fila de totales.

### E. Configuración
1. **Logo del hotel y del ticket:** subir o cambiar logo (`PNG`, `JPG`, `SVG` o `WebP`, máx. 2 MB) visible en Login, barra de navegación, pantalla de terminales y ticket térmico de 80 mm; opción para restaurar el monograma `JL`.
2. **Base de datos SQLite:** ver archivo activo y tamaño, probar nueva ruta y activar/crear/migrar otra base `.sqlite` / `.db` en caliente.
3. **Correlativo y parámetros generales:** nombre/subtítulo del hotel, copias por emisión, hora de corte operativa, apertura automática del navegador y **escala tipográfica del ticket (80% – 135%)**.
4. **Terminales autorizadas e impresoras por equipo:** detección automática de cada PC/dispositivo (IP, plataforma, navegador, pantalla, última actividad y estado en línea); el administrador autoriza, edita nombre, asigna la impresora térmica de 80 mm de cada terminal o bloquea equipos no autorizados.
5. **Catálogos editables:** administración de tipos de servicio y tarifas, áreas y formas de pago (con protección de historial).
6. **Usuarios y matriz de permisos:** CRUD de usuarios (`RECEPCION`, `CAJERO`, `REPORTES`, `ADMIN`) y matriz editable rol × permiso.

---

## 7. Impresión Térmica 80 mm (Local y VPS · IP:Puerto y USB)

El sistema ofrece **impresión directa ESC/POS 80 mm** (sin diálogo del navegador) y vista web de respaldo `/imprimir/:id`:

- **Modo de despliegue (`LOCAL` o `VPS`):** configurable en **Configuración → Impresión** junto con la opción **Auto-imprimir al emitir**.
- **Catálogo de impresoras (`printers`):** agregue tantas impresoras como necesite y asígnelas por terminal o elíjalas en el modal al emitir/reimprimir:
  - **Red (IP + Puerto TCP):** ej. `192.168.1.50:9100` (envío directo desde el servidor local/VPN o vía Agente Puente desde VPS).
  - **Local (USB / Windows):** nombre exacto en Windows (con botón **Detectar impresoras** automático, usando `winspool.drv` RAW).
  - **Navegador Web (80 mm):** respaldo en `/imprimir/:id` con tipografía gruesa de alto contraste `#000000`, escala ajustable (`80%–135%`) y botón **Cerrar** funcional.
- **Opciones por impresora:** logo del hotel en mapa de bits térmico, corte automático (`PARTIAL` / `FULL` / `NONE`), apertura de cajón de dinero en pagos `EFECTIVO`, botón **Probar impresión** y 2 copias (**COPIA HOTEL** y **COPIA CLIENTE**).
- **Agente Puente Local para VPS (`pases-print-agent.exe`):**
  1. En **Configuración → Impresión → Agentes Puente**, cree un agente (ej. `PUENTE RECEPCIÓN`) y pulse **Copiar `print-agent.json`**.
  2. Guarde ese JSON en `data\print-agent.json` en una PC dentro de la red del hotel.
  3. Ejecute `scripts\start-print-agent.bat` (o instale su arranque automático oculto con `scripts\install-print-agent-autostart.bat`). El agente aparecerá **En línea** y ejecutará impresiones TCP `IP:Puerto` y USB locales enviadas desde el VPS.

---

## 8. API y Tiempo Real (Socket.IO)

Prefijo `/api`, autenticación `Authorization: Bearer <JWT>` y cabecera `X-Terminal-Key` (excepto `/health`, `/public/*`, `/auth/*` y `/terminals/register`).

| Método y ruta | Descripción | Permiso |
|---|---|---|
| `GET /health` | Estado del servicio | público |
| `GET /public/branding` · `GET /public/logo` | Nombre, logo y escala térmica | público |
| `POST /auth/login` · `GET /auth/me` · `PUT /auth/password` | Sesión y cambio de contraseña | público / autenticado |
| `GET /dashboard/today` | Ventas del día por área, servicio y pago | `dashboard.view` |
| `GET/POST /passes` · `GET/PATCH /passes/:id` | Listado, emisión, detalle y edición | `passes.*` |
| `PATCH /passes/:id/cashier` | Liquidación (área, monto cuenta, No. CHK) | `cashier.liquidate` |
| `POST /passes/:id/cancel` · `POST /passes/:id/print` · `POST /passes/:id/print-direct` | Anulación, datos web e impresión directa ESC/POS | `passes.cancel` / `passes.reprint` |
| `GET/POST/PUT/DELETE /printers` · `POST /printers/:id/test` · `GET /printers/local-devices` | Catálogo de impresoras, prueba y detección Windows | `settings.*` |
| `GET/POST/DELETE /print-agents` · `POST /print-agents/:id/rotate-token` | Agentes Puente para impresión desde VPS | `settings.*` |
| `WS /ws/print-agent?token=…` | Canal WebSocket de `pases-print-agent.exe` | Token de agente |
| `GET /catalogs` · `POST/PUT/DELETE /catalogs/...` | Servicios, áreas y formas de pago | `catalogs.*` |
| `GET /reports` · `GET /reports/sellers` | Consultas de corte y vendedores | `reports.view` |
| `GET/PATCH /settings` · `POST/DELETE /settings/logo` | Configuración general y logo del hotel | `settings.*` |
| `POST /settings/database/check` · `POST /settings/database` | Validar y cambiar archivo SQLite | `database.manage` |
| `PUT /settings/folio` | Ajustar siguiente correlativo | `settings.manage` |
| `GET/POST/PUT/DELETE /users` · `PUT /users/:id/password` | Gestión de usuarios | `users.*` |
| `GET/PUT /permissions` | Matriz editable de permisos | `permissions.manage` |
| `GET /terminals` · `POST /terminals/register` · `PUT /terminals/:id` · `POST /terminals/:id/approve` · `POST /terminals/:id/block` | Control de terminales e impresoras por PC | autenticado / `terminals.*` |
| `Socket.IO /socket.io` (y respaldo `WS /ws?token=…`) | Eventos en tiempo real | JWT válido |

Eventos emitidos en vivo por Socket.IO (`realtime` y nombre específico): `pass.created`, `pass.updated`, `pass.liquidated`, `pass.cancelled`, `pass.printed`, `catalog.changed`, `settings.changed`, `settings.folio`, `permissions.changed`, `terminals.changed`, `database.changed`.

---

## 9. Configuración persistente (`data/config.json`)

```json
{
  "bind_address": "0.0.0.0",
  "port": 8090,
  "database_path": "data/pases.sqlite",
  "printer_name": "EPSON TM-T20III",
  "open_browser": true,
  "business_day_start_hour": 0,
  "hotel_name": "JARDINES DEL LAGO",
  "hotel_subtitle": "Pase Consumible",
  "copies_per_print": 2,
  "ticket_font_scale": 100,
  "logo_filename": null,
  "jwt_secret": "..."
}
```

- **Respaldo de base de datos:** detenga el servicio y copie el `.sqlite` junto con `-wal` y `-shm`, o ejecute en caliente `sqlite3 data/pases.sqlite ".backup respaldo.sqlite"`.
- **Acceso en red local:** permita el puerto `8090` TCP en el Firewall de Windows para que cajas, tablets y celulares entren por `http://IP-DEL-SERVIDOR:8090`.

---

## 10. Verificación ejecutada

- **Frontend:** `npm run build` (`tsc --noEmit && vite build`) sin errores.
- **Backend:** `cargo check` y `cargo build --release` sin advertencias ni errores.
- **Pruebas end-to-end contra binario release:**
  - `GET /api/health` y `GET /api/public/branding` (`JARDINES DEL LAGO | Pase Consumible`).
  - Inicio de sesión (`admin`), registro y autorización de terminal.
  - Emisión de pase con normalización a mayúsculas y folio correlativo, liquidación en caja (`area_consumo`, `monto_cuenta`, `no_chk`) y consulta en `GET /api/dashboard/today` (desglose por área, servicio y pago).
  - Subida, servicio público y eliminación de logo personalizado (`/api/settings/logo` y `/api/public/logo`).
  - Ajuste de `ticket_font_scale` y verificación en `POST /api/passes/:id/print`.
  - Handshake real de **Socket.IO** (`/socket.io/?EIO=4`) y recepción en vivo del evento `pass.created` mediante `socket.io-client`.
  - Validación de Service Worker PWA (`pases-jardines-v2`, *network-first*) y diseño móvil a ancho completo (`100%`).
#   P a s e - C o n s u m i b l e  
 