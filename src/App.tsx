import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Settings, type LucideIcon } from "lucide-react";
import { BrandLogo } from "./components/BrandLogo";
import { applyThemeToPage, SettingsPage, type Theme } from "./SettingsPage";
import { TOOLS } from "./tools/registry";

const SETTINGS = "settings";

export default function App() {
  const [page, setPage] = useState(TOOLS[0].id);
  const [theme, setTheme] = useState<Theme>("system");

  useEffect(() => {
    invoke<{ theme: Theme }>("get_settings")
      .then((settings) => {
        setTheme(settings.theme);
        applyThemeToPage(settings.theme);
      })
      .catch(() => undefined);
  }, []);

  const tool = TOOLS.find((t) => t.id === page);

  return (
    <div className="h-full grid grid-cols-[188px_1fr]">
      <nav aria-label="Tools" className="flex flex-col gap-1 p-3 pt-4 border-r border-[var(--border-subtle)]">
        <div className="flex items-center gap-2.5 px-2 pb-4">
          <BrandLogo size={30} />
          <span className="text-[17px] font-semibold tracking-[-0.01em]">Configy</span>
        </div>
        {TOOLS.map((t) => (
          <NavItem key={t.id} icon={t.icon} label={t.name} active={page === t.id} onClick={() => setPage(t.id)} />
        ))}
        <div className="mt-auto">
          <NavItem icon={Settings} label="Settings" active={page === SETTINGS} onClick={() => setPage(SETTINGS)} />
        </div>
      </nav>
      <main className="min-h-0 min-w-0">{tool ? <tool.Page /> : <SettingsPage theme={theme} onTheme={setTheme} />}</main>
    </div>
  );
}

interface NavItemProps {
  icon: LucideIcon;
  label: string;
  active: boolean;
  onClick: () => void;
}

function NavItem({ icon: Icon, label, active, onClick }: NavItemProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-current={active ? "page" : undefined}
      className={`w-full h-9 px-2.5 rounded-xl flex items-center gap-2.5 text-sm font-medium text-left transition-colors ${
        active
          ? "bg-[var(--surface-tile)] text-[var(--text-primary)]"
          : "text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)]"
      }`}
    >
      <Icon size={17} strokeWidth={1.75} className="shrink-0" aria-hidden="true" />
      {label}
    </button>
  );
}
