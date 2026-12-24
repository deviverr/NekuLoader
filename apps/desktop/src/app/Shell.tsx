import type { ReactNode } from "react";
import { CatBar } from "./CatBar";
import { MenuBar, type Menu } from "./MenuBar";
import { Slides, type Slide } from "./Slides";
import { PixelSky } from "./PixelSky";
import type { AppSettings } from "../types";

interface ShellProps {
  menus: Menu[];
  slides: Slide[];
  slideIndex: number;
  onSlideIndex: (index: number) => void;
  settings: AppSettings;
  version: string;
  /** Drives the cat: running while anything is downloading, asleep otherwise. */
  downloading: boolean;
  /** Opens the queue; `unfinished` is shown next to it. */
  onQueue: () => void;
  queueLabel: string;
  unfinished: number;
  backgroundUrl?: string;
  /** The persistent player strip, mounted regardless of the active slide. */
  player?: ReactNode;
  /** Whichever overlay window is open, if any. */
  overlay?: ReactNode;
  children?: ReactNode;
}

export function Shell({
  menus,
  slides,
  slideIndex,
  onSlideIndex,
  settings,
  version,
  downloading,
  onQueue,
  queueLabel,
  unfinished,
  backgroundUrl,
  player,
  overlay,
  children,
}: ShellProps) {
  return (
    <div className={`app ${settings.reducedMotion ? "reduced-motion" : ""}`}>
      {backgroundUrl && (
        <div
          className="backdrop"
          aria-hidden="true"
          style={{ backgroundImage: `url("${backgroundUrl}")` }}
        />
      )}
      <PixelSky settings={settings} />

      <header className="topbar">
        <MenuBar menus={menus} />
        <button type="button" className="topbar__queue" onClick={onQueue}>
          {unfinished ? `${queueLabel} · ${unfinished}` : queueLabel}
        </button>
        <span className="topbar__mark">NEKULOADER</span>
        <span className="topbar__version">v{version}</span>
      </header>

      <main className="stage">
        <Slides slides={slides} index={slideIndex} onIndex={onSlideIndex} />
      </main>

      <footer className="player-dock">
        <CatBar running={downloading} />
        {player}
      </footer>

      {overlay}
      {children}
    </div>
  );
}
