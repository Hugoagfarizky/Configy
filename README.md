<div align="center">
  <img src="logos/export/configy-logo.svg" alt="Configy logo" width="88" height="88" />
  <h1>Configy</h1>
  <p><strong>One Windows app for the settings of the tools I build. First up: Discord Rich Presence for Claude, Gemini and Antigravity.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-Core-BE123C?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/Tauri-v2-9F1239?style=flat-square&logo=tauri&logoColor=white" alt="Tauri v2" />
    <img src="https://img.shields.io/badge/React-19%20%2B%20TypeScript-6B0A24?style=flat-square&logo=react&logoColor=white" alt="React + TypeScript" />
    <img src="https://img.shields.io/badge/MCP-AI%20Agent%20Ready-FB7185?style=flat-square" alt="MCP ready" />
    <img src="https://img.shields.io/badge/License-MIT-FDA4AF?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## How it works

1. Open **Configy**. It lists the three presences and what each is doing: showing now, waiting for its turn, app closed, or off.
2. Switch a presence on or off, or select it to choose what its card shows.
3. Check the preview. Changes save by themselves and reach Discord within seconds, without a restart.

Discord shows one card at a time. The presences take turns, and the app you used last gets the card.

## Features

- **On/off that lasts.** A presence you switch off stays off after a restart.
- **Choose what the card shows**: title, project, model, cost, tokens, elapsed time and more.
- **Edit the text**, with `{variables}` for Claude's card.
- **Live preview** of the Discord card while you edit.
- **Clear problems.** Configy says when a presence isn't running or can't reach Discord, and opens its log.
- **Restore original** brings back the settings from before Configy touched them.
- **Safe edits.** Only the settings you change are written, and a broken config file is never overwritten.
- **MCP server**, so an AI agent can do all of this for you.

## What you can change

| Presence | Show or hide | Text and options |
| :--- | :--- | :--- |
| **Claude** | Project, cost, model, tool, file and code stats, tokens, prompts, rotating stats, elapsed time, GitHub button, custom button | Both lines for each status, the custom button, activity type |
| **Gemini** | Chat title, current activity, elapsed time, taking turns | Line 1 when the title is hidden, line 2, member list text, activity type |
| **Antigravity** | Conversation title, project, agent status, model, model icon, elapsed time, always working | Working and waiting text, activity type |

## Requirements

Windows 10 or 11, [Node.js](https://nodejs.org) 22.5+, and the presences themselves. Configy manages them but doesn't install them:

| Presence | Where Configy looks |
| :--- | :--- |
| Claude | the [`claude-rpc`](https://www.npmjs.com/package/claude-rpc) npm package, installed globally |
| Gemini | `~\.gemini-rpc\presence.js` |
| Antigravity | `~\.antigravity-rpc\presence.js` |

The Gemini and Antigravity scripts are my own and aren't in this repo. A presence that isn't there shows as "Not installed".

## MCP server for AI agents

`configy-mcp.exe` is a small Rust program installed next to the app. It speaks MCP over stdio and works even when the app is closed. Copy its config from **Settings → AI agents**, or write it yourself:

```json
{
  "mcpServers": {
    "configy": {
      "command": "C:\\path\\to\\Configy\\configy-mcp.exe"
    }
  }
}
```

In Claude Code:

```powershell
claude mcp add --scope user configy -- C:\path\to\Configy\configy-mcp.exe
```

| Tool | What it does |
| :--- | :--- |
| `list_presences` | Which are on, and what each is doing |
| `get_presence` | Every setting of one presence, with its value |
| `set_presence_enabled` | Turn one on or off |
| `update_presence` | Change what its card shows |
| `restart_presence` | Restart one that is stuck |
| `read_presence_log` | The last lines of its log |
| `restore_original_settings` | Back to the settings from before Configy |

## Architecture

```text
Configy/
├── src-tauri/src/
│   ├── presence/        # Status, on/off and settings of each presence
│   ├── config_file.rs   # Safe edits to config files other programs own
│   ├── mcp.rs           # MCP server over stdio
│   └── bin/             # configy-mcp entry point
├── src/
│   ├── tools/           # One folder per tool, listed in registry.ts
│   └── components/      # Shared controls and the logo
└── logos/               # Logo concepts and the final SVG
```

[AGENTS.md](AGENTS.md) is the guide for AI coding agents working on this repo.

## Development

```powershell
npm install
npm run dev            # the UI in a browser, with sample data
npm run tauri dev      # the desktop app with hot reload

npm run typecheck
npm test               # card template tests
cargo test             # config, settings and MCP tests

npm run tauri build    # Windows installer (target/release/bundle/nsis)
```

Needs Rust (stable) and Node.js 22.5+. `npm run icons` regenerates the app icons from the logo.

## Stack

Rust · Tauri v2 · React 19 + TypeScript · Tailwind CSS 4 · Vite 6 · lucide-react

## Family

Configy shares its stack and brand grammar with [Kairo](https://github.com/Hugoagfarizky/Kairo) (amber), [Vaulty](https://github.com/Hugoagfarizky/Vaulty) (violet), [Nexo](https://github.com/Hugoagfarizky/Nexo) (teal) and [Sendme](https://github.com/Hugoagfarizky/Sendme) (blue).

## License

[MIT](LICENSE) © 2026 Hugo Agfarizky
