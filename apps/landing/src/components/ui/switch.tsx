type SwitchProps = {
  isOn: boolean;
  label: string;
  onChange: (isOn: boolean) => void;
  tone?: "light" | "dark";
};

export function Switch({ isOn, label, onChange, tone = "light" }: SwitchProps) {
  const track = isOn ? "bg-accent" : tone === "dark" ? "bg-white/20" : "bg-line-strong";
  return (
    <button
      type="button"
      role="switch"
      aria-checked={isOn}
      aria-label={label}
      onClick={() => onChange(!isOn)}
      className={`relative h-5 w-8.5 shrink-0 rounded-full transition-colors ${track}`}
    >
      <span
        aria-hidden="true"
        className={`absolute top-0.5 left-0.5 size-4 rounded-full bg-white transition-transform duration-200 ${isOn ? "translate-x-3.5" : ""}`}
      />
    </button>
  );
}
