import { useState, type FormEvent } from 'react';
import { Navigate } from 'react-router-dom';

import { BrandMark } from '../components/BrandMark';
import { Button } from '../components/Button';
import { Field, TextInput } from '../components/Field';
import { useAuth } from '../hooks/useAuth';
import { useBranding } from '../hooks/useBranding';
import { ApiError } from '../services/api';

export function LoginPage() {
  const { user, login, ready } = useAuth();
  const { branding } = useBranding();
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  if (ready && user) return <Navigate to="/" replace />;

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError('');
    setLoading(true);
    try {
      await login(username, password);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'No se pudo iniciar sesión.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="login-page">
      <div className="login-card">
        <div className="login-brand">
          <BrandMark size="large" />
          <div className="brand-name">{branding.hotel_name}</div>
          <div className="brand-caption">{branding.hotel_subtitle}</div>
        </div>

        <div className="login-rule" />

        <h1 className="login-title">Recepción</h1>
        <p className="login-subtitle">
          Emisión de pases consumibles, liquidación en caja y reportes del hotel.
        </p>

        <form className="login-form" onSubmit={submit}>
          <Field label="Usuario" required>
            <TextInput
              value={username}
              onChange={(event) => setUsername(event.target.value)}
              autoComplete="username"
              autoFocus
              placeholder="usuario"
            />
          </Field>
          <Field label="Contraseña" required>
            <TextInput
              type="password"
              value={password}
              onChange={(event) => setPassword(event.target.value)}
              autoComplete="current-password"
              placeholder="••••••"
            />
          </Field>
          {error ? <div className="form-error">{error}</div> : null}
          <Button type="submit" size="large" loading={loading} className="btn-full">
            Entrar al sistema
          </Button>
        </form>

        <p className="login-footnote">
          Uso interno del hotel. Si olvidó su contraseña, solicite al administrador.
        </p>
      </div>
      <footer className="login-footer">
        Sistema local · Impresión térmica 80 mm · Jardines del Lago
      </footer>
    </div>
  );
}
