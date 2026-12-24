import { useT } from "../../../lib/i18n";
import { AsciiArt } from "../../../ascii/AsciiArt";
import { wordmarkFrames } from "../../../ascii/frames/wordmark";
import { useState } from "react";
import { Notice, Panel, SectionHeading } from "../../../components";
import * as api from "../../../lib/api";
import { findUpdate, type AppUpdate } from "../../../lib/update";

export function AboutTab({
  version,
  update,
  onUpdate,
}: {
  version: string;
  update?: AppUpdate;
  onUpdate: (update?: AppUpdate) => void;
}) {
  const t = useT();
  const [checking, setChecking] = useState(false);
  const [note, setNote] = useState("");

  async function check() {
    setChecking(true);
    setNote("");
    try {
      const found = await findUpdate(version);
      onUpdate(found);
      if (!found) setNote("You have the latest version.");
    } catch {
      setNote("Could not check for updates.");
    } finally {
      setChecking(false);
    }
  }

  return (
    <div className="view-stack">
      <Panel>
        <AsciiArt
          frameSet={wordmarkFrames}
          className="ascii--hero"
          label={t("ui.3")}
        />
        <p className="muted about__version">
          {t("ui.4")} {version}
        </p>
        <p className="muted">{t("ui.5")} </p>
      </Panel>

      <Panel>
        <SectionHeading eyebrow={t("ui.6")} title={t("ui.7")} />
        <p className="muted setting__note">{t("ui.8")} </p>
        <div className="setting-actions">
          {update ? (
            <button type="button" className="button button--primary" onClick={() => void api.openLink(update.url)}>
              {t("Download NekuLoader {0}", update.version)}
            </button>
          ) : (
            <button type="button" className="button" disabled={checking} onClick={() => void check()}>
              {checking ? t("ui.48") : t("Check for updates")}
            </button>
          )}
          <button type="button" className="button" onClick={() => void api.openLink(api.releasesUrl)}>
            {t("ui.9")}
          </button>
        </div>
        {note && <Notice tone="info">{t(note)}</Notice>}
      </Panel>

      <Panel>
        <SectionHeading eyebrow={t("ui.10")} title={t("ui.11")} />
        <ul className="credits">
          <li>{t("ui.12")} </li>
          <li>{t("ui.13")} </li>
          <li>{t("ui.14")} </li>
          <li>{t("ui.15")} </li>
          <li>{t("ui.16")} </li>
        </ul>
      </Panel>
    </div>
  );
}
