/**
 * Show/hide parts of the claude-rpc card.
 *
 * The card's lines are templates such as "{todayCostFmt} · {modelPretty}".
 * Hiding an element drops the "·"-separated pieces that use its variables.
 * The full templates are kept next to the filtered ones (under `_configy` in
 * the same file), so showing an element again brings back the exact text.
 */

export type Element = "project" | "cost" | "model" | "tool" | "file" | "tokens" | "messages" | "rotation" | "button";

export interface Frame {
  details?: string;
  state?: string;
  largeImageText?: string;
  requires?: string | string[];
}

export interface StatusEntry extends Frame {
  rotation?: Frame[];
}

export interface CardButton {
  label: string;
  url: string;
}

export interface Layout {
  largeImageText: string;
  smallImageText: string;
  byStatus: Record<string, StatusEntry>;
  buttons: CardButton[];
}

export interface ClaudeConfig {
  appName?: string;
  activityType?: number;
  showElapsed?: boolean;
  statusAssets?: Record<string, string>;
  presence?: Partial<Layout> & { githubButton?: boolean };
  _configy?: { base: Layout; hidden: Element[] };
}

type TextElement = Exclude<Element, "rotation" | "button">;

/** Which element a variable belongs to. First match wins. */
const OWNERS: [TextElement, RegExp][] = [
  ["cost", /cost|budget|cacheSaved/i],
  ["tokens", /token|cachePct|billable/i],
  ["messages", /message|prompt/i],
  ["file", /file|lines|languag/i],
  ["model", /model/i],
  ["tool", /tool|bash|statusVerbose/i],
  ["project", /project|^cwd$|dirName|gitRepo|concurrentList/i],
];

export function ownerOf(variable: string): TextElement | null {
  return OWNERS.find(([, pattern]) => pattern.test(variable))?.[0] ?? null;
}

const variablesIn = (text: string): string[] => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]);

function usesHidden(text: string, hidden: ReadonlySet<Element>): boolean {
  return variablesIn(text).some((name) => {
    const owner = ownerOf(name);
    return owner !== null && hidden.has(owner);
  });
}

export function filterText(text: string, hidden: ReadonlySet<Element>): string {
  if (!usesHidden(text, hidden)) return text;
  // "Working in {project}" still says something useful without the project.
  const trimmed = hidden.has("project") ? text.replace(/ in \{project(?:Pretty)?\}/g, "") : text;
  return trimmed
    .split("·")
    .map((piece) => piece.trim())
    .filter((piece) => piece && !usesHidden(piece, hidden))
    .join(" · ");
}

function filterFrame<T extends Frame>(frame: T, hidden: ReadonlySet<Element>): T {
  const next = { ...frame };
  for (const key of ["details", "state", "largeImageText"] as const) {
    const text = next[key];
    if (typeof text === "string") next[key] = filterText(text, hidden);
  }
  return next;
}

/** A rotating stat about something hidden goes away whole, not just its numbers. */
function keepsMeaning(frame: Frame, hidden: ReadonlySet<Element>): boolean {
  const requires = frame.requires === undefined ? [] : [frame.requires].flat();
  if (usesHidden(requires.map((name) => `{${name}}`).join(""), hidden)) return false;
  return !frame.details || filterText(frame.details, hidden) !== "";
}

export function applyHidden(base: Layout, hiddenList: readonly Element[]): Layout {
  const hidden = new Set(hiddenList);
  const byStatus: Record<string, StatusEntry> = {};
  for (const [status, entry] of Object.entries(base.byStatus)) {
    const next = filterFrame(entry, hidden);
    if (entry.rotation) {
      // Always written, even when empty: a missing list brings back claude-rpc's own.
      next.rotation = hidden.has("rotation")
        ? []
        : entry.rotation.filter((f) => keepsMeaning(f, hidden)).map((f) => filterFrame(f, hidden));
    }
    byStatus[status] = next;
  }
  return {
    largeImageText: filterText(base.largeImageText, hidden),
    // An empty text falls back to "Using Bash", which would show the tool after all.
    smallImageText: filterText(base.smallImageText, hidden) || "{status}",
    byStatus,
    buttons: hidden.has("button") ? [] : base.buttons,
  };
}

function currentLayout(config: ClaudeConfig): Layout {
  const p = config.presence ?? {};
  return {
    largeImageText: p.largeImageText ?? "",
    smallImageText: p.smallImageText || "{statusVerbose}",
    byStatus: p.byStatus ?? {},
    buttons: p.buttons ?? [],
  };
}

/** Same content, whatever the key order. */
function same(a: unknown, b: unknown): boolean {
  const sorted = (_: string, value: unknown) =>
    value && typeof value === "object" && !Array.isArray(value)
      ? Object.fromEntries(Object.entries(value).sort(([x], [y]) => (x < y ? -1 : 1)))
      : value;
  return JSON.stringify(a, sorted) === JSON.stringify(b, sorted);
}

/**
 * The full templates and what is hidden. If someone edited the file by hand
 * after Configy, their version wins and becomes the new full template.
 */
export function readLayout(config: ClaudeConfig): { base: Layout; hidden: Element[] } {
  const current = currentLayout(config);
  const saved = config._configy;
  if (saved?.base && Array.isArray(saved.hidden) && same(applyHidden(saved.base, saved.hidden), current)) return saved;
  return { base: current, hidden: [] };
}

export function layoutPatch(base: Layout, hidden: Element[]): Pick<ClaudeConfig, "presence" | "_configy"> {
  return { presence: applyHidden(base, hidden), _configy: { base, hidden } };
}

/** Fill a template the way claude-rpc does: empty pieces disappear. */
export function fill(template: string, value: (name: string) => string | undefined): string {
  const filled = template.replace(/\{(\w+)\}/g, (whole, name: string) => value(name) ?? whole);
  if (!filled.includes("·")) return filled.trim();
  return filled
    .split("·")
    .map((piece) => piece.trim())
    .filter(Boolean)
    .join(" · ");
}
