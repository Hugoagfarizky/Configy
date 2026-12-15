import { mockIPC } from "@tauri-apps/api/mocks";
import { mergePatch, type Config, type Presence, type PresenceId } from "../tools/presence/model";

const presences: Presence[] = [
  { id: "claude", enabled: true, status: "showing", problem: null, data: null, revision: 0 },
  { id: "gemini", enabled: true, status: "waiting", problem: null, data: { title: "Panduan resep mingguan", work: "💬 Ngobrol" }, revision: 0 },
  { id: "antigravity", enabled: false, status: "off", problem: null, data: null, revision: 0 },
];

const configs: Record<PresenceId, Config> = {
  gemini: {},
  antigravity: { alwaysWorking: true },
  claude: {
    appName: "Claude Code",
    statusAssets: { working: "https://cdn.qualit.ly/clawd-working-building.gif" },
    presence: {
      largeImageText: "{modelPretty} · {allHours} on Claude",
      smallImageText: "{statusVerbose}",
      byStatus: {
        working: {
          details: "Working in {project}",
          state: "{todayCostFmt} · {currentToolPretty} · {currentFilePretty} · {toolElapsed} · {tokensLabel}",
          rotation: [],
        },
        idle: { details: "Idle in {project}", state: "{todayCostFmt} · {modelPretty} · {todayHours} today" },
      },
      buttons: [{ label: "Get claude-rpc →", url: "https://claude-rpc.com/get" }],
    },
  },
};

interface Args {
  id: PresenceId;
  enabled: boolean;
  patch: Config;
}

export function install(): void {
  mockIPC(async (command, payload) => {
    const args = payload as unknown as Args;
    const presence = presences.find((p) => p.id === args?.id);
    switch (command) {
      case "get_settings":
        return { theme: "system" };
      case "mcp_server":
        return "D:\\Apps\\Configy\\configy-mcp.exe";
      case "list_presences":
        return structuredClone(presences);
      case "get_config":
        return structuredClone(configs[args.id]);
      case "save_config":
        configs[args.id] = mergePatch(configs[args.id], args.patch);
        return null;
      case "set_enabled":
        await new Promise((done) => setTimeout(done, 600));
        if (presence) Object.assign(presence, { enabled: args.enabled, status: args.enabled ? "appClosed" : "off" });
        return null;
      case "read_log":
        return "[2026-01-01T00:00:00.000Z] Mulai (pid 1234).";
      default:
        return null;
    }
  });
}
