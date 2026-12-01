import type {
  InputHTMLAttributes,
  ReactNode,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from 'react';

interface FieldProps {
  label: string;
  hint?: string;
  required?: boolean;
  children: ReactNode;
  className?: string;
}

export function Field({ label, hint, required, children, className = '' }: FieldProps) {
  return (
    <label className={`field ${className}`}>
      <span className="field-label">
        {label}
        {required ? <span className="field-required"> *</span> : null}
      </span>
      {children}
      {hint ? <span className="field-hint">{hint}</span> : null}
    </label>
  );
}

export function TextInput(props: InputHTMLAttributes<HTMLInputElement>) {
  const { className = '', ...rest } = props;
  return <input className={`input ${className}`} {...rest} />;
}

export function Select(props: SelectHTMLAttributes<HTMLSelectElement>) {
  const { className = '', children, ...rest } = props;
  return (
    <select className={`input select ${className}`} {...rest}>
      {children}
    </select>
  );
}

export function TextArea(props: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  const { className = '', ...rest } = props;
  return <textarea className={`input textarea ${className}`} {...rest} />;
}

export function Toggle({
  checked,
  onChange,
  labelOn = 'SÍ',
  labelOff = 'NO',
  disabled,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  labelOn?: string;
  labelOff?: string;
  disabled?: boolean;
}) {
  return (
    <div className={`toggle ${disabled ? 'is-disabled' : ''}`}>
      <button
        type="button"
        className={`toggle-option ${checked ? 'is-active' : ''}`}
        onClick={() => !disabled && onChange(true)}
        disabled={disabled}
      >
        {labelOn}
      </button>
      <button
        type="button"
        className={`toggle-option ${!checked ? 'is-active' : ''}`}
        onClick={() => !disabled && onChange(false)}
        disabled={disabled}
      >
        {labelOff}
      </button>
    </div>
  );
}
