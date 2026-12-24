import { useState } from "react";
import {
  Empty,
  IconButton,
  Panel,
  Progress,
  SectionHeading,
  StatusChip,
} from "../../components";
import * as api from "../../lib/api";
import { errorMessage } from "../../lib/formats";
import { useT } from "../../lib/i18n";
import type { DownloadJob } from "../../types";
import "./queue.css";

const RUNNING = ["preparing", "downloading", "converting"];
/** Already started by the user; the app begins it as soon as it can. */
const isWaiting = (job: DownloadJob) =>
  job.status === "queued" && job.stage.startsWith("Waiting for");
const RESTARTABLE = ["queued", "paused", "interrupted", "failed", "cancelled"];

export function QueueView({
  jobs,
  logs,
  onRemoved,
  toast,
}: {
  jobs: DownloadJob[];
  logs: Record<string, string[]>;
  onRemoved: (jobId: string) => void;
  toast: (message: string, tone?: "success" | "error" | "info") => void;
}) {
  const t = useT();
  const active = jobs.filter((job) => RUNNING.includes(job.status));
  const waiting = jobs.filter((job) =>
    ["queued", "paused", "interrupted"].includes(job.status),
  );
  const startable = waiting.filter((job) => !isWaiting(job));
  const completed = jobs.filter((job) => job.status === "completed");
  const finished = jobs.filter((job) => ["completed", "cancelled"].includes(job.status));

  async function remove(jobId: string) {
    await api.removeJob(jobId);
    onRemoved(jobId);
  }

  /** One after another, so that the oldest starts first. */
  async function each(list: DownloadJob[], action: (jobId: string) => Promise<void>) {
    try {
      for (const job of list) await action(job.id);
    } catch (error) {
      toast(errorMessage(error), "error");
    }
  }

  return (
    <div className="view-stack">
      <div className="summary-strip">
        <Summary label={t("queue.active")} value={active.length} />
        <Summary label={t("queue.waiting")} value={waiting.length} />
        <Summary label={t("queue.completed")} value={completed.length} />
      </div>

      <Panel>
        <SectionHeading
          eyebrow={t("ui.176")}
          title={t("queue.title")}
          aside={<span className="muted">{t("ui.177")} </span>}
        />
        {(startable.length > 0 || finished.length > 0) && (
          <div className="setting-actions">
            {startable.length > 0 && (
              <button
                type="button"
                className="button button--primary"
                onClick={() => void each([...startable].reverse(), api.startJob)}
              >
                {t("Start all")}
              </button>
            )}
            {finished.length > 0 && (
              <button type="button" className="button" onClick={() => void each(finished, remove)}>
                {t("Clear finished")}
              </button>
            )}
          </div>
        )}
        {jobs.length === 0 ? (
          <Empty title={t("ui.178")} text={t("ui.179")} />
        ) : (
          <div className="job-list">
            {jobs.map((job) => (
              <JobRow key={job.id} job={job} log={logs[job.id]} onRemove={() => remove(job.id)} toast={toast} />
            ))}
          </div>
        )}
      </Panel>
    </div>
  );
}

function Summary({ label, value }: { label: string; value: number }) {
  return (
    <div className="summary">
      <small>{label}</small>
      <strong>{String(value).padStart(2, "0")}</strong>
    </div>
  );
}

function JobRow({
  job,
  log,
  onRemove,
  toast,
}: {
  job: DownloadJob;
  log?: string[];
  onRemove: () => Promise<void>;
  toast: (message: string, tone?: "success" | "error" | "info") => void;
}) {
  const t = useT();
  const [showLog, setShowLog] = useState(false);
  const running = RUNNING.includes(job.status);
  const partial =
    job.status === "completed" && (job.unavailableTracks ?? 0) > 0;
  const waiting = isWaiting(job);
  const restartable = (RESTARTABLE.includes(job.status) && !waiting) || partial;
  // Live lines win; the snapshot on the job hydrates a cold load.
  const lines = log ?? job.recentLog ?? [];

  const act = (action: () => Promise<void>) => () => {
    action().catch((error) => toast(errorMessage(error), "error"));
  };

  return (
    <article className={`job job--${job.status}`}>
      <div className="job__main">
        <div className="job__top">
          <div className="job__title">
            <h3>{job.title}</h3>
            <p className="muted">
              {job.artist || api.providerLabel(job.request.provider)} ·{" "}
              {job.request.format.toUpperCase()}
            </p>
          </div>
          <StatusChip status={job.status} />
        </div>

        <Progress label={job.title} value={job.progress} />

        <div className="job__meta">
          <span>{t(job.stage)}</span>
          <span>
            {job.speed}
            {job.speed && job.eta ? " · " : ""}
            {job.eta ? t("{0} left", job.eta) : ""}
          </span>
          <strong>{Math.round(job.progress)}%</strong>
        </div>

        {job.error && <p className="job__error">{t(job.error)}</p>}

        {lines.length > 0 && (
          <div className="job__log">
            <button
              type="button"
              className="job__log-toggle"
              aria-expanded={showLog}
              onClick={() => setShowLog((value) => !value)}
            >
              {showLog ? "▾" : "▸"} {t("Log (lines: {0})", lines.length)}
            </button>
            {showLog && (
              <>
                <pre className="terminal">{lines.join("\n")}</pre>
                <button
                  type="button"
                  className="button"
                  onClick={act(() => api.copyText(lines.join("\n")))}
                >
                  {t("ui.182")}{" "}
                </button>
              </>
            )}
          </div>
        )}
      </div>

      <div className="job__actions">
        {(running || waiting) && (
          <IconButton
            glyph="❚❚"
            label={t("ui.183")}
            onClick={act(() => api.pauseJob(job.id))}
          />
        )}
        {restartable && (
          <IconButton
            glyph="▶"
            label={partial ? t("ui.184") : t("ui.185")}
            accent
            onClick={act(() => api.startJob(job.id))}
          />
        )}
        {job.status === "completed" && (
          <IconButton
            glyph="⌂"
            label={t("Show in folder")}
            onClick={act(() => (job.outputPath ? api.reveal(job.outputPath) : api.openOutputFolder()))}
          />
        )}
        <IconButton
          glyph="✕"
          label={running ? t("ui.186") : t("Remove from list")}
          onClick={act(() => (running ? api.cancelJob(job.id) : onRemove()))}
        />
      </div>
    </article>
  );
}
