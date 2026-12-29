interface ToggleSwitchProps {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export function ToggleSwitch({ label, checked, onChange }: ToggleSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className={checked ? "pi-switch pi-switch-on" : "pi-switch"}
      onClick={() => onChange(!checked)}
    >
      <span className="pi-switch-thumb" aria-hidden="true" />
    </button>
  );
}
