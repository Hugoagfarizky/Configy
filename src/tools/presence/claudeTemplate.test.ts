import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { applyHidden, fill, filterText, layoutPatch, readLayout, type Element, type Layout } from "./claudeTemplate.ts";

/** Also tested against the Rust version, `src-tauri/src/presence/claude_template.rs`. */
const fixture = JSON.parse(readFileSync(new URL("./claudeTemplate.fixture.json", import.meta.url), "utf8")) as {
  base: Layout;
  cases: { hidden: Element[]; layout: Layout }[];
};
const { base } = fixture;

const hide = (...elements: Element[]) => applyHidden(base, elements);
const config = (hidden: Element[]) => structuredClone(layoutPatch(base, hidden));

test("nothing hidden leaves every template as it was", () => {
  assert.deepEqual(hide(), base);
});

test("hiding then showing again restores the exact text", () => {
  const all: Element[] = ["project", "cost", "model", "tool", "file", "tokens", "messages", "rotation", "button"];
  for (const hidden of [...all.map((e) => [e]), all]) {
    const read = readLayout(config(hidden));
    assert.deepEqual(read.hidden, hidden);
    assert.deepEqual(applyHidden(read.base, []), base);
  }
});

test("hidden elements leave no trace anywhere", () => {
  const left = JSON.stringify({ ...hide("cost", "project", "model"), buttons: [] });
  assert.doesNotMatch(left.replace(/"requires":\[[^\]]*\]/g, ""), /cost|\{project|model/i);
});

test("project is cut out of a sentence, not the sentence with it", () => {
  assert.equal(filterText("Working in {project}", new Set<Element>(["project"])), "Working");
  assert.equal(filterText("Waiting on you · {project}", new Set<Element>(["project"])), "Waiting on you");
});

test("hiding the tool also hides it from the small icon's text", () => {
  assert.equal(hide("tool").smallImageText, "{status}");
});

test("a rotating stat about something hidden is dropped whole", () => {
  assert.deepEqual(hide("model").byStatus.idle.rotation?.map((f) => f.details), ["{allHours} on Claude all-time"]);
  assert.deepEqual(hide("rotation").byStatus.idle.rotation, []);
});

test("a hand edit made after Configy becomes the new full template", () => {
  const edited = config(["cost"]);
  edited.presence!.byStatus!.idle.details = "Resting";
  const read = readLayout(edited);
  assert.deepEqual(read.hidden, []);
  assert.equal(read.base.byStatus.idle.details, "Resting");
});

test("fill drops empty pieces and leaves unknown variables visible", () => {
  const values: Record<string, string> = { a: "1", b: "" };
  assert.equal(fill("{a} · {b} · {typo}", (name) => values[name]), "1 · {typo}");
});

test("every fixture case gives the layout the Rust version gives", () => {
  for (const { hidden, layout } of fixture.cases) assert.deepEqual(applyHidden(base, hidden), layout);
});
