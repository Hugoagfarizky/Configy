import { useCallback, useEffect, useRef, useState } from "react";
import { getConfig, mergePatch, restoreOriginal, saveConfig, type Config, type PresenceId } from "./model";

const TYPING_PAUSE_MS = 500;

/**
 * One presence's config, saved as it is edited. The page changes at once; the
 * file follows, after a short pause while typing. When a save fails the page
 * goes back to what the file really says. A new `revision` means the file
 * changed, perhaps by an AI agent, so it is read again.
 */
export function useConfig(id: PresenceId, revision: number) {
  const [config, setConfig] = useState<Config | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const pending = useRef<Config | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const queue = useRef<Promise<void>>(Promise.resolve());
  const edits = useRef(0);

  const load = useCallback(async () => {
    const before = edits.current;
    try {
      const fresh = await getConfig(id);
      // Anything edited meanwhile is newer than what was read.
      if (edits.current === before) setConfig(fresh);
    } catch (err) {
      setError(String(err));
    }
  }, [id]);

  const flush = useCallback(() => {
    window.clearTimeout(timer.current);
    const patch = pending.current;
    if (!patch) return;
    pending.current = null;
    setSaving(true);
    queue.current = queue.current.then(async () => {
      try {
        await saveConfig(id, patch);
        setError(null);
      } catch (err) {
        setError(String(err));
        await load();
      } finally {
        setSaving(false);
      }
    });
  }, [id, load]);

  useEffect(() => {
    if (pending.current) return; // saved soon, which brings a new revision
    void queue.current.then(load);
  }, [load, revision]);

  useEffect(() => flush, [flush]); // leaving mid-edit still saves

  const update = useCallback(
    (patch: Config, typing = false) => {
      edits.current += 1;
      setConfig((current) => mergePatch(current ?? {}, patch));
      pending.current = mergePatch(pending.current ?? {}, patch);
      window.clearTimeout(timer.current);
      if (typing) timer.current = window.setTimeout(flush, TYPING_PAUSE_MS);
      else flush();
    },
    [flush],
  );

  const restore = useCallback(async () => {
    window.clearTimeout(timer.current);
    pending.current = null;
    await queue.current;
    try {
      await restoreOriginal(id);
      setError(null);
    } catch (err) {
      setError(String(err));
    }
    await load();
  }, [id, load]);

  return { config, error, saving, update, restore };
}
