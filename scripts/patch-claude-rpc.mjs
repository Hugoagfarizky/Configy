// Makes claude-rpc read a live transcript in small pieces.
//
// It reads the whole file into one string. Past about 512 MB that fails, nothing
// is cached, and it starts over every few seconds: gigabytes of memory, and a
// daemon too busy to answer Discord. Same code in 1.11.1 and 2.0.2.
//
//   npm run patch:claude-rpc          run again after every claude-rpc update,
//   claude-rpc restart                then restart it
//
// Run it from your own terminal, not from an agent's shell (see AGENTS.md).

import { spawnSync } from "node:child_process";
import { copyFileSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2] ?? join(process.env.APPDATA ?? "", "npm", "node_modules", "claude-rpc");
const file = join(root, "src", "scanner.js");
const MARK = "[configy patch]";

const BEFORE = `    const len = st.size - startOffset;
    if (len > 0) {
      const buf = Buffer.allocUnsafe(len);
      const n = readSync(fd, buf, 0, len, startOffset);
      const text = buf.toString('utf8', 0, n);
      // Only consume through the last newline; a trailing partial line is left
      // for a later read (offset stays before it). \\n is single-byte ASCII so
      // the boundary is exact even with multi-byte content in the lines.
      const lastNl = text.lastIndexOf('\\n');
      if (lastNl !== -1) {
        const complete = text.slice(0, lastNl + 1);
        newOffset = startOffset + Buffer.byteLength(complete, 'utf8');
        sumUsageLines(complete, tokens, seenIds, meta);
      }
    }
`;

const AFTER = `    // ${MARK} Read in pieces, and decode only the lines that can count: a
    // transcript over ~512 MB doesn't fit in one string.
    const chunk = Buffer.allocUnsafe(Math.min(4 * 1024 * 1024, Math.max(1, st.size - startOffset)));
    let carry = null; // start of a line that continues in the next piece
    let pos = startOffset;
    while (pos < st.size) {
      const n = readSync(fd, chunk, 0, Math.min(chunk.length, st.size - pos), pos);
      if (n <= 0) break;
      pos += n;
      const data = carry ? Buffer.concat([carry, chunk.subarray(0, n)]) : chunk.subarray(0, n);
      let start = 0;
      let nl;
      while ((nl = data.indexOf(10, start)) !== -1) {
        const line = data.subarray(start, nl);
        if (line.includes('"assistant"')) sumUsageLines(line.toString('utf8'), tokens, seenIds, meta);
        start = nl + 1;
      }
      // A trailing partial line is left for a later read (offset stays before it).
      newOffset += start;
      carry = start < data.length ? Buffer.from(data.subarray(start)) : null;
    }
`;

const source = readFileSync(file, "utf8");
if (source.includes(MARK)) {
  console.log("Already patched.");
} else {
  const eol = source.includes("\r\n") ? "\r\n" : "\n";
  const parts = source.split(BEFORE.replaceAll("\n", eol));
  if (parts.length !== 2) {
    console.error("claude-rpc's code has changed, so nothing was patched. It may be fixed already.");
    process.exit(1);
  }
  const next = `${file}.patched.mjs`;
  writeFileSync(next, parts.join(AFTER.replaceAll("\n", eol)));
  const check = spawnSync(process.execPath, ["--check", next], { encoding: "utf8" });
  if (check.status !== 0) {
    console.error(check.stderr);
    process.exit(1);
  }
  copyFileSync(file, `${file}.before-configy`);
  renameSync(next, file);
  console.log(`Patched ${file}`);
}
