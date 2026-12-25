import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AsciiArt } from "./ascii/AsciiArt";
import { catSleepFrames } from "./ascii/frames/catRunner";
import { wordmarkFrames } from "./ascii/frames/wordmark";
import { Shell } from "./app/Shell";
import type { Menu } from "./app/MenuBar";
import { OverlayWindow } from "./app/OverlayWindow";
import type { Slide } from "./app/Slides";
import { DownloadView } from "./features/download/DownloadView";
import { QueueView } from "./features/queue/QueueView";
import { LibraryView } from "./features/library/LibraryView";
import { HistoryView } from "./features/history/HistoryView";
import { DevicesView } from "./features/devices/DevicesView";
import { SettingsView } from "./features/settings/SettingsView";
import { MiniPlayerBar } from "./features/player/MiniPlayerBar";
import { PlayerScreen } from "./features/player/PlayerScreen";
import { PlayerProvider } from "./features/player/PlayerProvider";
import * as api from "./lib/api";
import { errorMessage } from "./lib/formats";
import { playSound } from "./lib/sound";
import { ThemeProvider } from "./theme/ThemeProvider";
import { LanguageProvider, languageCode, systemLanguage, translate } from "./lib/i18n";
import { findUpdate, type AppUpdate } from "./lib/update";
import type {
  AppSettings,
  BootstrapResponse,
  CustomThemeColors,
  DownloadJob,
  HistoryEntry,
  InstallState,
  JobStatus,
  LibraryTrack,
  ToolInfo,
} from "./types";
import "./theme/themes/mono.css";
import "./theme/themes/cosmic.css";
import "./theme/themes/legacy.css";
import "./styles/base.css";
import "./styles/layout.css";
import "./styles/components.css";
import "./styles/ascii.css";
import "./styles/pixel.css";
import "@fontsource/pixelify-sans/400.css";
import "@fontsource/pixelify-sans/500.css";
import "@fontsource/pixelify-sans/600.css";

type Toast = { id: number; tone: "success" | "error" | "info"; message: string };
type Overlay = "queue" | "history" | "devices" | "settings" | null;

const ACTIVE_STATUSES: JobStatus[] = ["preparing", "downloading", "converting"];
/** Ring buffer size for the per-job terminal panel, mirroring the Rust cap. */
const MAX_LOG_LINES = 2_000;

export default function App() {
  const [boot, setBoot] = useState<BootstrapResponse>();
  const [bootError, setBootError] = useState("");
  const [slide, setSlide] = useState(0);
  const [overlay, setOverlay] = useState<Overlay>(null);

  const [settings, setSettings] = useState<AppSettings>();
  const [jobs, setJobs] = useState<DownloadJob[]>([]);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [tools, setTools] = useState<ToolInfo[]>([]);
  const [install, setInstall] = useState<InstallState>({ phase: "idle", message: "" });
  const [update, setUpdate] = useState<AppUpdate>();
  const [customThemes, setCustomThemes] = useState<CustomThemeColors[]>([]);
  const [logs, setLogs] = useState<Record<string, string[]>>({});

  const [tracks, setTracks] = useState<LibraryTrack[]>([]);
  const [scanning, setScanning] = useState(false);
  const [libraryRevision, setLibraryRevision] = useState(0);
  const scanSequence = useRef(0);
  const [scanError, setScanError] = useState("");

  const [toasts, setToasts] = useState<Toast[]>([]);
  const previousStatuses = useRef(new Map<string, JobStatus>());
  /** For event handlers, which must not re-subscribe on every settings change. */
  const currentSettings = useRef(settings);
  currentSettings.current = settings;

  const dismiss = useCallback(
    (id: number) => setToasts((current) => current.filter((item) => item.id !== id)),
    [],
  );

  const toast = useCallback((message: string, tone: Toast["tone"] = "info") => {
    const id = Date.now() + Math.random();
    setToasts((current) => [...current, { id, tone, message }]);
    window.setTimeout(() => dismiss(id), tone === "error" ? 15_000 : 3_800);
  }, [dismiss]);

  useEffect(() => {
    api
      .bootstrap()
      .then((result) => {
        const settings = result.firstRun
          ? { ...result.settings, language: systemLanguage() }
          : result.settings;
        if (result.firstRun) void api.saveSettings(settings).catch(() => undefined);
        setBoot(result);
        setSettings(settings);
        if (result.installing) setInstall({ phase: "installing", message: "" });
        setJobs(result.jobs);
        setHistory(result.history);
        setTools(result.tools);
        setCustomThemes(result.customThemes);
        result.jobs.forEach((job) => previousStatuses.current.set(job.id, job.status));
        if (result.legacyImported) {
          toast("Settings and history imported from NekuLoader 3.1.", "success");
        }
        if (result.jobs.some((job) => job.status === "paused" || job.status === "interrupted")) {
          toast("Some downloads are paused. Open Downloads to continue them.");
        }
        if (api.isTauri() && result.tools.some((tool) => tool.required && !tool.installed)) {
          // The Download screen underneath offers the installation.
          toast("Downloader components are missing.", "info");
        }
        if (result.settings.checkToolUpdates && api.isTauri()) {
          void api.refreshTools().then(setTools).catch(() => undefined);
          void findUpdate(result.version)
            .then((found) => {
              if (!found) return;
              setUpdate(found);
              toast(`NekuLoader ${found.version} is available: Settings → About.`);
            })
            .catch(() => undefined);
        }
      })
      .catch((error) => setBootError(errorMessage(error)));
  }, [toast]);

  useEffect(() => {
    let unsubscribe: (() => void) | undefined;
    let disposed = false;
    void api
      .onJobUpdate((job) => {
        const previous = previousStatuses.current.get(job.id);
        previousStatuses.current.set(job.id, job.status);
        setJobs((current) =>
          current.some((item) => item.id === job.id)
            ? current.map((item) => (item.id === job.id ? job : item))
            : [job, ...current],
        );
        const settings = currentSettings.current;
        if (previous === job.status || !settings) return;
        // A stopped or partly failed playlist has saved tracks as well.
        if (["completed", "paused", "cancelled", "failed"].includes(job.status)) {
          setLibraryRevision((revision) => revision + 1);
        }
        if (job.status === "downloading") {
          playSound("started", settings.soundEnabled, settings.soundVolume);
        }
        if (job.status === "completed") {
          playSound("complete", settings.soundEnabled, settings.soundVolume);
          const message = job.unavailableTracks
            ? `${job.title}: ${translate(settings.language, job.stage)}`
            : translate(settings.language, "Ready: {0}", job.title);
          toast(message, job.unavailableTracks ? "info" : "success");
          if (settings.trayNotifications) void api.notifyDownload(message).catch(() => undefined);
          setHistory((current) => [
            { id: Date.now(), job, createdAt: new Date().toISOString() },
            ...current,
          ]);
        }
        if (job.status === "failed") {
          playSound("failed", settings.soundEnabled, settings.soundVolume);
          const message = job.error
            ? translate(settings.language, job.error)
            : translate(settings.language, "{0} failed.", job.title);
          toast(message, "error");
          if (settings.trayNotifications) void api.notifyDownload(message).catch(() => undefined);
        }
      })
      .then((stop) => {
        if (disposed) stop();
        else unsubscribe = stop;
      }).catch(() => undefined);
    return () => { disposed = true; unsubscribe?.(); };
  }, [toast]);

  const installingHere = useRef(false);
  const installComponents = useCallback(async () => {
    installingHere.current = true;
    setInstall({ phase: "installing", message: "" });
    try {
      setTools(await api.installComponents());
      setInstall({ phase: "success", message: "ui.44" });
      toast("ui.45", "success");
    } catch (error) {
      setInstall({ phase: "error", message: errorMessage(error) });
      toast(errorMessage(error), "error");
    } finally {
      installingHere.current = false;
    }
  }, [toast]);

  const closeQuestion = useRef<string>(undefined);
  closeQuestion.current =
    install.phase === "installing" && settings
      ? translate(
          settings.language,
          "Components are still being installed. Close anyway and start again later?",
        )
      : undefined;
  useEffect(() => {
    let unsubscribe: (() => void) | undefined;
    let disposed = false;
    void api
      .confirmClose(() => closeQuestion.current)
      .then((stop) => {
        if (disposed) stop();
        else unsubscribe = stop;
      })
      .catch(() => undefined);
    return () => { disposed = true; unsubscribe?.(); };
  }, []);

  useEffect(() => {
    document.documentElement.lang = languageCode(settings?.language ?? systemLanguage());
  }, [settings?.language]);

  useEffect(() => {
    const stops: Array<() => void> = [];
    let disposed = false;
    const keep = (stop: () => void) => {
      if (disposed) stop();
      else stops.push(stop);
    };
    void api
      .onToolProgress((progress) =>
        setInstall((current) => (current.phase === "installing" ? { ...current, progress } : current)),
      )
      .then(keep)
      .catch(() => undefined);
    // Settles an installation that was started before the window was reloaded.
    void api
      .onToolsFinished((error) => {
        // The window that started it gets the result, with more detail, itself.
        if (installingHere.current) return;
        setInstall((current) =>
          current.phase !== "installing"
            ? current
            : error
              ? { phase: "error", message: error }
              : { phase: "success", message: "ui.44" },
        );
        void api.refreshTools().then(setTools).catch(() => undefined);
      })
      .then(keep)
      .catch(() => undefined);
    return () => {
      disposed = true;
      stops.forEach((stop) => stop());
    };
  }, []);

  useEffect(() => {
    let unsubscribe: (() => void) | undefined;
    let disposed = false;
    void api
      .onJobLog((jobId, lines) => {
        setLogs((current) => ({
          ...current,
          [jobId]: [...(current[jobId] ?? []), ...lines].slice(-MAX_LOG_LINES),
        }));
      })
      .then((stop) => {
        if (disposed) stop();
        else unsubscribe = stop;
      }).catch(() => undefined);
    return () => { disposed = true; unsubscribe?.(); };
  }, []);

  const scan = useCallback(async () => {
    const sequence = ++scanSequence.current;
    setScanning(true);
    setScanError("");
    try {
      const result = await api.scanLibrary();
      if (sequence === scanSequence.current) setTracks(result);
    } catch (error) {
      if (sequence === scanSequence.current) setScanError(errorMessage(error));
    } finally {
      if (sequence === scanSequence.current) setScanning(false);
    }
  }, []);

  useEffect(() => {
    if (settings) void scan();
  }, [scan, libraryRevision, settings?.outputDir, settings?.scanSystemMusic, settings?.scanEverything,
    // By content: every save returns a new array.
    settings?.musicFolders.join("\n")]);

  const activeCount = useMemo(
    () => jobs.filter((job) => ACTIVE_STATUSES.includes(job.status)).length,
    [jobs],
  );
  const queuedCount = useMemo(
    () => jobs.filter((job) => job.status === "queued").length,
    [jobs],
  );

  if (bootError) {
    return (
      <div className="splash">
        <AsciiArt frameSet={catSleepFrames} playing={false} label="Neku" />
        <h1>{translate(systemLanguage(), "NekuLoader could not start")}</h1>
        <p className="splash__error">{bootError}</p>
        <button type="button" className="button button--primary" onClick={() => location.reload()}>
          {translate(systemLanguage(), "Try again")}
        </button>
      </div>
    );
  }

  if (!boot || !settings) {
    return (
      <div className="splash">
        <AsciiArt frameSet={wordmarkFrames} className="ascii--reveal" label="NekuLoader" />
        <p className="muted">{translate(systemLanguage(), "Starting…")}</p>
      </div>
    );
  }

  const tr = (key: string) => translate(settings.language, key);
  const unfinished = jobs.filter((job) => !["completed", "cancelled"].includes(job.status)).length;
  const menus: Menu[] = [
    {
      label: tr("menu.file"),
      items: [
        { label: tr("menu.downloadFolder"), onSelect: () => void openOutputFolder() },
        { separator: true, label: "sep-1" },
        { label: tr("menu.rescan"), onSelect: () => void scan() },
      ],
    },
    {
      label: tr("menu.view"),
      items: [
        { label: tr("nav.download"), shortcut: "←→", checked: slide === 0, onSelect: () => setSlide(0) },
        { label: tr("nav.player"), checked: slide === 1, onSelect: () => setSlide(1) },
        { label: tr("nav.library"), checked: slide === 2, onSelect: () => setSlide(2) },
        { separator: true, label: "sep-2" },
        {
          label: queuedCount ? `${tr("menu.queue").replace("…", "")} (${queuedCount})…` : tr("menu.queue"),
          onSelect: () => setOverlay("queue"),
        },
        { label: tr("menu.history"), onSelect: () => setOverlay("history") },
      ],
    },
    {
      label: tr("menu.devices"),
      items: [{ label: tr("menu.transfer"), onSelect: () => setOverlay("devices") }],
    },
    {
      label: tr("menu.settings"),
      items: [{ label: tr("menu.preferences"), onSelect: () => setOverlay("settings") }],
    },
  ];

  async function openOutputFolder() {
    if (!settings) return;
    try {
      await api.openOutputFolder();
    } catch (error) {
      toast(errorMessage(error), "error");
    }
  }

  const slides: Slide[] = [
    {
      id: "download",
      label: tr("nav.download"),
      content: (
        <DownloadView
          settings={settings}
          toolsReady={!tools.some((tool) => tool.required && !tool.installed)}
          install={install}
          onInstall={() => void installComponents()}
          onSettings={setSettings}
          toast={toast}
          onQueued={(job, start) => {
            setJobs((current) => [job, ...current]);
            previousStatuses.current.set(job.id, job.status);
            playSound("queued", settings.soundEnabled, settings.soundVolume);
            const busy = install.phase === "installing" || activeCount >= settings.concurrentDownloads;
            toast(start && !busy ? "toast.started" : "toast.queued", "success");
            setOverlay("queue");
            if (start) {
              void api.startJob(job.id).catch((error) => toast(errorMessage(error), "error"));
            }
          }}
        />
      ),
    },
    { id: "player", label: tr("nav.player"), content: <PlayerScreen library={tracks} scanError={scanError} /> },
    {
      id: "library",
      label: tr("nav.library"),
      content: (
        <LibraryView
          tracks={tracks}
          scanning={scanning}
          error={scanError}
          onRescan={() => void scan()}
          onOpenPlayer={() => setSlide(1)}
        />
      ),
    },
  ];

  return (
    <LanguageProvider language={settings.language}>
    <ThemeProvider settings={settings} customThemes={customThemes}>
      <PlayerProvider initial={boot.playback} library={tracks}>
        <Shell
          menus={menus}
          slides={slides}
          slideIndex={slide}
          onSlideIndex={(index) => {
            if (index !== slide) playSound("select", settings.soundEnabled, settings.soundVolume);
            setSlide(index);
          }}
          settings={settings}
          version={boot.version}
          downloading={activeCount > 0}
          onQueue={() => setOverlay("queue")}
          queueLabel={tr("queue.title")}
          unfinished={unfinished}
          backgroundUrl={api.backgroundUrl(settings.backgroundImagePath)}
          player={<MiniPlayerBar onExpand={() => setSlide(1)} />}
          overlay={
            overlay && (
              <OverlayWindow
                title={tr(overlay === "queue" ? "queue.title" : overlay === "history" ? "ui.168" : overlay === "devices" ? "menu.devices" : "menu.settings")}
                wide={overlay === "settings" || overlay === "devices"}
                onClose={() => setOverlay(null)}
              >
                {overlay === "queue" && (
                  <QueueView
                    jobs={jobs}
                    logs={logs}
                    onRemoved={(id) => setJobs((current) => current.filter((job) => job.id !== id))}
                    toast={toast}
                  />
                )}
                {overlay === "history" && (
                  <HistoryView
                    history={history}
                    onClear={() =>
                      void api
                        .clearHistory()
                        .then(setHistory)
                        .catch((error) => toast(errorMessage(error), "error"))
                    }
                  />
                )}
                {overlay === "devices" && <DevicesView tracks={tracks} toast={toast} />}
                {overlay === "settings" && (
                  <SettingsView
                    settings={settings}
                    tools={tools}
                    customThemes={customThemes}
                    version={boot.version}
                    isWindows={boot.isWindows}
                    activeDownloads={activeCount}
                    install={install}
                    onInstall={() => void installComponents()}
                    update={update}
                    onUpdate={setUpdate}
                    onSettings={setSettings}
                    onTools={setTools}
                    onCustomThemes={setCustomThemes}
                    onRescan={() => void scan()}
                    toast={toast}
                  />
                )}
              </OverlayWindow>
            )
          }
        />

        <div className="toast-stack" aria-live="polite">
          {toasts.map((item) => (
            <div key={item.id} className={`toast toast--${item.tone}`}>
              <span aria-hidden="true">
                {item.tone === "success" ? "✓" : item.tone === "error" ? "✕" : "›"}
              </span>
              <span>{catMode(tr(item.message), settings.catMode && item.tone !== "error")}</span>
              <button type="button" className="toast__close" aria-label={tr("Close")} onClick={() => dismiss(item.id)}>
                ✕
              </button>
            </div>
          ))}
        </div>
      </PlayerProvider>
    </ThemeProvider>
    </LanguageProvider>
  );
}

/**
 * Legacy 3.1's `:3` easter egg — a settings toggle that softened status copy.
 * Applied to transient status text only, never to errors that must stay plain.
 */
function catMode(message: string, enabled: boolean): string {
  return enabled ? `${message} :3` : message;
}
