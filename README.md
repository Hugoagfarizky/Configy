<p align="center">
  <img src="logos/export/configy-logo.svg" width="96" alt="Configy logo">
</p>

<h1 align="center">Configy</h1>

<p align="center">Settings for the tools I build, in one Windows app. First up: Discord Rich Presence.</p>

## What it does

Configy manages three Discord presences: **Claude**, **Gemini** and **Antigravity**.

- **Switch each one on or off.** Off stays off after a restart.
- **Choose what the card shows**: title, project, model, cost, tokens, elapsed time and more.
- **Edit the text**, with a live preview of the Discord card.
- **See what's going on**: which card is showing now, what's waiting, and why something failed.
- **Restore original** brings back the settings from before Configy touched them.

Discord shows one card at a time. The presences take turns, and the app you used last gets the card.

## Requirements

- Windows 10 or 11 and [Node.js](https://nodejs.org) 22.5 or newer
- The presences themselves. Configy changes their settings but doesn't install them:

| Presence | Where it lives |
|---|---|
| Claude | the [`claude-rpc`](https://www.npmjs.com/package/claude-rpc) npm package |
| Gemini | `~\.gemini-rpc\presence.js` |
| Antigravity | `~\.antigravity-rpc\presence.js` |

A presence that isn't there shows as "Not installed".

## Let an AI agent manage it

Configy comes with an MCP server, `configy-mcp.exe`, installed next to the app. Copy the config from **Settings → AI agents**, or write it yourself:

```json
{
  "mcpServers": {
    "configy": { "command": "D:\\Apps\\Configy\\configy-mcp.exe" }
  }
}
```

In Claude Code: `claude mcp add --scope user configy -- <path to configy-mcp.exe>`

| Tool | What it does |
|---|---|
| `list_presences` | Which are on, and what each is doing |
| `get_presence` | Every setting of one presence, with its value |
| `set_presence_enabled` | Turn one on or off |
| `update_presence` | Change what its card shows |
| `restart_presence` | Restart one that is stuck |
| `read_presence_log` | The last lines of its log |
| `restore_original_settings` | Back to the settings from before Configy |

The app doesn't have to be open. When it is, it shows an agent's changes by itself.

## Build

```powershell
npm install
npm run tauri dev     # run with hot reload
npm run tauri build   # installer in target/release/bundle/nsis
npm test              # card template tests
cargo test            # config and status tests
```

Built with Tauri 2 (Rust), React 19, TypeScript and Tailwind CSS 4. Part of the same family as Kairo, Vaulty, Nexo and Sendme.
