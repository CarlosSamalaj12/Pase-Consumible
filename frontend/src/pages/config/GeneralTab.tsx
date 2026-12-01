import { useCallback, useEffect, useRef, useState, type ChangeEvent } from 'react';

import { BrandMark } from '../../components/BrandMark';
import { Button } from '../../components/Button';
import { Field, TextInput, Toggle } from '../../components/Field';
import { useAuth } from '../../hooks/useAuth';
import { useBranding } from '../../hooks/useBranding';
import { useRealtime } from '../../hooks/useRealtime';
import { useToast } from '../../hooks/useToast';
import { api, ApiError } from '../../services/api';
import type { DatabaseCheck, Settings } from '../../types';
import { formatBytes } from '../../utils/format';

interface SettingsForm {
  hotel_name: string;
  hotel_subtitle: string;
  printer_name: string;
  copies_per_print: number;
  ticket_font_scale: number;
  business_day_start_hour: number;
  open_browser: boolean;
}

export function GeneralTab() {
  const { can } = useAuth();
  const { reload: reloadBranding } = useBranding();
  const { notify } = useToast();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [form, setForm] = useState<SettingsForm>({
    hotel_name: '',
    hotel_subtitle: '',
    printer_name: '',
    copies_per_print: 2,
    ticket_font_scale: 100,
    business_day_start_hour: 0,
    open_browser: true,
  });
  const [dbPath, setDbPath] = useState('');
  const [dbCheck, setDbCheck] = useState<DatabaseCheck | null>(null);
  const [folio, setFolio] = useState('');
  const [saving, setSaving] = useState(false);
  const [uploadingLogo, setUploadingLogo] = useState(false);
  const [deletingLogo, setDeletingLogo] = useState(false);
  const [checking, setChecking] = useState(false);
  const [switching, setSwitching] = useState(false);
  const [savingFolio, setSavingFolio] = useState(false);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const response = await api.settings.get();
      setSettings(response);
      setDbPath(response.database_path);
      setFolio(String(response.next_folio));
      setForm({
        hotel_name: response.hotel_name,
        hotel_subtitle: response.hotel_subtitle,
        printer_name: response.printer_name,
        copies_per_print: response.copies_per_print,
        ticket_font_scale: response.ticket_font_scale || 100,
        business_day_start_hour: response.business_day_start_hour,
        open_browser: response.open_browser,
      });
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo cargar la configuración.');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  useRealtime(['settings.changed', 'settings.folio'], () => {
    void load();
  });

  const saveSettings = async () => {
    setError('');
    setSaving(true);
    try {
      const response = await api.settings.update({
        ...form,
        deployment_mode: settings?.deployment_mode ?? 'LOCAL',
        auto_print_on_create: settings?.auto_print_on_create ?? false,
      });
      setSettings(response);
      await reloadBranding();
      notify('Configuración guardada.', 'success');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo guardar la configuración.');
    } finally {
      setSaving(false);
    }
  };

  const handleLogoFile = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;
    if (file.size > 2 * 1024 * 1024) {
      setError('El logo no puede superar los 2 MB.');
      return;
    }
    const allowed = ['image/png', 'image/jpeg', 'image/jpg', 'image/svg+xml', 'image/webp'];
    if (!allowed.includes(file.type)) {
      setError('Formato no soportado. Seleccione una imagen PNG, JPG, SVG o WebP.');
      return;
    }
    setError('');
    setUploadingLogo(true);
    try {
      const dataUrl = await new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result ?? ''));
        reader.onerror = () => reject(new Error('No se pudo leer el archivo seleccionado.'));
        reader.readAsDataURL(file);
      });
      const response = await api.settings.uploadLogo(file.type, dataUrl);
      setSettings(response);
      await reloadBranding();
      notify('Logo del hotel actualizado.', 'success');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo subir el logo.');
    } finally {
      setUploadingLogo(false);
    }
  };

  const removeLogo = async () => {
    if (!window.confirm('¿Desea quitar el logo personalizado y restaurar el monograma?')) {
      return;
    }
    setError('');
    setDeletingLogo(true);
    try {
      const response = await api.settings.deleteLogo();
      setSettings(response);
      await reloadBranding();
      notify('Logo personalizado eliminado.', 'info');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo eliminar el logo.');
    } finally {
      setDeletingLogo(false);
    }
  };

  const checkDatabase = async () => {
    setError('');
    setChecking(true);
    try {
      const result = await api.settings.checkDatabase(dbPath);
      setDbCheck(result);
    } catch (err) {
      setDbCheck(null);
      setError(err instanceof ApiError ? err.message : 'No se pudo revisar la ruta.');
    } finally {
      setChecking(false);
    }
  };

  const switchDatabase = async () => {
    if (
      !window.confirm(
        'Se cambiará la base de datos activa. Verifique que la ruta sea correcta. ¿Desea continuar?',
      )
    ) {
      return;
    }
    setError('');
    setSwitching(true);
    try {
      const result = await api.settings.switchDatabase(dbPath);
      setSettings(result.settings);
      setDbPath(result.settings.database_path);
      setDbCheck(null);
      setFolio(String(result.settings.next_folio));
      notify(result.message, 'info');
      await load();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo cambiar la base de datos.');
    } finally {
      setSwitching(false);
    }
  };

  const saveFolio = async () => {
    const next = Number(folio);
    if (!Number.isInteger(next) || next < 1) {
      setError('Ingrese un correlativo válido.');
      return;
    }
    setError('');
    setSavingFolio(true);
    try {
      const result = await api.settings.setFolio(next);
      notify(result.message, 'success');
      await load();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo actualizar el correlativo.');
    } finally {
      setSavingFolio(false);
    }
  };

  return (
    <div className="config-stack">
      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Logo de la aplicación y del ticket</h2>
            <p className="section-description">
              Se muestra en el login, la barra de navegación y el encabezado del ticket térmico de
              80 mm.
            </p>
          </div>
          <span className="section-hint">PNG · JPG · SVG</span>
        </div>

        <div className="logo-uploader">
          <BrandMark size="large" logoUrl={settings?.has_logo ? settings.logo_url : null} />
          <div className="logo-uploader-body">
            <div className="logo-uploader-status">
              {settings?.has_logo
                ? 'Logo personalizado activo en la interfaz y en los tickets.'
                : 'Usando monograma clásico JL. Puede subir el logotipo oficial del hotel.'}
            </div>
            <div className="form-actions">
              <input
                ref={fileInputRef}
                type="file"
                accept="image/png,image/jpeg,image/svg+xml,image/webp"
                onChange={handleLogoFile}
                style={{ display: 'none' }}
              />
              <Button
                variant="secondary"
                loading={uploadingLogo}
                disabled={!can('settings.manage')}
                onClick={() => fileInputRef.current?.click()}
              >
                {settings?.has_logo ? 'Cambiar logo' : 'Subir logo'}
              </Button>
              {settings?.has_logo ? (
                <Button
                  variant="ghost"
                  loading={deletingLogo}
                  disabled={!can('settings.manage')}
                  onClick={removeLogo}
                >
                  Restaurar monograma
                </Button>
              ) : null}
            </div>
            <p className="card-note">
              Recomendación para impresora térmica 80 mm: imagen nítida de alto contraste (fondo
              blanco o transparente), máximo 2 MB.
            </p>
          </div>
        </div>
      </section>

      <section className="card">
        <div className="section-heading">
          <h2>Datos del hotel y tickets</h2>
          <span className="section-hint">Se imprimen en el encabezado</span>
        </div>
        <div className="field-grid">
          <Field label="Nombre del hotel" required>
            <TextInput
              value={form.hotel_name}
              onChange={(event) => setForm({ ...form, hotel_name: event.target.value })}
              maxLength={40}
            />
          </Field>
          <Field label="Subtítulo">
            <TextInput
              value={form.hotel_subtitle}
              onChange={(event) => setForm({ ...form, hotel_subtitle: event.target.value })}
              maxLength={60}
            />
          </Field>
        </div>
        <div className="field-grid">
          <Field label="Copias por emisión" hint="Recomendado: 2 (hotel y cliente).">
            <TextInput
              type="number"
              inputMode="numeric"
              min={1}
              max={5}
              value={form.copies_per_print}
              onChange={(event) =>
                setForm({ ...form, copies_per_print: Number(event.target.value) })
              }
            />
          </Field>
          <Field
            label="Hora de corte del día"
            hint="Los pases antes de esta hora cuentan para el día anterior."
          >
            <TextInput
              type="number"
              inputMode="numeric"
              min={0}
              max={23}
              value={form.business_day_start_hour}
              onChange={(event) =>
                setForm({ ...form, business_day_start_hour: Number(event.target.value) })
              }
            />
          </Field>
        </div>

        <Field
          label={`Escala tipográfica del ticket térmico (${form.ticket_font_scale}%)`}
          hint="Ajuste fino entre 80% y 135% si su impresora de 80 mm requiere letra más grande o compacta."
        >
          <div className="scale-slider-row">
            <input
              type="range"
              min={80}
              max={135}
              step={5}
              value={form.ticket_font_scale}
              onChange={(event) =>
                setForm({ ...form, ticket_font_scale: Number(event.target.value) })
              }
              className="scale-slider"
              disabled={!can('settings.manage')}
            />
            <span className="scale-badge mono">{form.ticket_font_scale}%</span>
          </div>
        </Field>

        <div className="invoice-row">
          <div>
            <div className="field-label">Abrir el navegador al iniciar el servicio</div>
            <div className="field-hint">Útil en el equipo de recepción.</div>
          </div>
          <Toggle
            checked={form.open_browser}
            onChange={(value) => setForm({ ...form, open_browser: value })}
          />
        </div>
        <Field
          label="Impresora global de referencia"
          hint="Respaldo general. Cada PC puede tener su propia impresora en Configuración → Terminales; el navegador siempre muestra el diálogo de impresión."
        >
          <TextInput
            value={form.printer_name}
            onChange={(event) => setForm({ ...form, printer_name: event.target.value })}
            placeholder="Ej. EPSON TM-T20III"
            maxLength={120}
          />
        </Field>
        <div className="form-actions">
          <Button onClick={saveSettings} loading={saving} disabled={!can('settings.manage')}>
            Guardar configuración
          </Button>
        </div>
      </section>

      <section className="card">
        <div className="section-heading">
          <h2>Base de datos SQLite</h2>
          <span className="section-hint">Ruta configurable</span>
        </div>
        {settings ? (
          <div className="info-grid">
            <div>
              <span className="info-label">Archivo activo</span>
              <span className="info-value mono">{settings.database_path}</span>
            </div>
            <div>
              <span className="info-label">Tamaño</span>
              <span className="info-value">{formatBytes(settings.database_size_bytes)}</span>
            </div>
            <div>
              <span className="info-label">Configuración</span>
              <span className="info-value mono">{settings.config_path}</span>
            </div>
          </div>
        ) : null}

        <Field
          label="Nueva ruta del archivo (.sqlite / .db)"
          hint="Puede ser absoluta (C:\Pases\pases.sqlite) o relativa a la carpeta del sistema. Si no existe, se crea y se inicializa."
        >
          <TextInput
            value={dbPath}
            onChange={(event) => setDbPath(event.target.value)}
            placeholder="C:\Pases\pases.sqlite"
          />
        </Field>

        {dbCheck ? (
          <div className={`callout ${dbCheck.exists ? 'callout-info' : 'callout-warn'}`}>
            <strong>{dbCheck.absolute_path}</strong>
            <div>{dbCheck.message}</div>
            {dbCheck.exists ? (
              <div className="callout-meta">
                {formatBytes(dbCheck.size_bytes)} · {dbCheck.users} usuario(s) · {dbCheck.passes}{' '}
                pase(s)
              </div>
            ) : null}
          </div>
        ) : null}

        <div className="form-actions">
          <Button
            variant="secondary"
            onClick={checkDatabase}
            loading={checking}
            disabled={!can('database.manage') || !dbPath.trim()}
          >
            Probar ruta
          </Button>
          <Button
            onClick={switchDatabase}
            loading={switching}
            disabled={!can('database.manage') || !dbPath.trim()}
          >
            Activar esta base de datos
          </Button>
        </div>
        <p className="card-note">
          Si la nueva base no contiene usuarios, el acceso inicial es{' '}
          <strong>admin / admin123</strong>.
        </p>
      </section>

      <section className="card">
        <div className="section-heading">
          <h2>Correlativo de pases</h2>
          <span className="section-hint">Asignación atómica</span>
        </div>
        <p className="card-note">
          El siguiente folio se incrementa dentro de la misma transacción de emisión. Puede
          ajustarlo para continuar la numeración anterior del hotel.
        </p>
        <div className="inline-field">
          <Field label="Siguiente folio">
            <TextInput
              type="number"
              inputMode="numeric"
              min={1}
              value={folio}
              onChange={(event) => setFolio(event.target.value)}
            />
          </Field>
          <Button
            variant="secondary"
            onClick={saveFolio}
            loading={savingFolio}
            disabled={!can('settings.manage')}
          >
            Actualizar correlativo
          </Button>
        </div>
      </section>

      {error ? <div className="form-error">{error}</div> : null}
    </div>
  );
}
