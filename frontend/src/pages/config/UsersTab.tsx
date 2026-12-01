import { useCallback, useEffect, useState } from 'react';

import { Button } from '../../components/Button';
import { Field, Select, TextInput, Toggle } from '../../components/Field';
import { Modal } from '../../components/Modal';
import { useAuth } from '../../hooks/useAuth';
import { useToast } from '../../hooks/useToast';
import { api, ApiError } from '../../services/api';
import type { Role, User } from '../../types';
import { formatDate } from '../../utils/format';

interface EditorState {
  mode: 'create' | 'edit';
  id: number | null;
  username: string;
  full_name: string;
  role: Role;
  active: boolean;
  password: string;
}

const ROLES: Role[] = ['RECEPCION', 'CAJERO', 'REPORTES', 'ADMIN'];

export function UsersTab() {
  const { can, user: currentUser } = useAuth();
  const { notify } = useToast();
  const [users, setUsers] = useState<User[]>([]);
  const [editor, setEditor] = useState<EditorState | null>(null);
  const [resetTarget, setResetTarget] = useState<User | null>(null);
  const [newPassword, setNewPassword] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const [loadError, setLoadError] = useState('');

  const load = useCallback(async () => {
    try {
      setUsers(await api.users.list());
      setLoadError('');
    } catch (err) {
      setLoadError(err instanceof ApiError ? err.message : 'No se pudieron cargar los usuarios.');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const canManage = can('users.manage');

  const openCreate = () => {
    setError('');
    setEditor({
      mode: 'create',
      id: null,
      username: '',
      full_name: '',
      role: 'RECEPCION',
      active: true,
      password: '',
    });
  };

  const openEdit = (user: User) => {
    setError('');
    setEditor({
      mode: 'edit',
      id: user.id,
      username: user.username,
      full_name: user.full_name,
      role: user.role,
      active: user.active,
      password: '',
    });
  };

  const save = async () => {
    if (!editor) return;
    setError('');
    if (!editor.full_name.trim()) {
      setError('El nombre completo es obligatorio.');
      return;
    }
    if (editor.mode === 'create') {
      if (!editor.username.trim()) {
        setError('El usuario es obligatorio.');
        return;
      }
      if (editor.password.length < 6) {
        setError('La contraseña debe tener al menos 6 caracteres.');
        return;
      }
    }
    setSaving(true);
    try {
      if (editor.mode === 'create') {
        await api.users.create({
          username: editor.username,
          full_name: editor.full_name,
          role: editor.role,
          password: editor.password,
        });
        notify('Usuario creado.', 'success');
      } else if (editor.id !== null) {
        await api.users.update(editor.id, {
          full_name: editor.full_name,
          role: editor.role,
          active: editor.active,
        });
        notify('Usuario actualizado.', 'success');
      }
      setEditor(null);
      await load();
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo guardar el usuario.');
    } finally {
      setSaving(false);
    }
  };

  const deactivate = async (user: User) => {
    if (!window.confirm(`¿Desactivar al usuario ${user.username}? Se conservará el historial de pases.`)) {
      return;
    }
    try {
      await api.users.delete(user.id);
      notify('Usuario desactivado; su historial se conserva.', 'success');
      await load();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : 'No se pudo desactivar.', 'error');
    }
  };

  const resetPassword = async () => {
    if (!resetTarget) return;
    if (newPassword.length < 6) {
      setError('La contraseña debe tener al menos 6 caracteres.');
      return;
    }
    setSaving(true);
    setError('');
    try {
      await api.users.resetPassword(resetTarget.id, newPassword);
      notify('Contraseña restablecida.', 'success');
      setResetTarget(null);
      setNewPassword('');
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo restablecer la contraseña.');
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="config-stack">
      <section className="card">
        <div className="section-heading">
          <div>
            <h2>Usuarios y roles</h2>
            <p className="section-description">
              Roles base: recepción, cajero, reportes y administrador. Los permisos finos se ajustan
              en la pestaña Permisos.
            </p>
          </div>
          {canManage ? (
            <Button variant="secondary" size="small" onClick={openCreate}>
              Nuevo usuario
            </Button>
          ) : null}
        </div>

        {loadError ? <div className="form-error">{loadError}</div> : null}

        <div className="table-wrap">
          <table className="table">
            <thead>
              <tr>
                <th>Usuario</th>
                <th>Nombre</th>
                <th>Rol</th>
                <th>Estado</th>
                <th>Creado</th>
                {canManage ? <th>Acciones</th> : null}
              </tr>
            </thead>
            <tbody>
              {users.map((user) => (
                <tr key={user.id} className={user.active ? '' : 'row-inactive'}>
                  <td className="mono cell-strong">{user.username}</td>
                  <td>{user.full_name}</td>
                  <td>
                    <span className="role-chip">{user.role}</span>
                  </td>
                  <td>
                    <span className={`status-badge ${user.active ? 'status-ok' : 'status-muted'}`}>
                      {user.active ? 'Activo' : 'Inactivo'}
                    </span>
                  </td>
                  <td className="mono">{formatDate(user.created_at)}</td>
                  {canManage ? (
                    <td className="cell-actions">
                      <button
                        type="button"
                        className="text-button"
                        onClick={() => openEdit(user)}
                      >
                        Editar
                      </button>
                      <button
                        type="button"
                        className="text-button"
                        onClick={() => {
                          setError('');
                          setNewPassword('');
                          setResetTarget(user);
                        }}
                      >
                        Contraseña
                      </button>
                      {user.active && user.id !== currentUser?.id ? (
                        <button
                          type="button"
                          className="text-button text-danger"
                          onClick={() => deactivate(user)}
                        >
                          Desactivar
                        </button>
                      ) : null}
                    </td>
                  ) : null}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {users.length === 0 ? <div className="empty-inline">Sin usuarios.</div> : null}
      </section>

      <Modal
        open={editor !== null}
        title={editor?.mode === 'create' ? 'Nuevo usuario' : 'Editar usuario'}
        subtitle={
          editor?.mode === 'edit'
            ? 'El nombre de usuario no se puede cambiar.'
            : 'La contraseña inicial puede cambiarse después.'
        }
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
            <Field label="Usuario" required>
              <TextInput
                value={editor.username}
                onChange={(event) =>
                  setEditor({ ...editor, username: event.target.value.toLowerCase() })
                }
                disabled={editor.mode === 'edit'}
                maxLength={30}
                autoComplete="off"
              />
            </Field>
            <Field label="Nombre completo" required>
              <TextInput
                value={editor.full_name}
                onChange={(event) => setEditor({ ...editor, full_name: event.target.value })}
                maxLength={90}
              />
            </Field>
            <Field label="Rol" required>
              <Select
                value={editor.role}
                onChange={(event) => setEditor({ ...editor, role: event.target.value as Role })}
              >
                {ROLES.map((role) => (
                  <option key={role} value={role}>
                    {role}
                  </option>
                ))}
              </Select>
            </Field>
            {editor.mode === 'create' ? (
              <Field label="Contraseña inicial" hint="Mínimo 6 caracteres." required>
                <TextInput
                  type="password"
                  value={editor.password}
                  onChange={(event) => setEditor({ ...editor, password: event.target.value })}
                  autoComplete="new-password"
                />
              </Field>
            ) : (
              <div className="invoice-row">
                <div>
                  <div className="field-label">Usuario activo</div>
                  <div className="field-hint">Puede reactivarlo en cualquier momento.</div>
                </div>
                <Toggle
                  checked={editor.active}
                  onChange={(value) => setEditor({ ...editor, active: value })}
                />
              </div>
            )}
            {error ? <div className="form-error">{error}</div> : null}
          </div>
        ) : null}
      </Modal>

      <Modal
        open={resetTarget !== null}
        title={`Restablecer contraseña · ${resetTarget?.username ?? ''}`}
        onClose={() => setResetTarget(null)}
        size="narrow"
        footer={
          <>
            <Button variant="ghost" onClick={() => setResetTarget(null)}>
              Cancelar
            </Button>
            <Button onClick={resetPassword} loading={saving}>
              Restablecer
            </Button>
          </>
        }
      >
        <div className="form-stack">
          <Field label="Nueva contraseña" hint="Mínimo 6 caracteres." required>
            <TextInput
              type="password"
              value={newPassword}
              onChange={(event) => setNewPassword(event.target.value)}
              autoComplete="new-password"
              autoFocus
            />
          </Field>
          {error ? <div className="form-error">{error}</div> : null}
        </div>
      </Modal>
    </div>
  );
}
