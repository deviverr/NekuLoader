import { useEffect, useRef, useState } from "react";
import * as api from "../../lib/api";
import { errorMessage } from "../../lib/formats";
import { useT } from "../../lib/i18n";
import type { AppUpdate } from "../../lib/update";
import type { AppSettings, CustomThemeColors, InstallState, ToolInfo } from "../../types";
import { AppearanceTab } from "./tabs/AppearanceTab";
import { ComponentsTab } from "./tabs/ComponentsTab";
import { GeneralTab } from "./tabs/GeneralTab";
import { ThemeEditorTab } from "./tabs/ThemeEditorTab";
import { AboutTab } from "./tabs/AboutTab";
import "./settings.css";

type Tab = "general" | "appearance" | "theme" | "components" | "about";

const TABS: Array<{ id: Tab; label: string }> = [
  { id: "general", label: "settings.general" },
  { id: "appearance", label: "settings.appearance" },
  { id: "theme", label: "settings.theme" },
  { id: "components", label: "settings.components" },
  { id: "about", label: "settings.about" },
];

export function SettingsView({
  settings,
  tools,
  customThemes,
  version,
  isWindows,
  activeDownloads,
  install,
  onInstall,
  update,
  onUpdate,
  onSettings,
  onTools,
  onCustomThemes,
  onRescan,
  toast,
}: {
  settings: AppSettings;
  tools: ToolInfo[];
  customThemes: CustomThemeColors[];
  version: string;
  isWindows: boolean;
  activeDownloads: number;
  install: InstallState;
  onInstall: () => void;
  update?: AppUpdate;
  onUpdate: (update?: AppUpdate) => void;
  onSettings: (value: AppSettings) => void;
  onTools: (value: ToolInfo[]) => void;
  onCustomThemes: (value: CustomThemeColors[]) => void;
  /** Re-runs the library scan after the music sources change. */
  onRescan: () => void;
  toast: (message: string, tone?: "success" | "error" | "info") => void;
}) {
  const t = useT();
  const [tab, setTab] = useState<Tab>(() => tools.some((tool) => tool.required && !tool.installed) ? "components" : "general");
  const [draft, setDraft] = useState(settings);
  const latest = useRef(settings);
  const timer = useRef<number>(undefined);

  useEffect(() => {
    // Edits that are not saved yet win over what an earlier save returned.
    if (timer.current !== undefined) return;
    latest.current = settings;
    setDraft(settings);
  }, [settings]);

  async function save() {
    window.clearTimeout(timer.current);
    timer.current = undefined;
    const sent = latest.current;
    try {
      const saved = await api.saveSettings(sent);
      // Something changed meanwhile: that change's own save reports back.
      if (latest.current === sent) onSettings(saved);
      return true;
    } catch (error) {
      toast(errorMessage(error), "error");
      return false;
    }
  }
  const saveLatest = useRef(save);
  saveLatest.current = save;

  // Closing the window right after a change must not lose it.
  useEffect(
    () => () => {
      if (timer.current !== undefined) void saveLatest.current();
    },
    [],
  );

  function change(patch: Partial<AppSettings>) {
    latest.current = { ...latest.current, ...patch };
    setDraft(latest.current);
  }

  /** Saves shortly after the last change, so that a slider writes once. */
  function edit(patch: Partial<AppSettings>) {
    change(patch);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => void saveLatest.current(), 350);
  }

  /** Saves at once, for changes the user should see immediately. */
  async function applyNow(patch: Partial<AppSettings>) {
    change(patch);
    return save();
  }

  return (
    <div className="view-stack">
      <div className="tabs" role="tablist">
        {TABS.map((entry) => (
          <button
            key={entry.id}
            type="button"
            role="tab"
            aria-selected={tab === entry.id}
            className={tab === entry.id ? "tab tab--active" : "tab"}
            onClick={() => setTab(entry.id)}
          >
            {t(entry.label)}
          </button>
        ))}
      </div>

      {tab === "general" && (
        <GeneralTab
          draft={draft}
          onEdit={edit}
          onApply={applyNow}
          onRescan={onRescan}
          isWindows={isWindows}
        />
      )}
      {tab === "appearance" && (
        <AppearanceTab
          draft={draft}
          onEdit={edit}
          onApply={applyNow}
          customThemes={customThemes}
        />
      )}
      {tab === "theme" && (
        <ThemeEditorTab
          draft={draft}
          customThemes={customThemes}
          onCustomThemes={onCustomThemes}
          onApply={applyNow}
          toast={toast}
        />
      )}
      {tab === "components" && (
        <ComponentsTab
          tools={tools}
          install={install}
          onInstall={onInstall}
          onTools={onTools}
          activeDownloads={activeDownloads}
          toast={toast}
        />
      )}
      {tab === "about" && <AboutTab version={version} update={update} onUpdate={onUpdate} />}

      {(tab === "general" || tab === "appearance") && (
        <p className="muted setting__note">{t("Changes are saved automatically.")}</p>
      )}
    </div>
  );
}
