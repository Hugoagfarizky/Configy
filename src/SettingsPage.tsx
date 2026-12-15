import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, Copy, Monitor, Moon, Sun } from "lucide-react";
import { quietButton } from "./components/controls";

export type Theme = "system" | "light" | "dark";

/** Match the page's colours to the setting (the title bar follows in Rust). */
export function applyThemeToPage(theme: Theme): void {
  document.documentElement.style.colorScheme = theme === "system" ? "light dark" : theme;
}

const THEMES: { value: Theme; label: string; icon: typeof Sun }[] = [
  { value: "system", label: "System", icon: Monitor },
  { value: "light", label: "Light", icon: Sun },
  { value: "dark", label: "Dark", icon: Moon },
];

export function SettingsPage({ theme, onTheme }: { theme: Theme; onTheme: (theme: Theme) => void }) {
  const [error, setError] = useState<string | null>(null);

  const choose = async (next: Theme) => {
    setError(null);
    applyThemeToPage(next);
    onTheme(next);
    try {
      await invoke("set_theme", { theme: next });
    } catch (err) {
      applyThemeToPage(theme);
      onTheme(theme);
      setError(String(err));
    }
  };

  return (
    <div className="px-6 pt-5 pb-5">
      <h1 className="text-[22px] font-semibold tracking-[-0.01em]">Settings</h1>
      <section className="bento-card rounded-[24px] p-5 mt-4 max-w-[440px]">
        <h2 id="theme-label" className="text-[15px] font-semibold">
          Theme
        </h2>
        <div role="radiogroup" aria-labelledby="theme-label" className="mt-3 grid grid-cols-3 gap-1 p-1 rounded-2xl bg-[var(--surface-tile)]">
          {THEMES.map(({ value, label, icon: Icon }) => (
            <button
              key={value}
              type="button"
              role="radio"
              aria-checked={theme === value}
              onClick={() => void choose(value)}
              className={`h-9 rounded-xl inline-flex items-center justify-center gap-1.5 text-sm font-semibold transition-colors ${
                theme === value
                  ? "bg-[var(--surface-card)] shadow-[var(--shadow-card)]"
                  : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              }`}
            >
              <Icon size={15} strokeWidth={1.75} aria-hidden="true" />
              {label}
            </button>
          ))}
        </div>
        {error && (
          <p role="alert" className="mt-3 text-xs text-[var(--status-failed)]">
            {error}
          </p>
        )}
      </section>
      <AgentAccess />
    </div>
  );
}

/** How to connect an AI agent to Configy's MCP server. */
function AgentAccess() {
  const [config, setConfig] = useState<string | null>(null);
  const [note, setNote] = useState<"copied" | "failed" | null>(null);

  useEffect(() => {
    invoke<string | null>("mcp_server")
      .then((command) => command && setConfig(JSON.stringify({ mcpServers: { configy: { command } } }, null, 2)))
      .catch(() => undefined);
  }, []);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(config ?? "");
      setNote("copied");
    } catch {
      setNote("failed");
    }
    window.setTimeout(() => setNote(null), 2000);
  };

  return (
    <section className="bento-card rounded-[24px] p-5 mt-4 max-w-[560px]">
      <h2 className="text-[15px] font-semibold">AI agents</h2>
      <p className="mt-1 text-sm text-[var(--text-muted)]">
        Add this to your agent's MCP settings to let it see your presences, switch them and change what they show.
      </p>
      {config ? (
        <>
          <pre className="configy-scroll mt-3 overflow-x-auto rounded-2xl bg-[var(--surface-subtle)] p-4 text-xs leading-relaxed select-text">
            {config}
          </pre>
          <div className="mt-3 flex items-center gap-3">
            <button type="button" className={quietButton} onClick={() => void copy()}>
              {note === "copied" ? <Check size={15} aria-hidden="true" /> : <Copy size={15} strokeWidth={1.75} aria-hidden="true" />}
              {note === "copied" ? "Copied" : "Copy"}
            </button>
            <span role="status" className="text-xs text-[var(--status-failed)]">
              {note === "failed" && "Couldn't copy. Select the text instead."}
            </span>
          </div>
        </>
      ) : (
        <p className="mt-3 text-sm">The MCP server isn't next to Configy. Install Configy again to add it.</p>
      )}
    </section>
  );
}
