import { invoke } from "@tauri-apps/api/core";
import { applyHidden, fill, readLayout, type CardButton, type ClaudeConfig } from "./claudeTemplate.ts";

export type PresenceId = "claude" | "gemini" | "antigravity";
export type PresenceStatus = "showing" | "waiting" | "appClosed" | "off" | "notInstalled" | "error";
export type Config = Record<string, unknown>;

export interface LastData {
  title?: string;
  work?: string;
  workspace?: string;
  model?: string;
  working?: boolean;
}

export interface Presence {
  id: PresenceId;
  enabled: boolean;
  status: PresenceStatus;
  problem: string | null;
  data: LastData | null;
  /** When its config last changed. */
  revision: number;
}

export const listPresences = () => invoke<Presence[]>("list_presences");
export const setEnabled = (id: PresenceId, enabled: boolean) => invoke<void>("set_enabled", { id, enabled });
export const restartPresence = (id: PresenceId) => invoke<void>("restart_presence", { id });
export const getConfig = (id: PresenceId) => invoke<Config>("get_config", { id });
export const saveConfig = (id: PresenceId, patch: Config) => invoke<void>("save_config", { id, patch });
export const restoreOriginal = (id: PresenceId) => invoke<void>("restore_original", { id });
export const readLog = (id: PresenceId) => invoke<string>("read_log", { id });
export const claudeVars = () => invoke<Record<string, unknown> | null>("claude_vars");

const GEMINI_ICON =
  "https://www.gstatic.com/images/branding/productlogos/gemini_2025/v1/web-96dp/logo_gemini_2025_color_2x_web_96dp.png";
const CLAUDE_ICON = "https://cdn.qualit.ly/clawd-working-typing.gif";

export const META: Record<PresenceId, { name: string; icon: string }> = {
  claude: { name: "Claude", icon: CLAUDE_ICON },
  gemini: { name: "Gemini", icon: GEMINI_ICON },
  antigravity: { name: "Antigravity", icon: "https://antigravity.google/assets/image/antigravity-logo.png" },
};

/** The scripts' own defaults (DEFAULTS in each presence.js), for keys the config leaves out. */
export const DEFAULTS: Record<"gemini" | "antigravity", Config> = {
  gemini: {
    showTitle: true,
    showWork: true,
    showElapsed: true,
    switchWithOthers: true,
    statusText: "Gemini",
    details: "Ngobrol dengan Gemini",
    activityType: 0,
    statusDisplayType: 1,
    largeImage: GEMINI_ICON,
  },
  antigravity: {
    showTitle: true,
    showWorkspace: true,
    showStatus: true,
    showModel: true,
    showModelIcon: true,
    showElapsed: true,
    alwaysWorking: false,
    workingText: "✦ Agen bekerja",
    waitingText: "✧ Agen menunggu",
    activityType: 0,
    largeImage: "https://cdn.discordapp.com/app-icons/1440730997460172810/faa4a2559730901e6156627c96a760e6.png?size=512",
  },
};

export interface Card {
  verb: string;
  name: string;
  details: string;
  state: string;
  elapsed: boolean;
  largeImage: string;
  smallImage?: string;
  buttons: CardButton[];
  /** Short text beside the name in the member list. */
  memberList: string;
  sample: boolean;
}

export const ACTIVITY_TYPES = [
  { value: 0, label: "Playing" },
  { value: 2, label: "Listening to" },
  { value: 3, label: "Watching" },
  { value: 5, label: "Competing in" },
];

const verbOf = (type: unknown) => ACTIVITY_TYPES.find((t) => t.value === Number(type))?.label ?? "Playing";
const text = (value: unknown) => (typeof value === "string" ? value.trim() : "");
/** Discord cuts each line at 128 characters. */
const clip = (value: string) => (value.length > 128 ? `${value.slice(0, 127)}…` : value);

/** Mirrors buildActivity in ~/.gemini-rpc/presence.js. */
function geminiCard(config: Config, data: LastData | null): Card {
  const c = { ...DEFAULTS.gemini, ...config };
  const last = data ?? { title: "Weekend trip ideas", work: "💬 Ngobrol" };
  const head = c.showTitle ? last.title || "Chat baru" : text(c.details) || "Gemini";
  const details = c.showWork && last.work ? `${head} · ${last.work}` : head;
  const state = text(c.statusText);
  const name = "Gemin AI"; // the borrowed Discord application's own name
  const short = [name, state || name, details][Number(c.statusDisplayType)] ?? name;
  return {
    verb: verbOf(c.activityType),
    name,
    details: clip(details),
    state: clip(state),
    elapsed: c.showElapsed !== false,
    largeImage: String(c.largeImage),
    buttons: [],
    memberList: short,
    sample: !data,
  };
}

/** Mirrors buildActivity in ~/.antigravity-rpc/presence.js. */
function antigravityCard(config: Config, data: LastData | null): Card {
  const c = { ...DEFAULTS.antigravity, ...config };
  const last = data ?? { title: "Build settings page", workspace: "my-project", model: "Gemini 4 Neon", working: true };
  const title = c.showTitle ? last.title : "";
  const where = c.showWorkspace ? last.workspace : "";
  const details =
    title && where ? `${title} · ${where}` : title || (where ? `Mengerjakan ${where}` : "Ngoding bareng agen");
  const status = c.showStatus ? text(last.working || c.alwaysWorking ? c.workingText : c.waitingText) : "";
  const model = c.showModel ? last.model : "";
  const maker = last.model?.toLowerCase() ?? "";
  const modelIcon = maker.startsWith("gemini") ? GEMINI_ICON : maker.startsWith("claude") ? CLAUDE_ICON : undefined;
  return {
    verb: verbOf(c.activityType),
    name: "antigravity",
    details: clip(details),
    state: clip([status, model].filter(Boolean).join(" · ")),
    elapsed: c.showElapsed !== false,
    largeImage: String(c.largeImage),
    smallImage: c.showModelIcon ? modelIcon : undefined,
    buttons: [],
    memberList: "antigravity",
    sample: !data,
  };
}

export const CLAUDE_STATUSES = [
  { value: "working", label: "Working" },
  { value: "thinking", label: "Thinking" },
  { value: "compacting", label: "Compacting" },
  { value: "shipped", label: "Shipped" },
  { value: "notification", label: "Waiting on you" },
  { value: "idle", label: "Idle" },
];

/** The variables worth offering, with sample values for the preview. */
export const CLAUDE_VARIABLES: { name: string; label: string; sample: string }[] = [
  { name: "project", label: "Project", sample: "my-project" },
  { name: "gitBranch", label: "Git branch", sample: "main" },
  { name: "modelPretty", label: "Model", sample: "Opus 5.5" },
  { name: "todayCostFmt", label: "Cost today", sample: "$4.20" },
  { name: "costEstimateFmt", label: "Cost this session", sample: "$1.35" },
  { name: "allCostFmt", label: "Cost all-time", sample: "$310" },
  { name: "currentToolPretty", label: "Tool in use", sample: "Edit" },
  { name: "toolElapsed", label: "Time in this tool", sample: "12s" },
  { name: "toolsLabel", label: "Tool calls", sample: "48 tool calls" },
  { name: "currentFilePretty", label: "File", sample: "src/App.tsx" },
  { name: "fileLang", label: "Language", sample: "TypeScript" },
  { name: "tokensLabel", label: "Tokens this session", sample: "236.6k tokens" },
  { name: "todayTokensFmt", label: "Tokens today", sample: "1.2M" },
  { name: "messagesLabel", label: "Prompts this session", sample: "9 prompts" },
  { name: "todayPromptsLabel", label: "Prompts today", sample: "31 prompts" },
  { name: "todayHours", label: "Hours today", sample: "2.5h" },
  { name: "allHours", label: "Hours all-time", sample: "83h" },
  { name: "streakLabel", label: "Streak", sample: "12 day streak" },
  { name: "justShippedLabel", label: "What just shipped", sample: "Pushed to main" },
  { name: "lastCommit", label: "Last commit", sample: "Add settings page" },
];

const SAMPLES = new Map(CLAUDE_VARIABLES.map((v) => [v.name, v.sample]));

/** The live value, a sample where there is none yet, or undefined for a name claude-rpc doesn't know. */
export function claudeValue(live: Record<string, unknown> | null) {
  return (name: string): string | undefined => {
    const now = live?.[name];
    if (now !== undefined && now !== null && now !== "") return String(now);
    return SAMPLES.get(name) ?? (live && !(name in live) ? undefined : "");
  };
}

function claudeCard(config: ClaudeConfig, live: Record<string, unknown> | null, status: string): Card {
  const { base, hidden } = readLayout(config);
  const shown = applyHidden(base, hidden);
  const entry = shown.byStatus[status] ?? {};
  const value = claudeValue(live);
  const github = { label: "View on GitHub →", url: "https://github.com" };
  const name = config.appName || "Claude Code";
  return {
    verb: verbOf(config.activityType),
    name,
    details: clip(fill(entry.details ?? "", value)),
    state: clip(fill(entry.state ?? "", value)),
    elapsed: config.showElapsed !== false,
    largeImage: config.statusAssets?.[status] ?? CLAUDE_ICON,
    buttons: [...(config.presence?.githubButton !== false ? [github] : []), ...shown.buttons].slice(0, 2),
    memberList: name,
    sample: !live,
  };
}

export function buildCard(
  id: PresenceId,
  config: Config,
  data: LastData | null,
  claude: { live: Record<string, unknown> | null; status: string },
): Card {
  if (id === "gemini") return geminiCard(config, data);
  if (id === "antigravity") return antigravityCard(config, data);
  return claudeCard(config as ClaudeConfig, claude.live, claude.status);
}

/** JSON merge patch, the same rule the Rust side applies to the file. */
export function mergePatch(target: Config, patch: Config): Config {
  const out = { ...target };
  for (const [key, change] of Object.entries(patch)) {
    const before = out[key];
    if (change === null) delete out[key];
    else if (isObject(change)) out[key] = mergePatch(isObject(before) ? before : {}, change);
    else out[key] = change;
  }
  return out;
}

const isObject = (value: unknown): value is Config =>
  typeof value === "object" && value !== null && !Array.isArray(value);
