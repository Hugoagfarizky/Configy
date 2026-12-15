import { useCallback, useEffect, useRef, useState } from "react";
import { FileText, RefreshCw, RotateCcw, TriangleAlert, X } from "lucide-react";
import { quietButton, Switch } from "../../components/controls";
import { ClaudeFields, ScriptFields } from "./Fields";
import { DiscordCard, RemoteImage } from "./DiscordCard";
import {
  buildCard,
  claudeValue,
  claudeVars,
  listPresences,
  META,
  readLog,
  restartPresence,
  setEnabled,
  type Presence,
  type PresenceId,
  type PresenceStatus,
} from "./model";
import { useConfig } from "./useConfig";

const REFRESH_MS = 2000;

const STATUS: Record<PresenceStatus, { label: string; dot: string }> = {
  showing: { label: "Showing now", dot: "var(--status-saved)" },
  waiting: { label: "On, waiting for its turn", dot: "var(--status-warning)" },
  appClosed: { label: "On, app closed", dot: "var(--text-muted)" },
  off: { label: "Off", dot: "var(--switch-off)" },
  notInstalled: { label: "Not installed", dot: "var(--switch-off)" },
  error: { label: "Needs attention", dot: "var(--status-failed)" },
};

export function PresencePage() {
  const [presences, setPresences] = useState<Presence[]>([]);
  const [selected, setSelected] = useState<PresenceId>("claude");
  /** What each presence is being switched to or restarted as, while that runs. */
  const [busy, setBusy] = useState<Partial<Record<PresenceId, string>>>({});
  const [errors, setErrors] = useState<Partial<Record<PresenceId, string>>>({});

  const refresh = useCallback(async () => {
    try {
      setPresences(await listPresences());
    } catch {
      // The next refresh tries again.
    }
  }, []);

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => {
      if (!document.hidden) void refresh();
    }, REFRESH_MS);
    return () => window.clearInterval(timer);
  }, [refresh]);

  const run = async (id: PresenceId, label: string, work: () => Promise<void>) => {
    setBusy((b) => ({ ...b, [id]: label }));
    setErrors((e) => ({ ...e, [id]: undefined }));
    try {
      await work();
    } catch (err) {
      setErrors((e) => ({ ...e, [id]: String(err) }));
    }
    await refresh();
    setBusy((b) => ({ ...b, [id]: undefined }));
  };

  const current = presences.find((p) => p.id === selected);

  return (
    <div className="h-full min-h-0 flex flex-col">
      <header className="px-6 pt-5 pb-4">
        <h1 className="text-[22px] font-semibold tracking-[-0.01em]">Discord presence</h1>
        <p className="text-sm text-[var(--text-muted)]">
          Discord shows one card at a time: the app you used last, out of those switched on.
        </p>
      </header>

      <div className="flex-1 min-h-0 grid grid-cols-[320px_1fr] grid-rows-[auto_minmax(0,1fr)] gap-4 px-6 pb-5">
        <ul className="bento-card rounded-[24px] p-2 grid gap-1">
          {presences.map((p) => {
            const status = STATUS[p.status];
            const name = META[p.id].name;
            const working = busy[p.id];
            return (
              <li
                key={p.id}
                className={`flex items-center gap-3 rounded-2xl pr-3 transition-colors ${
                  selected === p.id ? "bg-[var(--surface-tile)]" : "hover:bg-[var(--surface-subtle)]"
                }`}
              >
                <button
                  type="button"
                  aria-current={selected === p.id}
                  onClick={() => setSelected(p.id)}
                  className="flex-1 min-w-0 flex items-center gap-3 p-3 text-left rounded-2xl"
                >
                  <RemoteImage src={META[p.id].icon} fallback={name} className="size-9 rounded-xl object-contain shrink-0" />
                  <span className="min-w-0">
                    <span className="block text-sm font-semibold">{name}</span>
                    <span className="flex items-center gap-1.5 text-xs text-[var(--text-muted)]">
                      {p.status === "error" && !working ? (
                        <TriangleAlert size={12} className="shrink-0 text-[var(--status-failed)]" aria-hidden="true" />
                      ) : (
                        <span className="size-2 rounded-full shrink-0" style={{ background: status.dot }} />
                      )}
                      <span className="truncate">{working ?? status.label}</span>
                    </span>
                  </span>
                </button>
                <Switch
                  label={`${name} presence`}
                  checked={p.enabled}
                  disabled={Boolean(working) || p.status === "notInstalled"}
                  onChange={(on) => void run(p.id, on ? "Turning on…" : "Turning off…", () => setEnabled(p.id, on))}
                />
              </li>
            );
          })}
        </ul>

        {current && (
          <Detail
            key={current.id}
            presence={current}
            busy={Boolean(busy[current.id])}
            error={errors[current.id]}
            onRestart={() => void run(current.id, "Restarting…", () => restartPresence(current.id))}
          />
        )}
      </div>
    </div>
  );
}

interface DetailProps {
  presence: Presence;
  busy: boolean;
  error?: string;
  onRestart: () => void;
}

function Detail({ presence, busy, error, onRestart }: DetailProps) {
  const { id } = presence;
  const { config, error: saveError, saving, update, restore } = useConfig(id, presence.revision);
  const [live, setLive] = useState<Record<string, unknown> | null>(null);
  const [status, setStatus] = useState("working");
  const [log, setLog] = useState<string | null>(null);

  useEffect(() => {
    if (id === "claude") claudeVars().then(setLive).catch(() => setLive(null));
  }, [id]);

  if (presence.status === "notInstalled") {
    return (
      <div className="bento-card rounded-[24px] p-6 col-start-2 row-start-1 row-span-2 self-start">
        <h2 className="text-[17px] font-semibold">{META[id].name} presence isn't installed</h2>
        <p className="mt-1 text-sm text-[var(--text-muted)]">Its script wasn't found on this laptop.</p>
      </div>
    );
  }

  const problem = error ?? saveError ?? presence.problem;
  const value = claudeValue(live);

  return (
    <>
      {config && <DiscordCard card={buildCard(id, config, presence.data, { live, status })} off={!presence.enabled} />}

      <div className="bento-card rounded-[24px] col-start-2 row-start-1 row-span-2 min-h-0 min-w-0 flex flex-col overflow-hidden">
        <div className="flex items-baseline gap-3 px-5 pt-4 pb-3 border-b border-[var(--border-subtle)]">
          <h2 className="text-[17px] font-semibold">{META[id].name}</h2>
          <span role="status" className="ml-auto text-xs text-[var(--text-muted)]">
            {saving ? "Saving…" : "Changes save automatically"}
          </span>
        </div>
        <div className="configy-scroll flex-1 min-h-0 overflow-y-auto p-5">
          {problem && (
            <p role="alert" className="mb-4 flex gap-2 text-sm text-[var(--status-failed)]">
              <TriangleAlert size={16} className="shrink-0 mt-0.5" aria-hidden="true" />
              <span className="min-w-0 break-words select-text">{problem}</span>
            </p>
          )}
          {!config ? (
            !problem && <p className="text-sm text-[var(--text-muted)]">Loading settings…</p>
          ) : id === "claude" ? (
            <ClaudeFields
              config={config}
              update={update}
              status={status}
              onStatus={setStatus}
              known={(name) => value(name) !== undefined}
            />
          ) : (
            <ScriptFields id={id} config={config} update={update} />
          )}
        </div>

        <footer className="flex items-center gap-2 px-5 py-3 border-t border-[var(--border-subtle)]">
          <button type="button" className={quietButton} disabled={busy} onClick={() => void restore()} title="Go back to the settings from before Configy">
            <RotateCcw size={15} strokeWidth={1.75} aria-hidden="true" />
            Restore original
          </button>
          <button type="button" className={quietButton} disabled={busy || !presence.enabled} onClick={onRestart}>
            <RefreshCw size={15} strokeWidth={1.75} aria-hidden="true" />
            Restart
          </button>
          <button type="button" className={quietButton} onClick={() => void readLog(id).then(setLog, (err) => setLog(String(err)))}>
            <FileText size={15} strokeWidth={1.75} aria-hidden="true" />
            View log
          </button>
        </footer>
      </div>

      {log !== null && <LogDialog name={META[id].name} log={log} onClose={() => setLog(null)} />}
    </>
  );
}

function LogDialog({ name, log, onClose }: { name: string; log: string; onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const body = useRef<HTMLPreElement>(null);
  useEffect(() => {
    dialog.current?.showModal();
    body.current?.scrollTo(0, body.current.scrollHeight); // newest lines are last
  }, []);
  return (
    <dialog
      ref={dialog}
      aria-label={`${name} log`}
      onClose={onClose}
      onClick={(event) => event.target === dialog.current && dialog.current.close()}
      className="m-auto w-[min(860px,calc(100vw-48px))] rounded-[24px] bg-[var(--surface-card)] text-[var(--text-primary)] border border-[var(--border-subtle)] p-0 backdrop:bg-black/50"
    >
      <div className="p-5">
        <div className="flex items-center mb-3">
          <h2 className="text-[17px] font-semibold">{name} log</h2>
          <button type="button" aria-label="Close" onClick={() => dialog.current?.close()} className="ml-auto size-8 rounded-full inline-flex items-center justify-center hover:bg-[var(--surface-tile)]">
            <X size={17} aria-hidden="true" />
          </button>
        </div>
        <pre ref={body} className="configy-scroll h-[min(440px,60vh)] overflow-auto rounded-2xl bg-[var(--surface-subtle)] p-4 text-xs leading-relaxed select-text">
          {log || "The log is empty."}
        </pre>
      </div>
    </dialog>
  );
}
