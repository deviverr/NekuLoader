import { Progress } from "../../components";
import { formatBytes } from "../../lib/formats";
import { useT } from "../../lib/i18n";
import type { InstallState } from "../../types";

/** Which component is being downloaded and how far it is. */
export function InstallProgress({ install }: { install: InstallState }) {
  const t = useT();
  const { progress } = install;
  const loaded = progress && progress.downloaded >= progress.total;
  return (
    <div className="setting-stack">
      <p className="muted" role="status">
        {t("Keep NekuLoader open until this ends.")}
      </p>
      <p className="muted">
        {!progress
          ? t("ui.43")
          : loaded
            ? t("Installing components: {0}", `${progress.file} · ${t("checking")}`)
            : t(
                "Installing components: {0}",
                t("{0} · {1} of {2}", progress.file, formatBytes(progress.downloaded), formatBytes(progress.total)),
              )}
      </p>
      <Progress label={t("Progress")} value={progress?.total ? (progress.downloaded / progress.total) * 100 : 0} />
    </div>
  );
}
