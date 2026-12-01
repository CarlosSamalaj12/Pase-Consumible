import { useCallback, useEffect, useState } from 'react';

import { Button } from '../../components/Button';
import { Field, TextInput, Toggle } from '../../components/Field';
import { Modal } from '../../components/Modal';
import { useAuth } from '../../hooks/useAuth';
import { useRealtime } from '../../hooks/useRealtime';
import { useToast } from '../../hooks/useToast';
import { api, ApiError } from '../../services/api';
import type { CatalogBundle } from '../../types';
import { formatMoney } from '../../utils/format';

type CatalogKind = 'service' | 'area' | 'payment';

interface CatalogItem {
  id: number;
  name: string;
  active: boolean;
  sort_order: number;
  price_adult?: number;
  price_child?: number;
}

interface EditorState {
  id: number | null;
  name: string;
  active: boolean;
  sort_order: string;
  price_adult: string;
  price_child: string;
}

const TITLES: Record<CatalogKind, { title: string; description: string }> = {
  service: {
    title: 'Tipos de servicio y tarifas',
    description: 'El precio se guarda en el pase al emitirlo; los cambios no alteran el historial.',
  },
  area: {
    title: 'Áreas / ubicaciones',
    description: 'Áreas de ingreso del pase. El área de consumo se registra aparte en caja.',
  },
  payment: {
    title: 'Formas de pago',
    description: 'Opciones disponibles al emitir un pase.',
  },
};

function CatalogPanel({
  kind,
  items,
  canManage,
  onChanged,
}: {
  kind: CatalogKind;
  items: CatalogItem[];
  canManage: boolean;
  onChanged: () => void;
}) {
  const { notify } = useToast();
  const [editor, setEditor] = useState<EditorState | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const meta = TITLES[kind];

  const openNew = () => {
    setError('');
    setEditor({
      id: null,
      name: '',
      active: true,
      sort_order: String(items.length + 1),
      price_adult: '0',
      price_child: '0',
    });
  };

  const openEdit = (item: CatalogItem) => {
    setError('');
    setEditor({
      id: item.id,
      name: item.name,
      active: item.active,
      sort_order: String(item.sort_order),
      price_adult: String(item.price_adult ?? 0),
      price_child: String(item.price_child ?? 0),
    });
  };

  const save = async () => {
    if (!editor) return;
    if (!editor.name.trim()) {
      setError('El nombre es obligatorio.');
      return;
    }
    const base = {
      name: editor.name,
      active: editor.active,
      sort_order: Number(editor.sort_order) || 0,
    };
    setSaving(true);
    setError('');
    try {
      if (kind === 'service') {
        const payload = {
          ...base,
          price_adult: Number(editor.price_adult) || 0,
          price_child: Number(editor.price_child) || 0,
        };
        if (editor.id === null) await api.catalogs.createService(payload);
        else await api.catalogs.updateService(editor.id, payload);
      } else if (kind === 'area') {
        if (editor.id === null) await api.catalogs.createArea(base);
        else await api.catalogs.updateArea(editor.id, base);
      } else {
        if (editor.id === null) await api.catalogs.createPayment(base);
        else await api.catalogs.updatePayment(editor.id, base);
      }
      notify('Catálogo actualizado.', 'success');
      setEditor(null);
      onChanged();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo guardar.');
    } finally {
      setSaving(false);
    }
  };

  const toggleActive = async (item: CatalogItem) => {
    try {
      const base = {
        name: item.name,
        active: !item.active,
        sort_order: item.sort_order,
      };
      if (kind === 'service') {
        await api.catalogs.updateService(item.id, {
          ...base,
          price_adult: item.price_adult ?? 0,
          price_child: item.price_child ?? 0,
        });
      } else if (kind === 'area') {
        await api.catalogs.updateArea(item.id, base);
      } else {
        await api.catalogs.updatePayment(item.id, base);
      }
      notify(item.active ? 'Registro desactivado.' : 'Registro activado.', 'success');
      onChanged();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : 'No se pudo actualizar.', 'error');
    }
  };

  const remove = async (item: CatalogItem) => {
    if (!window.confirm(`¿Eliminar "${item.name}"? Si tiene pases emitidos, el sistema pedirá desactivarlo.`)) {
      return;
    }
    try {
      if (kind === 'service') await api.catalogs.deleteService(item.id);
      else if (kind === 'area') await api.catalogs.deleteArea(item.id);
      else await api.catalogs.deletePayment(item.id);
      notify('Registro eliminado.', 'success');
      onChanged();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : 'No se pudo eliminar.', 'error');
    }
  };

  return (
    <section className="card">
      <div className="section-heading">
        <div>
          <h2>{meta.title}</h2>
          <p className="section-description">{meta.description}</p>
        </div>
        {canManage ? (
          <Button variant="secondary" size="small" onClick={openNew}>
            Agregar
          </Button>
        ) : null}
      </div>

      <div className="table-wrap">
        <table className="table table-compact">
          <thead>
            <tr>
              <th>Nombre</th>
              {kind === 'service' ? <th>Adulto</th> : null}
              {kind === 'service' ? <th>Niño</th> : null}
              <th>Orden</th>
              <th>Estado</th>
              {canManage ? <th>Acciones</th> : null}
            </tr>
          </thead>
          <tbody>
            {items.map((item) => (
              <tr key={item.id} className={item.active ? '' : 'row-inactive'}>
                <td className="cell-strong">{item.name}</td>
                {kind === 'service' ? (
                  <td className="mono">{formatMoney(item.price_adult ?? 0)}</td>
                ) : null}
                {kind === 'service' ? (
                  <td className="mono">{formatMoney(item.price_child ?? 0)}</td>
                ) : null}
                <td className="mono">{item.sort_order}</td>
                <td>
                  <span className={`status-badge ${item.active ? 'status-ok' : 'status-muted'}`}>
                    {item.active ? 'Activo' : 'Inactivo'}
                  </span>
                </td>
                {canManage ? (
                  <td className="cell-actions">
                    <button type="button" className="text-button" onClick={() => openEdit(item)}>
                      Editar
                    </button>
                    <button
                      type="button"
                      className="text-button"
                      onClick={() => toggleActive(item)}
                    >
                      {item.active ? 'Desactivar' : 'Activar'}
                    </button>
                    <button
                      type="button"
                      className="text-button text-danger"
                      onClick={() => remove(item)}
                    >
                      Eliminar
                    </button>
                  </td>
                ) : null}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {items.length === 0 ? <div className="empty-inline">Sin registros.</div> : null}

      <Modal
        open={editor !== null}
        title={editor?.id === null ? `Agregar · ${meta.title}` : `Editar · ${editor?.name ?? ''}`}
        onClose={() => setEditor(null)}
        size="narrow"
        footer={
          <>
            <Button variant="ghost" onClick={() => setEditor(null)}>
              Cancelar
            </Button>
            <Button onClick={save} loading={saving}>
              Guardar
            </Button>
          </>
        }
      >
        {editor ? (
          <div className="form-stack">
            <Field label="Nombre" required>
              <TextInput
                value={editor.name}
                onChange={(event) => setEditor({ ...editor, name: event.target.value })}
                maxLength={60}
                autoFocus
              />
            </Field>
            {kind === 'service' ? (
              <div className="field-grid">
                <Field label="Precio adulto" required>
                  <TextInput
                    type="number"
                    min="0"
                    step="0.01"
                    value={editor.price_adult}
                    onChange={(event) =>
                      setEditor({ ...editor, price_adult: event.target.value })
                    }
                  />
                </Field>
                <Field label="Precio niño" required>
                  <TextInput
                    type="number"
                    min="0"
                    step="0.01"
                    value={editor.price_child}
                    onChange={(event) =>
                      setEditor({ ...editor, price_child: event.target.value })
                    }
                  />
                </Field>
              </div>
            ) : null}
            <div className="field-grid">
              <Field label="Orden">
                <TextInput
                  type="number"
                  min="0"
                  max="999"
                  value={editor.sort_order}
                  onChange={(event) => setEditor({ ...editor, sort_order: event.target.value })}
                />
              </Field>
              <div className="invoice-row">
                <div>
                  <div className="field-label">Activo</div>
                  <div className="field-hint">Se muestra al emitir pases.</div>
                </div>
                <Toggle
                  checked={editor.active}
                  onChange={(value) => setEditor({ ...editor, active: value })}
                />
              </div>
            </div>
            {error ? <div className="form-error">{error}</div> : null}
          </div>
        ) : null}
      </Modal>
    </section>
  );
}

export function CatalogsTab() {
  const { can } = useAuth();
  const [bundle, setBundle] = useState<CatalogBundle | null>(null);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setBundle(await api.catalogs.get());
      setError('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudieron cargar los catálogos.');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  useRealtime(['catalog.changed'], () => {
    void load();
  });

  const canManage = can('catalogs.manage');

  const services: CatalogItem[] = (bundle?.services ?? []).map((service) => ({
    id: service.id,
    name: service.name,
    active: service.active,
    sort_order: service.sort_order,
    price_adult: service.price_adult,
    price_child: service.price_child,
  }));
  const areas: CatalogItem[] = (bundle?.areas ?? []).map((area) => ({
    id: area.id,
    name: area.name,
    active: area.active,
    sort_order: area.sort_order,
  }));
  const payments: CatalogItem[] = (bundle?.payment_methods ?? []).map((payment) => ({
    id: payment.id,
    name: payment.name,
    active: payment.active,
    sort_order: payment.sort_order,
  }));

  return (
    <div className="config-stack">
      {!canManage ? (
        <div className="callout callout-warn">
          Su rol puede consultar los catálogos, pero no modificarlos.
        </div>
      ) : null}
      {error ? <div className="form-error">{error}</div> : null}
      <CatalogPanel kind="service" items={services} canManage={canManage} onChanged={load} />
      <CatalogPanel kind="area" items={areas} canManage={canManage} onChanged={load} />
      <CatalogPanel kind="payment" items={payments} canManage={canManage} onChanged={load} />
    </div>
  );
}
