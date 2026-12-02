import { useCallback, useEffect, useMemo, useState } from 'react';

import { Button } from '../../components/Button';
import { Field, Select, TextInput, Toggle } from '../../components/Field';
import { Modal } from '../../components/Modal';
import { useAuth } from '../../hooks/useAuth';
import { useBranding } from '../../hooks/useBranding';
import { useRealtime } from '../../hooks/useRealtime';
import { useToast } from '../../hooks/useToast';
import { api, ApiError } from '../../services/api';
import type {
  CutMode,
  DeploymentMode,
  LocalDevicesResponse,
  PrintAgent,
  Printer,
  PrinterConnectionType,
  PrinterDeliveryMode,
  PrinterPayload,
  Settings,
} from '../../types';
import { formatDateTime } from '../../utils/format';

function emptyPrinterForm(mode: DeploymentMode): PrinterPayload {
  return {
    name: '',
    connection_type: 'NETWORK',
    delivery_mode: mode === 'VPS' ? 'BRIDGE' : 'DIRECT',
    host: '',
    port: 9100,
    local_printer_name: '',
    bridge_agent_id: null,
    print_logo: true,
    cut_mode: 'PARTIAL',
    open_cash_drawer: false,
    active: true,
    is_default: false,
  };
}

function connectionLabel(type: PrinterConnectionType): string {
  if (type === 'NETWORK') return 'Red (IP : Puerto)';
  if (type === 'LOCAL') return 'Local (USB / Windows)';
  return 'Navegador Web';
}

function cutLabel(cut: CutMode): string {
  if (cut === 'FULL') return 'Corte completo';
  if (cut === 'NONE') return 'Sin corte';
  return 'Corte parcial';
}

export function PrintTab() {
  const { can } = useAuth();
  const { reload: reloadBranding } = useBranding();
  const { notify } = useToast();
  const canManage = can('settings.manage');

  const [settings, setSettings] = useState<Settings | null>(null);
  const [printers, setPrinters] = useState<Printer[]>([]);
  const [agents, setAgents] = useState<PrintAgent[]>([]);
  const [devices, setDevices] = useState<LocalDevicesResponse | null>(null);
  const [detecting, setDetecting] = useState(false);

  const [deploymentMode, setDeploymentMode] = useState<DeploymentMode>('LOCAL');
  const [autoPrint, setAutoPrint] = useState(false);
  const [scale, setScale] = useState(100);
  const [savingPrefs, setSavingPrefs] = useState(false);

  const [modalOpen, setModalOpen] = useState(false);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [form, setForm] = useState<PrinterPayload>(() => emptyPrinterForm('LOCAL'));
  const [savingPrinter, setSavingPrinter] = useState(false);
  const [testingId, setTestingId] = useState<number | null>(null);
  const [settingDefaultId, setSettingDefaultId] = useState<number | null>(null);

  const [quickName, setQuickName] = useState('');
  const [quickHost, setQuickHost] = useState('');
  const [quickPort, setQuickPort] = useState(9100);
  const [quickAsDefault, setQuickAsDefault] = useState(true);
  const [savingQuick, setSavingQuick] = useState(false);

  const [newAgentName, setNewAgentName] = useState('');
  const [creatingAgent, setCreatingAgent] = useState(false);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const [cfg, printerList, agentList] = await Promise.all([
        api.settings.get(),
        api.printers.list(),
        api.printAgents.list(),
      ]);
      setSettings(cfg);
      setDeploymentMode(cfg.deployment_mode ?? 'LOCAL');
      setAutoPrint(Boolean(cfg.auto_print_on_create));
      setScale(cfg.ticket_font_scale || 100);
      setPrinters(printerList);
      setAgents(agentList);
      setError('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo cargar la configuración.');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  useRealtime(['printers.changed', 'settings.changed', 'database.changed'], () => {
    void load();
  });

  const agentMap = useMemo(() => {
    const map = new Map<number, PrintAgent>();
    agents.forEach((a) => map.set(a.id, a));
    return map;
  }, [agents]);

  const savePreferences = async (
    nextMode: DeploymentMode = deploymentMode,
    nextAuto: boolean = autoPrint,
    nextScale: number = scale,
  ) => {
    if (!settings) return;
    setSavingPrefs(true);
    setError('');
    try {
      const updated = await api.settings.update({
        printer_name: settings.printer_name,
        open_browser: settings.open_browser,
        business_day_start_hour: settings.business_day_start_hour,
        hotel_name: settings.hotel_name,
        hotel_subtitle: settings.hotel_subtitle,
        copies_per_print: settings.copies_per_print,
        ticket_font_scale: nextScale,
        deployment_mode: nextMode,
        auto_print_on_create: nextAuto,
      });
      setSettings(updated);
      setDeploymentMode(updated.deployment_mode);
      setAutoPrint(updated.auto_print_on_create);
      setScale(updated.ticket_font_scale);
      await reloadBranding();
      notify('Preferencias de impresión guardadas.', 'success');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudieron guardar las preferencias.');
    } finally {
      setSavingPrefs(false);
    }
  };

  const detectDevices = async () => {
    setDetecting(true);
    try {
      const result = await api.printers.localDevices();
      setDevices(result);
      const totalDetected =
        result.server_printers.length +
        result.agent_printers.reduce((acc, g) => acc + g.printers.length, 0);
      notify(
        totalDetected > 0
          ? `${totalDetected} impresora(s) de Windows detectadas.`
          : 'No se detectaron impresoras locales de Windows.',
        'info',
      );
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudieron detectar impresoras.',
        'error',
      );
    } finally {
      setDetecting(false);
    }
  };

  const openCreateModal = () => {
    const hasDirectDefault = printers.some(
      (p) => p.active && p.is_default && p.connection_type !== 'BROWSER',
    );
    setEditingId(null);
    setForm({
      ...emptyPrinterForm(deploymentMode),
      is_default: !hasDirectDefault,
    });
    setModalOpen(true);
    setError('');
  };

  const addQuickIpPrinter = async () => {
    setError('');
    const host = quickHost.trim();
    if (!host) {
      setError('Indique la dirección IP de la impresora en la red (ej. 192.168.10.56).');
      return;
    }
    const name = quickName.trim() || `IMPRESORA ${host}`;
    setSavingQuick(true);
    try {
      await api.printers.create({
        name,
        connection_type: 'NETWORK',
        delivery_mode: deploymentMode === 'VPS' ? 'BRIDGE' : 'DIRECT',
        host,
        port: quickPort > 0 && quickPort <= 65535 ? quickPort : 9100,
        local_printer_name: '',
        bridge_agent_id: null,
        print_logo: true,
        cut_mode: 'PARTIAL',
        open_cash_drawer: false,
        active: true,
        is_default: quickAsDefault,
      });
      setQuickName('');
      setQuickHost('');
      setQuickPort(9100);
      notify(
        quickAsDefault
          ? 'Impresora de red agregada y establecida como predeterminada.'
          : 'Impresora de red agregada al catálogo.',
        'success',
      );
      await load();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo agregar la impresora por IP.');
    } finally {
      setSavingQuick(false);
    }
  };

  const makeDefaultPrinter = async (printer: Printer) => {
    setSettingDefaultId(printer.id);
    setError('');
    try {
      await api.printers.update(printer.id, {
        name: printer.name,
        connection_type: printer.connection_type,
        delivery_mode: printer.delivery_mode,
        host: printer.host,
        port: printer.port,
        local_printer_name: printer.local_printer_name,
        bridge_agent_id: printer.bridge_agent_id,
        print_logo: printer.print_logo,
        cut_mode: printer.cut_mode,
        open_cash_drawer: printer.open_cash_drawer,
        active: true,
        is_default: true,
      });
      notify(`"${printer.name}" es ahora la impresora predeterminada.`, 'success');
      await load();
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo cambiar la impresora predeterminada.',
        'error',
      );
    } finally {
      setSettingDefaultId(null);
    }
  };

  const openEditModal = (printer: Printer) => {
    setEditingId(printer.id);
    setForm({
      name: printer.name,
      connection_type: printer.connection_type,
      delivery_mode: printer.delivery_mode,
      host: printer.host,
      port: printer.port,
      local_printer_name: printer.local_printer_name,
      bridge_agent_id: printer.bridge_agent_id,
      print_logo: printer.print_logo,
      cut_mode: printer.cut_mode,
      open_cash_drawer: printer.open_cash_drawer,
      active: printer.active,
      is_default: printer.is_default,
    });
    setModalOpen(true);
    setError('');
  };

  const savePrinter = async () => {
    setError('');
    if (!form.name.trim()) {
      setError('Indique un nombre para la impresora.');
      return;
    }
    if (form.connection_type === 'NETWORK' && !form.host.trim()) {
      setError('Indique la IP o host de la impresora (ej. 192.168.1.50).');
      return;
    }
    if (form.connection_type === 'LOCAL' && !form.local_printer_name.trim()) {
      setError('Indique el nombre exacto de la impresora instalada en Windows.');
      return;
    }
    setSavingPrinter(true);
    try {
      if (editingId) {
        await api.printers.update(editingId, form);
        notify('Impresora actualizada.', 'success');
      } else {
        await api.printers.create(form);
        notify('Impresora agregada al catálogo.', 'success');
      }
      setModalOpen(false);
      await load();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo guardar la impresora.');
    } finally {
      setSavingPrinter(false);
    }
  };

  const removePrinter = async (printer: Printer) => {
    if (!window.confirm(`¿Eliminar la impresora "${printer.name}"?`)) return;
    try {
      await api.printers.delete(printer.id);
      notify('Impresora eliminada.', 'info');
      await load();
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo eliminar la impresora.',
        'error',
      );
    }
  };

  const testPrinter = async (printer: Printer) => {
    if (printer.connection_type === 'BROWSER') {
      window.open('/imprimir/prueba?auto=1', '_blank');
      return;
    }
    setTestingId(printer.id);
    try {
      const res = await api.printers.test(printer.id);
      notify(res.message, 'success');
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'Error al probar la impresora.',
        'error',
      );
    } finally {
      setTestingId(null);
    }
  };

  const createAgent = async () => {
    if (!newAgentName.trim()) {
      notify('Escriba un nombre para el Agente Puente (ej. Puente Recepción).', 'error');
      return;
    }
    setCreatingAgent(true);
    try {
      await api.printAgents.create(newAgentName);
      setNewAgentName('');
      notify('Agente Puente creado. Copie su archivo print-agent.json en la PC del hotel.', 'success');
      await load();
    } catch (err) {
      notify(
        err instanceof ApiError ? err.message : 'No se pudo crear el agente puente.',
        'error',
      );
    } finally {
      setCreatingAgent(false);
    }
  };

  const copyAgentConfig = async (agent: PrintAgent) => {
    const json = JSON.stringify(
      {
        server_url: window.location.origin,
        token: agent.token,
      },
      null,
      2,
    );
    try {
      await navigator.clipboard.writeText(json);
      notify('Configuración print-agent.json copiada al portapapeles.', 'success');
    } catch {
      window.prompt('Copie este JSON y guárdelo en data/print-agent.json:', json);
    }
  };

  const rotateToken = async (agent: PrintAgent) => {
    if (!window.confirm(`¿Regenerar el token de "${agent.name}"? Deberá actualizar su print-agent.json.`)) {
      return;
    }
    try {
      await api.printAgents.rotateToken(agent.id);
      notify('Token regenerado.', 'info');
      await load();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : 'No se pudo regenerar el token.', 'error');
    }
  };

  const removeAgent = async (agent: PrintAgent) => {
    if (!window.confirm(`¿Eliminar el Agente Puente "${agent.name}"?`)) return;
    try {
      await api.printAgents.delete(agent.id);
      notify('Agente Puente eliminado.', 'info');
      await load();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : 'No se pudo eliminar el agente.', 'error');
    }
  };

  const detectedPrinterNames = useMemo(() => {
    if (!devices) return [];
    const set = new Set<string>();
    if (form.delivery_mode === 'DIRECT') {
      devices.server_printers.forEach((n) => set.add(n));
    } else if (form.bridge_agent_id) {
      devices.agent_printers
        .filter((g) => g.agent_id === form.bridge_agent_id)
        .forEach((g) => g.printers.forEach((n) => set.add(n)));
    } else {
      devices.agent_printers.forEach((g) => g.printers.forEach((n) => set.add(n)));
      devices.server_printers.forEach((n) => set.add(n));
    }
    return Array.from(set);
  }, [devices, form.delivery_mode, form.bridge_agent_id]);

  return (
    <div className="config-stack">
      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Impresoras de red por IP (80 mm)</h2>
            <p className="section-description">
              Agregue sus impresoras térmicas por <strong>IP de red y puerto TCP</strong> (ej.{' '}
              <span className="mono">192.168.10.56:9100</span>) para imprimir directo por ESC/POS en
              lugar del navegador web. Puede marcar cualquiera como <strong>predeterminada</strong> o
              asignarla a cada terminal.
            </p>
          </div>
          {canManage ? (
            <Button variant="secondary" onClick={openCreateModal}>
              Avanzado / USB
            </Button>
          ) : null}
        </div>

        {canManage ? (
          <div className="quick-ip-box">
            <div className="quick-ip-grid">
              <Field label="Nombre de la impresora">
                <TextInput
                  value={quickName}
                  onChange={(event) => setQuickName(event.target.value)}
                  placeholder="Ej. RECEPCIÓN POS-80C"
                  maxLength={80}
                />
              </Field>
              <Field label="Dirección IP en red" required>
                <TextInput
                  value={quickHost}
                  onChange={(event) => setQuickHost(event.target.value)}
                  placeholder="Ej. 192.168.10.56"
                  maxLength={120}
                />
              </Field>
              <Field label="Puerto TCP">
                <TextInput
                  type="number"
                  inputMode="numeric"
                  min={1}
                  max={65535}
                  value={quickPort}
                  onChange={(event) => setQuickPort(Number(event.target.value) || 9100)}
                />
              </Field>
              <Button onClick={addQuickIpPrinter} loading={savingQuick}>
                Agregar por IP
              </Button>
            </div>
            <div className="quick-ip-footer">
              <span className="field-hint">
                Establecer esta impresora de red como predeterminada al agregarla (reemplaza al
                navegador web).
              </span>
              <Toggle checked={quickAsDefault} onChange={setQuickAsDefault} />
            </div>
          </div>
        ) : null}

        {error && !modalOpen ? <div className="form-error">{error}</div> : null}

        <div className="printer-cards-grid">
          {printers.map((printer) => {
            const agent = printer.bridge_agent_id ? agentMap.get(printer.bridge_agent_id) : null;
            return (
              <article
                key={printer.id}
                className={`printer-card ${printer.active ? '' : 'row-inactive'}`}
              >
                <div className="printer-card-head">
                  <div>
                    <div className="printer-card-title">{printer.name}</div>
                    <div className="printer-card-sub mono">
                      {printer.connection_type === 'NETWORK'
                        ? `${printer.host}:${printer.port}`
                        : printer.connection_type === 'LOCAL'
                          ? printer.local_printer_name
                          : 'Diálogo de impresión del navegador'}
                    </div>
                  </div>
                  <div className="printer-badges">
                    {printer.is_default ? (
                      <span className="status-badge status-ok">Predeterminada</span>
                    ) : null}
                    <span className="status-badge status-muted">
                      {connectionLabel(printer.connection_type)}
                    </span>
                  </div>
                </div>

                <div className="printer-meta-pills">
                  {printer.connection_type !== 'BROWSER' ? (
                    <span className="role-chip">
                      {printer.delivery_mode === 'BRIDGE'
                        ? agent
                          ? `Puente: ${agent.name} (${agent.online ? 'En línea' : 'Sin conexión'})`
                          : 'Puente: Cualquier agente en línea'
                        : 'Envío directo (Local/VPN)'}
                    </span>
                  ) : null}
                  {printer.connection_type !== 'BROWSER' ? (
                    <>
                      <span className="role-chip">
                        {printer.print_logo ? 'Con logo' : 'Solo texto'}
                      </span>
                      <span className="role-chip">{cutLabel(printer.cut_mode)}</span>
                      {printer.open_cash_drawer ? (
                        <span className="role-chip">Cajón en efectivo</span>
                      ) : null}
                    </>
                  ) : null}
                  {!printer.active ? <span className="role-chip">Inactiva</span> : null}
                </div>

                <div className="printer-card-actions">
                  {canManage && !printer.is_default ? (
                    <Button
                      size="small"
                      loading={settingDefaultId === printer.id}
                      onClick={() => void makeDefaultPrinter(printer)}
                    >
                      Usar predeterminada
                    </Button>
                  ) : null}
                  <Button
                    size="small"
                    variant="secondary"
                    loading={testingId === printer.id}
                    onClick={() => void testPrinter(printer)}
                  >
                    Probar impresión
                  </Button>
                  {canManage ? (
                    <>
                      <Button size="small" variant="ghost" onClick={() => openEditModal(printer)}>
                        Editar
                      </Button>
                      <Button
                        size="small"
                        variant="danger"
                        onClick={() => void removePrinter(printer)}
                      >
                        Eliminar
                      </Button>
                    </>
                  ) : null}
                </div>
              </article>
            );
          })}
        </div>

        {printers.length === 0 ? (
          <div className="empty-inline">
            Aún no hay impresoras registradas. Ingrese arriba la IP y puerto de su impresora térmica
            y pulse «Agregar por IP».
          </div>
        ) : null}
      </section>

      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Modo de despliegue e impresión</h2>
            <p className="section-description">
              Elija si el servidor corre en la red local del hotel o en un VPS en la nube. Esto
              preconfigura cómo se envían los tickets ESC/POS a sus impresoras térmicas de 80 mm.
            </p>
          </div>
          <span className="section-hint">Local / VPS</span>
        </div>

        <div className="service-grid">
          <button
            type="button"
            className={`service-option ${deploymentMode === 'LOCAL' ? 'is-selected' : ''}`}
            disabled={!canManage || savingPrefs}
            onClick={() => void savePreferences('LOCAL', autoPrint, scale)}
          >
            <div className="service-option-copy">
              <span className="service-name">Servidor Local (Red del Hotel)</span>
              <span className="card-note" style={{ marginTop: 0 }}>
                Imprime directo por IP:Puerto TCP o USB/Windows desde esta PC servidor.
              </span>
            </div>
            <span className="service-check" aria-hidden="true">
              {deploymentMode === 'LOCAL' ? '✓' : ''}
            </span>
          </button>

          <button
            type="button"
            className={`service-option ${deploymentMode === 'VPS' ? 'is-selected' : ''}`}
            disabled={!canManage || savingPrefs}
            onClick={() => void savePreferences('VPS', autoPrint, scale)}
          >
            <div className="service-option-copy">
              <span className="service-name">Servidor en VPS (Nube)</span>
              <span className="card-note" style={{ marginTop: 0 }}>
                Envía los tickets al Agente Puente del hotel para imprimir en IPs locales o USB.
              </span>
            </div>
            <span className="service-check" aria-hidden="true">
              {deploymentMode === 'VPS' ? '✓' : ''}
            </span>
          </button>
        </div>

        <div className="invoice-row" style={{ marginTop: '1rem' }}>
          <div>
            <div className="field-label">Auto-imprimir al emitir pase</div>
            <div className="field-hint">
              Si la terminal tiene una impresora directa (IP:Puerto o USB), imprime las 2 copias en
              cuanto se emite el pase sin abrir diálogo.
            </div>
          </div>
          <Toggle
            checked={autoPrint}
            disabled={!canManage || savingPrefs}
            onChange={(value) => void savePreferences(deploymentMode, value, scale)}
          />
        </div>
      </section>

      {deploymentMode === 'VPS' || agents.length > 0 ? (
        <section className="card">
          <div className="section-heading">
            <div>
              <h2>Agentes Puente locales (para VPS)</h2>
              <p className="section-description">
                Cuando el servidor corre en un VPS, ejecute <span className="mono">pases-print-agent.exe</span>{' '}
                en una PC dentro de la red del hotel. Un solo agente alcanza todas las impresoras IP:Puerto
                de la red local, o puede crear varios agentes nombrados para PCs con impresoras USB.
              </p>
            </div>
            <span className="section-hint">Puente VPS → LAN</span>
          </div>

          {canManage ? (
            <div className="inline-field" style={{ marginBottom: '1rem' }}>
              <Field label="Nuevo agente puente" className="agent-name-field">
                <TextInput
                  value={newAgentName}
                  onChange={(event) => setNewAgentName(event.target.value)}
                  placeholder="Ej. PUENTE RECEPCIÓN"
                  maxLength={60}
                />
              </Field>
              <Button onClick={createAgent} loading={creatingAgent}>
                Crear agente
              </Button>
            </div>
          ) : null}

          <div className="printer-cards-grid">
            {agents.map((agent) => (
              <article key={agent.id} className="printer-card">
                <div className="printer-card-head">
                  <div>
                    <div className="printer-card-title">{agent.name}</div>
                    <div className="printer-card-sub mono">
                      Token: {agent.token.slice(0, 12)}••••
                    </div>
                  </div>
                  <span className={`status-badge ${agent.online ? 'status-ok' : 'status-muted'}`}>
                    <span className="status-dot" />
                    {agent.online ? 'En línea' : 'Sin conexión'}
                  </span>
                </div>

                <div className="card-note" style={{ marginTop: 0 }}>
                  {agent.last_seen_at
                    ? `Última actividad: ${formatDateTime(agent.last_seen_at)}`
                    : 'Nunca conectado todavía. Copie print-agent.json en data\\print-agent.json y ejecute scripts\\iniciar.bat.'}
                </div>

                {agent.reported_printers.length > 0 ? (
                  <div className="printer-meta-pills">
                    {agent.reported_printers.map((name) => (
                      <span key={name} className="role-chip">
                        USB/Win: {name}
                      </span>
                    ))}
                  </div>
                ) : null}

                {canManage ? (
                  <div className="printer-card-actions">
                    <Button size="small" variant="secondary" onClick={() => void copyAgentConfig(agent)}>
                      Copiar print-agent.json
                    </Button>
                    <Button size="small" variant="ghost" onClick={() => void rotateToken(agent)}>
                      Rotar token
                    </Button>
                    <Button size="small" variant="danger" onClick={() => void removeAgent(agent)}>
                      Eliminar
                    </Button>
                  </div>
                ) : null}
              </article>
            ))}
          </div>

          {agents.length === 0 ? (
            <div className="empty-inline">
              No hay Agentes Puente creados. Solo los necesita si aloja el sistema en un VPS en la nube.
            </div>
          ) : null}
        </section>
      ) : null}

      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Respaldo por navegador (80 mm)</h2>
            <p className="section-description">
              Ajuste la escala tipográfica para la vista web `/imprimir/:id` cuando se imprima desde
              el navegador.
            </p>
          </div>
        </div>

        <Field
          label={`Escala tipográfica en vista web (${scale}%)`}
          hint="Tipografía de alto contraste (#000000, peso 700-800) calibrada para 80 mm."
        >
          <div className="scale-slider-row">
            <input
              type="range"
              min={80}
              max={135}
              step={5}
              value={scale}
              onChange={(event) => setScale(Number(event.target.value))}
              className="scale-slider"
              disabled={!canManage}
            />
            <span className="scale-badge mono">{scale}%</span>
            {canManage ? (
              <Button
                size="small"
                variant="secondary"
                loading={savingPrefs}
                onClick={() => void savePreferences(deploymentMode, autoPrint, scale)}
              >
                Aplicar
              </Button>
            ) : null}
          </div>
        </Field>

        <div className="form-actions">
          <Button
            variant="ghost"
            onClick={() => window.open('/imprimir/prueba?auto=1', '_blank')}
          >
            Abrir prueba web de 80 mm
          </Button>
        </div>
      </section>

      <Modal
        open={modalOpen}
        title={editingId ? 'Editar impresora térmica' : 'Agregar impresora térmica'}
        subtitle="Configure impresión local (USB/Windows), de red (IP y Puerto TCP) o respaldo web."
        onClose={() => setModalOpen(false)}
        size="wide"
        footer={
          <>
            <Button variant="ghost" onClick={() => setModalOpen(false)}>
              Cancelar
            </Button>
            <Button onClick={savePrinter} loading={savingPrinter}>
              {editingId ? 'Guardar cambios' : 'Guardar impresora'}
            </Button>
          </>
        }
      >
        <div className="form-stack">
          <Field label="Nombre de la impresora" required>
            <TextInput
              value={form.name}
              onChange={(event) => setForm({ ...form, name: event.target.value })}
              placeholder="Ej. RECEPCIÓN EPSON 80MM o CAJA RESTAURANTE RED"
              maxLength={80}
            />
          </Field>

          <Field label="Tipo de conexión" required>
            <div className="chip-group">
              {(
                [
                  { id: 'NETWORK', label: 'Red (IP + Puerto)' },
                  { id: 'LOCAL', label: 'Local (USB / Windows)' },
                  { id: 'BROWSER', label: 'Navegador Web' },
                ] as { id: PrinterConnectionType; label: string }[]
              ).map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  className={`chip-option ${form.connection_type === opt.id ? 'is-selected' : ''}`}
                  onClick={() => setForm({ ...form, connection_type: opt.id })}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </Field>

          {form.connection_type !== 'BROWSER' ? (
            <Field
              label="Modo de envío"
              hint={
                form.delivery_mode === 'BRIDGE'
                  ? 'Ideal para VPS: el servidor envía el ticket al Agente Puente del hotel.'
                  : 'Ideal para servidor en red local (o VPS con VPN): el backend imprime directo.'
              }
            >
              <div className="chip-group">
                {(
                  [
                    { id: 'DIRECT', label: 'Directo desde servidor (Local / VPN)' },
                    { id: 'BRIDGE', label: 'Vía Agente Puente (VPS)' },
                  ] as { id: PrinterDeliveryMode; label: string }[]
                ).map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    className={`chip-option ${form.delivery_mode === opt.id ? 'is-selected' : ''}`}
                    onClick={() => setForm({ ...form, delivery_mode: opt.id })}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </Field>
          ) : null}

          {form.connection_type === 'NETWORK' ? (
            <div className="field-grid">
              <Field label="Dirección IP o Host" hint="Ej. 192.168.1.50" required>
                <TextInput
                  value={form.host}
                  onChange={(event) => setForm({ ...form, host: event.target.value })}
                  placeholder="192.168.1.50"
                />
              </Field>
              <Field label="Puerto TCP" hint="Estándar ESC/POS: 9100" required>
                <TextInput
                  type="number"
                  inputMode="numeric"
                  min={1}
                  max={65535}
                  value={form.port}
                  onChange={(event) => setForm({ ...form, port: Number(event.target.value) || 9100 })}
                />
              </Field>
            </div>
          ) : null}

          {form.connection_type === 'LOCAL' ? (
            <div className="form-stack">
              <div className="inline-field">
                <Field
                  label="Nombre exacto de la impresora en Windows"
                  hint="Tal como aparece en Panel de Control → Impresoras."
                  className="agent-name-field"
                  required
                >
                  <TextInput
                    value={form.local_printer_name}
                    onChange={(event) =>
                      setForm({ ...form, local_printer_name: event.target.value })
                    }
                    placeholder="Ej. EPSON TM-T20III Receipt"
                  />
                </Field>
                <Button variant="secondary" loading={detecting} onClick={detectDevices}>
                  Detectar impresoras
                </Button>
              </div>
              {detectedPrinterNames.length > 0 ? (
                <div className="chip-group">
                  {detectedPrinterNames.map((name) => (
                    <button
                      key={name}
                      type="button"
                      className={`chip-option ${
                        form.local_printer_name === name ? 'is-selected' : ''
                      }`}
                      onClick={() => setForm({ ...form, local_printer_name: name })}
                    >
                      {name}
                    </button>
                  ))}
                </div>
              ) : null}
            </div>
          ) : null}

          {form.connection_type !== 'BROWSER' && form.delivery_mode === 'BRIDGE' ? (
            <Field
              label="Agente Puente asignado"
              hint="Para impresoras IP:Puerto en la red local puede dejar «Cualquier agente en línea»."
            >
              <Select
                value={form.bridge_agent_id ?? ''}
                onChange={(event) =>
                  setForm({
                    ...form,
                    bridge_agent_id: event.target.value ? Number(event.target.value) : null,
                  })
                }
              >
                <option value="">Cualquier agente en línea</option>
                {agents.map((agent) => (
                  <option key={agent.id} value={agent.id}>
                    {agent.name} ({agent.online ? 'En línea' : 'Sin conexión'})
                  </option>
                ))}
              </Select>
            </Field>
          ) : null}

          {form.connection_type !== 'BROWSER' ? (
            <>
              <Field label="Corte automático de papel">
                <div className="chip-group">
                  {(
                    [
                      { id: 'PARTIAL', label: 'Corte parcial' },
                      { id: 'FULL', label: 'Corte completo' },
                      { id: 'NONE', label: 'Sin corte' },
                    ] as { id: CutMode; label: string }[]
                  ).map((opt) => (
                    <button
                      key={opt.id}
                      type="button"
                      className={`chip-option ${form.cut_mode === opt.id ? 'is-selected' : ''}`}
                      onClick={() => setForm({ ...form, cut_mode: opt.id })}
                    >
                      {opt.label}
                    </button>
                  ))}
                </div>
              </Field>

              <div className="invoice-row">
                <div>
                  <div className="field-label">Imprimir logo del hotel en el ticket</div>
                  <div className="field-hint">
                    Convierte el logo PNG/JPG configurado a mapa de bits térmico 80 mm.
                  </div>
                </div>
                <Toggle
                  checked={form.print_logo}
                  onChange={(value) => setForm({ ...form, print_logo: value })}
                />
              </div>

              <div className="invoice-row">
                <div>
                  <div className="field-label">Abrir cajón de dinero (solo EFECTIVO)</div>
                  <div className="field-hint">Envía pulso ESC/POS al cajón conectado a la impresora.</div>
                </div>
                <Toggle
                  checked={form.open_cash_drawer}
                  onChange={(value) => setForm({ ...form, open_cash_drawer: value })}
                />
              </div>
            </>
          ) : null}

          <div className="invoice-row">
            <div>
              <div className="field-label">Usar como impresora predeterminada</div>
              <div className="field-hint">Se elige por defecto en terminales sin impresora propia.</div>
            </div>
            <Toggle
              checked={form.is_default}
              onChange={(value) => setForm({ ...form, is_default: value })}
            />
          </div>

          <div className="invoice-row">
            <div>
              <div className="field-label">Impresora activa</div>
              <div className="field-hint">Disponible en selectores de impresión.</div>
            </div>
            <Toggle
              checked={form.active}
              onChange={(value) => setForm({ ...form, active: value })}
            />
          </div>

          {error ? <div className="form-error">{error}</div> : null}
        </div>
      </Modal>
    </div>
  );
}
