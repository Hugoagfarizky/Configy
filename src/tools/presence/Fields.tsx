import { useRef } from "react";
import { Section, SelectField, SwitchRow, TextField } from "../../components/controls";
import { layoutPatch, readLayout, type ClaudeConfig, type Element, type Layout } from "./claudeTemplate.ts";
import { ACTIVITY_TYPES, CLAUDE_STATUSES, CLAUDE_VARIABLES, DEFAULTS, type Config } from "./model";

interface FieldsProps {
  config: Config;
  update: (patch: Config, typing?: boolean) => void;
}

type ToggleSpec = { key: string; label: string; hint?: string };

const SWITCHES: Record<"gemini" | "antigravity", ToggleSpec[]> = {
  gemini: [
    { key: "showTitle", label: "Chat title" },
    { key: "showWork", label: "Current activity", hint: "Chatting, making images, Deep Research and so on" },
    { key: "showElapsed", label: "Elapsed time" },
    { key: "switchWithOthers", label: "Take turns with other apps", hint: "Show the app you used last" },
  ],
  antigravity: [
    { key: "showTitle", label: "Conversation title" },
    { key: "showWorkspace", label: "Project" },
    { key: "showStatus", label: "Agent status" },
    { key: "showModel", label: "Model" },
    { key: "showModelIcon", label: "Model icon" },
    { key: "showElapsed", label: "Elapsed time" },
    { key: "alwaysWorking", label: "Always show as working", hint: "Even while the agent waits for you" },
  ],
};

/** Gemini and Antigravity: plain keys in the script's config.json. */
export function ScriptFields({ id, config, update }: FieldsProps & { id: "gemini" | "antigravity" }) {
  const c = { ...DEFAULTS[id], ...config };
  const str = (key: string) => (typeof c[key] === "string" ? (c[key] as string) : "");
  const typed = (key: string) => (value: string) => update({ [key]: value }, true);
  return (
    <>
      <Section title="Show on the card">
        <div className="divide-y divide-[var(--border-subtle)]">
          {SWITCHES[id].map(({ key, label, hint }) => (
            <SwitchRow key={key} label={label} hint={hint} checked={Boolean(c[key])} onChange={(on) => update({ [key]: on })} />
          ))}
        </div>
      </Section>
      <Section title="Text">
        <div className="grid gap-4">
          {id === "gemini" ? (
            <>
              <TextField
                label="Line 1 when the chat title is hidden"
                value={str("details")}
                onChange={typed("details")}
              />
              <TextField label="Line 2" value={str("statusText")} onChange={typed("statusText")} hint="Leave empty to hide it" />
              <SelectField
                label="Text in the member list"
                value={Number(c.statusDisplayType)}
                options={[
                  { value: 0, label: "App name" },
                  { value: 1, label: "Line 2" },
                  { value: 2, label: "Line 1" },
                ]}
                onChange={(value) => update({ statusDisplayType: value })}
              />
            </>
          ) : (
            <>
              <TextField label="While the agent works" value={str("workingText")} onChange={typed("workingText")} />
              <TextField
                label="While the agent waits"
                value={str("waitingText")}
                onChange={typed("waitingText")}
                hint={c.alwaysWorking ? "Not used while “Always show as working” is on" : undefined}
              />
            </>
          )}
          <ActivityType config={c} update={update} />
        </div>
      </Section>
    </>
  );
}

function ActivityType({ config, update }: FieldsProps) {
  return (
    <SelectField
      label="Activity type"
      value={Number(config.activityType) || 0}
      options={ACTIVITY_TYPES}
      onChange={(value) => update({ activityType: value })}
    />
  );
}

const ELEMENTS: { element: Element; label: string; hint?: string }[] = [
  { element: "project", label: "Project" },
  { element: "cost", label: "Cost" },
  { element: "model", label: "Model" },
  { element: "tool", label: "Tool in use" },
  { element: "file", label: "File and code stats" },
  { element: "tokens", label: "Tokens" },
  { element: "messages", label: "Prompts" },
  { element: "rotation", label: "Rotating stats", hint: "Streaks, totals and milestones that take turns on the card" },
];

interface ClaudeFieldsProps extends FieldsProps {
  status: string;
  onStatus: (status: string) => void;
  known: (name: string) => boolean;
}

/** Claude: templates per status, filtered by what is switched off. */
export function ClaudeFields({ config, update, status, onStatus, known }: ClaudeFieldsProps) {
  const c = config as ClaudeConfig;
  const { base, hidden } = readLayout(c);
  const save = (nextBase: Layout, nextHidden: Element[], typing = false) =>
    update(layoutPatch(nextBase, nextHidden) as Config, typing);
  const show = (element: Element, on: boolean) =>
    save(base, on ? hidden.filter((e) => e !== element) : [...hidden, element]);
  const entry = base.byStatus[status] ?? {};
  const setLine = (line: "details" | "state") => (value: string) =>
    save({ ...base, byStatus: { ...base.byStatus, [status]: { ...entry, [line]: value } } }, hidden, true);
  const button = base.buttons[0] ?? { label: "", url: "" };
  const setButton = (change: Partial<typeof button>) =>
    save({ ...base, buttons: [{ ...button, ...change }, ...base.buttons.slice(1)] }, hidden, true);

  return (
    <>
      <Section title="Show on the card">
        <div className="divide-y divide-[var(--border-subtle)]">
          {ELEMENTS.map(({ element, label, hint }) => (
            <SwitchRow
              key={element}
              label={label}
              hint={hint}
              checked={!hidden.includes(element)}
              onChange={(on) => show(element, on)}
            />
          ))}
          <SwitchRow label="Elapsed time" checked={c.showElapsed !== false} onChange={(on) => update({ showElapsed: on })} />
          <SwitchRow
            label="GitHub button"
            hint="Links to the project when it's a public GitHub repository"
            checked={c.presence?.githubButton !== false}
            onChange={(on) => update({ presence: { githubButton: on } })}
          />
          <SwitchRow label="Custom button" checked={!hidden.includes("button")} onChange={(on) => show("button", on)} />
        </div>
      </Section>

      <Section title="Text">
        <div className="grid gap-4">
          <SelectField label="When Claude is" value={status} options={CLAUDE_STATUSES} onChange={onStatus} />
          <TemplateField key={`${status}-1`} label="Line 1" value={entry.details ?? ""} onChange={setLine("details")} known={known} />
          <TemplateField key={`${status}-2`} label="Line 2" value={entry.state ?? ""} onChange={setLine("state")} known={known} />
          {hidden.some((e) => e !== "rotation" && e !== "button") && (
            <p className="text-xs text-[var(--text-muted)]">
              These lines keep their full text. Parts that are switched off above are left out on Discord.
            </p>
          )}
          <ActivityType config={config} update={update} />
        </div>
      </Section>

      {!hidden.includes("button") && (
        <Section title="Custom button">
          <div className="grid gap-4">
            <TextField
              label="Label"
              value={button.label}
              maxLength={32}
              onChange={(label) => setButton({ label })}
              validate={(value) => (value.trim() ? null : "A button needs a label")}
            />
            <TextField
              label="Link"
              value={button.url}
              maxLength={512}
              onChange={(url) => setButton({ url: url.trim() })}
              validate={(value) => (/^https?:\/\/\S+$/i.test(value.trim()) ? null : "Enter a link that starts with https://")}
              hint="Discord doesn't show you your own buttons, but other people see them"
            />
          </div>
        </Section>
      )}
    </>
  );
}

interface TemplateFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  known: (name: string) => boolean;
}

/** A text with {variables}, and a list to insert them where the cursor was. */
function TemplateField({ label, value, onChange, known }: TemplateFieldProps) {
  const input = useRef<HTMLInputElement>(null);
  const unknown = [...value.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).filter((name) => !known(name));
  const insert = (name: string) => {
    const at = input.current?.selectionStart ?? value.length;
    const end = input.current?.selectionEnd ?? at;
    onChange(`${value.slice(0, at)}{${name}}${value.slice(end)}`);
    input.current?.focus();
  };
  return (
    <div className="relative">
      <TextField
        label={label}
        value={value}
        onChange={onChange}
        inputRef={input}
        maxLength={256}
        hint={unknown.length ? `Unknown variable: ${unknown.map((name) => `{${name}}`).join(", ")}` : undefined}
      />
      <select
        aria-label={`Insert a variable into ${label.toLowerCase()}`}
        value=""
        onChange={(event) => insert(event.target.value)}
        className="absolute right-0 -top-1 h-6 w-[130px] rounded-lg text-xs font-semibold bg-transparent text-[var(--accent-solid)] cursor-pointer"
      >
        <option value="" disabled>
          Insert variable
        </option>
        {CLAUDE_VARIABLES.map((v) => (
          <option key={v.name} value={v.name}>
            {v.label}
          </option>
        ))}
      </select>
    </div>
  );
}
