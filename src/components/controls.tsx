import { useEffect, useId, useState, type ReactNode, type RefObject } from "react";

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  disabled?: boolean;
}

export function Switch({ checked, onChange, label, disabled }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative h-6 w-10 shrink-0 rounded-full transition-colors disabled:opacity-50 ${
        checked ? "bg-[var(--accent-solid)]" : "bg-[var(--switch-off)]"
      }`}
    >
      <span
        className={`absolute top-[3px] left-[3px] size-[18px] rounded-full bg-white shadow-sm transition-transform ${
          checked ? "translate-x-4" : ""
        }`}
      />
    </button>
  );
}

/** A row that switches when its text is clicked too. */
export function SwitchRow({ label, hint, checked, onChange }: Omit<SwitchProps, "disabled"> & { hint?: string }) {
  return (
    <div className="flex items-center gap-3 py-2">
      <div className="min-w-0 flex-1 cursor-pointer" onClick={() => onChange(!checked)}>
        <div className="text-sm">{label}</div>
        {hint && <div className="text-xs text-[var(--text-muted)]">{hint}</div>}
      </div>
      <Switch checked={checked} onChange={onChange} label={label} />
    </div>
  );
}

const FIELD =
  "w-full h-9 px-3 rounded-xl text-sm bg-[var(--surface-subtle)] border border-[var(--border-strong)] text-[var(--text-primary)] placeholder:text-[var(--text-muted)]";

interface TextFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  hint?: ReactNode;
  /** Returns what's wrong. A wrong value stays in the box and isn't saved. */
  validate?: (value: string) => string | null;
  inputRef?: RefObject<HTMLInputElement | null>;
  maxLength?: number;
}

export function TextField({ label, value, onChange, hint, validate, inputRef, maxLength = 128 }: TextFieldProps) {
  const id = useId();
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  const problem = validate?.(draft) ?? null;
  return (
    <div>
      <label htmlFor={id} className="block text-xs font-semibold text-[var(--text-secondary)] mb-1.5">
        {label}
      </label>
      <input
        id={id}
        ref={inputRef}
        type="text"
        value={draft}
        maxLength={maxLength}
        spellCheck={false}
        autoComplete="off"
        aria-invalid={problem !== null}
        aria-describedby={problem || hint ? `${id}-note` : undefined}
        onChange={(event) => {
          const next = event.target.value;
          setDraft(next);
          if (!validate?.(next)) onChange(next);
        }}
        className={FIELD}
      />
      {(problem || hint) && (
        <p id={`${id}-note`} className={`mt-1 text-xs ${problem ? "text-[var(--status-failed)]" : "text-[var(--text-muted)]"}`}>
          {problem ?? hint}
        </p>
      )}
    </div>
  );
}

interface SelectFieldProps<T extends string | number> {
  label: string;
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
}

export function SelectField<T extends string | number>({ label, value, options, onChange }: SelectFieldProps<T>) {
  const id = useId();
  return (
    <div>
      <label htmlFor={id} className="block text-xs font-semibold text-[var(--text-secondary)] mb-1.5">
        {label}
      </label>
      <select
        id={id}
        value={value}
        onChange={(event) => onChange(options[event.target.selectedIndex].value)}
        className={FIELD}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}

export function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="mt-6 first:mt-0">
      <h3 className="text-[15px] font-semibold mb-2">{title}</h3>
      {children}
    </section>
  );
}

export const quietButton =
  "h-9 px-3.5 rounded-2xl inline-flex items-center gap-1.5 whitespace-nowrap text-sm font-semibold bg-[var(--surface-tile)] hover:bg-[var(--surface-tile-hover)] disabled:opacity-50 transition-colors";
