# AGENTS.md: Configy

Windows app (Tauri 2 + React 19) for the settings of the owner's own tools. Today that is Discord Rich Presence for Claude, Gemini and Antigravity. UI copy is English, sentence case.

## Layout

```
src-tauri/src/config_file.rs        safe edits to a JSON file another program owns
src-tauri/src/process.rs            running Node without a console, pid checks
src-tauri/src/presence/script.rs    Gemini and Antigravity (our scripts in ~/.gemini-rpc, ~/.antigravity-rpc)
src-tauri/src/presence/claude.rs    Claude (claude-rpc npm package; one patch, see Gotchas)
src-tauri/src/presence/options.rs   settings as a flat, checked list, for the MCP server
src-tauri/src/mcp.rs                MCP server over stdio (binary: src/bin/configy-mcp.rs)
src/tools/registry.ts               list of tools; a new tool is one folder and one entry
src/tools/presence/claudeTemplate.ts  hide/show parts of Claude's templates (pure, tested)
src/tools/presence/model.ts         defaults and card preview
src/dev/mock.ts                     stand-in backend for `npm run dev` in a browser
```

## How the presences work

- **Gemini, Antigravity:** `enabled: false` in config.json makes the script clear its card and exit, also when its sign-in task starts it. Other config changes are picked up live. `state.json` holds `showing`, `open`, `error` and the last `data`.
- **Claude:** on/off is `claude-rpc start` / `stop` (marker `~/.claude-rpc/stopped`). It reloads its config by itself.
- A presence that is off doesn't take part in the turn-taking; the scripts read each other's `enabled` and Claude's marker.
- `DEFAULTS` and the card builders in `model.ts` mirror the scripts. Change both together. A new setting goes in `Fields.tsx` and `options.rs`.
- The hide/show rules exist twice: `claudeTemplate.ts` (live preview) and `claude_template.rs` (MCP). `claudeTemplate.fixture.json` is tested against both.

## Gotchas

- The Claude desktop app is packaged, so it and anything it starts see a private copy of `%APPDATA%`. Configy saves Claude's config to the real file and to that copy when it exists. Start Configy from the Start menu or your own terminal when testing, not from an agent's shell.
- `configy-mcp` started by that app passes each call to a copy of itself started through WMI, outside the package (`relay` in `mcp.rs`). Nothing but JSON-RPC may go to its stdout.
- Claude's full templates are kept under `_configy` in its config; `presence` holds the filtered ones. A hidden rotation is written as `[]`, because a missing key brings back the package's default.
- `scripts/patch-claude-rpc.mjs` is the only change made to the claude-rpc package: without it, a live transcript over ~512 MB makes the daemon use gigabytes and miss Discord's replies. An npm update removes it, so run `npm run patch:claude-rpc` and restart Claude's presence again.
- Never write over a config that doesn't parse, and never drop keys Configy doesn't know.
- Rust is `stable-x86_64-pc-windows-gnu`. Tauri crates are pinned to Sendme's set and Cargo.lock pins `tauri-codegen` at 2.6.3. Don't run a bare `cargo update`.

## Brand

The rose folded C in `logos/export/configy-logo.svg`. `npm run icons` regenerates the icons, and `BrandLogo.tsx` uses the same markup. Only the preview card wears the logo gradient.
