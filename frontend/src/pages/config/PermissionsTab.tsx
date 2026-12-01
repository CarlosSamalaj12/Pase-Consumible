import { Fragment, useCallback, useEffect, useMemo, useState } from 'react';

import { Button } from '../../components/Button';
import { useToast } from '../../hooks/useToast';
import { api, ApiError } from '../../services/api';
import type { PermissionDef, PermissionMatrix, Role } from '../../types';

function keyOf(role: Role, permission: string): string {
  return `${role}:${permission}`;
}

export function PermissionsTab() {
  const { notify } = useToast();
  const [matrix, setMatrix] = useState<PermissionMatrix | null>(null);
  const [allowed, setAllowed] = useState<Record<string, boolean>>({});
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const response = await api.permissions.get();
      const map: Record<string, boolean> = {};
      response.matrix.forEach((row) => {
        map[keyOf(row.role, row.permission)] = row.allowed;
      });
      setMatrix(response);
      setAllowed(map);
      setDirty(false);
      setError('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo cargar la matriz.');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const groups = useMemo(() => {
    const map = new Map<string, PermissionDef[]>();
    matrix?.permissions.forEach((permission) => {
      const list = map.get(permission.group) ?? [];
      list.push(permission);
      map.set(permission.group, list);
    });
    return Array.from(map.entries());
  }, [matrix]);

  const toggle = (role: Role, permission: string, value: boolean) => {
    setAllowed((current) => ({ ...current, [keyOf(role, permission)]: value }));
    setDirty(true);
  };

  const save = async () => {
    if (!matrix) return;
    setSaving(true);
    setError('');
    try {
      const updates: { role: Role; permission: string; allowed: boolean }[] = [];
      matrix.roles.forEach((role) => {
        if (role === 'ADMIN') return;
        matrix.permissions.forEach((permission) => {
          updates.push({
            role,
            permission: permission.key,
            allowed: Boolean(allowed[keyOf(role, permission.key)]),
          });
        });
      });
      const response = await api.permissions.update(updates);
      setMatrix(response);
      notify('Matriz de permisos actualizada. Se aplicará en la próxima validación.', 'success');
      setDirty(false);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudieron guardar los permisos.');
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="config-stack">
      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Matriz de permisos</h2>
            <p className="section-description">
              Defina qué puede ver o hacer cada rol. Los cambios se validan en el servidor en cada
              solicitud. ADMIN conserva todos los permisos.
            </p>
          </div>
          <div className="page-actions-group">
            <Button variant="ghost" size="small" onClick={() => void load()}>
              Recargar
            </Button>
            <Button size="small" onClick={save} loading={saving} disabled={!dirty}>
              Guardar cambios
            </Button>
          </div>
        </div>

        {error ? <div className="form-error">{error}</div> : null}
        {!matrix ? <div className="inline-loading">Cargando permisos…</div> : null}

        {matrix ? (
          <div className="table-wrap">
            <table className="table permission-table">
              <thead>
                <tr>
                  <th>Permiso</th>
                  {matrix.roles.map((role) => (
                    <th key={role}>{role}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {groups.map(([group, permissions]) => (
                  <Fragment key={group}>
                    <tr className="group-row">
                      <td colSpan={matrix.roles.length + 1}>{group}</td>
                    </tr>
                    {permissions.map((permission) => (
                      <tr key={permission.key}>
                        <td>
                          {permission.label}
                          <span className="perm-key">{permission.key}</span>
                        </td>
                        {matrix.roles.map((role) => (
                          <td key={role}>
                            <input
                              type="checkbox"
                              className="checkbox"
                              checked={
                                role === 'ADMIN'
                                  ? true
                                  : Boolean(allowed[keyOf(role, permission.key)])
                              }
                              disabled={role === 'ADMIN'}
                              onChange={(event) =>
                                toggle(role, permission.key, event.target.checked)
                              }
                              aria-label={`${role} · ${permission.label}`}
                            />
                          </td>
                        ))}
                      </tr>
                    ))}
                  </Fragment>
                ))}
              </tbody>
            </table>
          </div>
        ) : null}
      </section>
    </div>
  );
}
