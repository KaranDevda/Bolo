interface Props {
  label: string;
  on: boolean;
  disabled?: boolean;
  onChange(on: boolean): void;
}

export const Switch = ({ label, on, disabled, onChange }: Props) => (
  <button type="button" role="switch" className="switch" aria-checked={on} disabled={disabled} onClick={() => onChange(!on)}>
    <span>{label}</span><i aria-hidden="true" />
  </button>
);
