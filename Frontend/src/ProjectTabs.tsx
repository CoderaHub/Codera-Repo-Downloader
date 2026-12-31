import React from "react";
import { GitBranch, Layers, Plus } from "lucide-react";
import { summarize, type Transfer } from "./progress";
import { formatBytes, formatRate } from "./format";
import { kindLabel, parseProjectIdentity, platformLabel } from "./identity";

type Translate = (en: string, ar: string, ru: string) => string;

export type BatchTabStatus =
  | "finalizing"
  | "error"
  | "paused"
  | "downloading"
  | "waiting"
  | "done";

export type BatchSummary = {
  summary: ReturnType<typeof summarize>;
  status: BatchTabStatus;
  pendingCount: number;
};

export type TabJobLike = {
  id: string;
  batch: string;
  repo: string;
  hub?: { kind?: string; repo?: string } | null;
  source_info?: { estimated: number };
  r: { files: { name: string; size: number; selected: boolean; source: boolean }[] };
};

export type TabRowLike = {
  job: TabJobLike;
  state: string;
  result?: { bytes: number };
};

export function summarizeBatch(
  batch: string,
  queue: readonly TabJobLike[],
  rows: readonly TabRowLike[],
  getTransfers: (job: TabJobLike, hint: number) => Transfer[],
  isPaused: boolean,
  held: readonly string[],
  finalizing: Record<string, boolean>,
  activeIds: readonly string[],
  sampleHintForBatch: (pending: readonly TabJobLike[]) => number,
): BatchSummary {
  const pending = queue.filter((j) => j.batch === batch);
  const pendingIds = new Set(pending.map((j) => j.id));
  // Keep completed (and failed/cancelled) sibling jobs even when moved to History or hidden.
  const finished = rows.filter(
    (h) => h.job.batch === batch && !pendingIds.has(h.job.id),
  );
  const hint = sampleHintForBatch(pending);
  const parts: Transfer[] = pending.flatMap((j) => getTransfers(j, hint));
  let hasError = false;

  for (const h of finished) {
    if (h.state === "done") {
      const sz = h.result?.bytes || 0;
      parts.push({ done: sz, size: sz, rate: 0, state: "done" });
    } else {
      if (h.state === "failed") hasError = true;
      const expected = h.job.r.files
        .filter((f) => f.selected)
        .reduce((acc, f) => acc + (f.size || 0), 0);
      parts.push({
        done: 0,
        size: expected,
        rate: 0,
        state: h.state,
      });
    }
  }

  const summary = summarize(parts);
  let status: BatchTabStatus = "waiting";
  if (pending.length === 0) {
    status = hasError ? "error" : "done";
  } else if (pending.some((j) => finalizing[j.id])) {
    status = "finalizing";
  } else if (hasError) {
    status = "error";
  } else if (isPaused || held.includes(batch)) {
    status = "paused";
  } else if (pending.some((j) => activeIds.includes(j.id))) {
    status = "downloading";
  } else {
    status = "waiting";
  }

  return { summary, status, pendingCount: pending.length };
}

type Props = {
  batches: string[];
  visibleTabs: string[];
  queue: readonly TabJobLike[];
  rows: readonly TabRowLike[];
  focus: string;
  tab: number;
  paused: boolean;
  held: readonly string[];
  finalizing: Record<string, boolean>;
  activeIds: readonly string[];
  lang: string;
  l: Translate;
  queueLabel: string;
  newDownloadLabel: string;
  getTransfers: (job: TabJobLike, hint: number) => Transfer[];
  sampleHintForBatch: (pending: readonly TabJobLike[]) => number;
  onSelectQueue: () => void;
  onSelectBatch: (batch: string) => void;
  onAdd: () => void;
};

export const ProjectTabs = React.memo(function ProjectTabs({
  batches,
  visibleTabs,
  queue,
  rows,
  focus,
  tab,
  paused,
  held,
  finalizing,
  activeIds,
  lang,
  l,
  queueLabel,
  newDownloadLabel,
  getTransfers,
  sampleHintForBatch,
  onSelectQueue,
  onSelectBatch,
  onAdd,
}: Props) {
  const statusLabels: Record<BatchTabStatus, string> = {
    finalizing: l("Finalizing", "إنهاء", "Заверш."),
    error: l("Error", "خطأ", "Ошибка"),
    paused: l("Paused", "متوقف", "Пауза"),
    downloading: l("Downloading", "تنزيل", "Загрузка"),
    waiting: l("Waiting", "انتظار", "Ожидание"),
    done: l("Done", "مكتمل", "Готово"),
  };

  return (
    <div className="tabs">
      <button
        className="queue-tab"
        aria-pressed={tab === 1 && !focus}
        onClick={onSelectQueue}
      >
        <Layers size={17} /> {queueLabel}{" "}
        <span className="tab-count">{batches.length}</span>
      </button>
      {visibleTabs.map((batch) => {
        const jobs = queue.filter((j) => j.batch === batch);
        const sampleJob =
          jobs[0] || rows.find((h) => h.job.batch === batch)?.job;
        if (!sampleJob) return null;

        const identity = parseProjectIdentity(sampleJob.repo, sampleJob.hub);
        const info = summarizeBatch(
          batch,
          queue,
          rows,
          getTransfers,
          paused,
          held,
          finalizing,
          activeIds,
          sampleHintForBatch,
        );
        const { summary, status } = info;
        const pctExact =
          summary.percent === null
            ? l("Unknown size", "الحجم غير معروف", "Размер неизвестен")
            : `${summary.estimated ? "≈ " : ""}${summary.percent.toFixed(1)}%`;
        const pillText =
          status === "finalizing" || status === "paused" || status === "error"
            ? statusLabels[status]
            : status === "done"
              ? "100%"
              : summary.percent === null
                ? "…"
                : `${summary.estimated ? "≈" : ""}${Math.floor(summary.percent)}%`;

        const tooltipParts = [
          `${platformLabel(identity.platform)} · ${kindLabel(identity.kind, l)}`,
          identity.displayName,
          statusLabels[status],
          pctExact,
          `${formatBytes(summary.done, lang)} / ${
            summary.unknown
              ? summary.total > 0
                ? "≥ " + formatBytes(summary.total, lang)
                : l("Unknown size", "الحجم غير معروف", "Размер неизвестен")
              : formatBytes(summary.total, lang, {
                  estimated: summary.estimated,
                })
          }`,
        ];
        if (status === "downloading" && summary.rate > 0) {
          tooltipParts.push(formatRate(summary.rate, lang));
        }
        const tooltip = tooltipParts.join(" · ");
        const indeterminate =
          summary.percent === null &&
          (status === "downloading" || status === "finalizing");

        return (
          <button
            key={batch}
            className="project-tab"
            data-project={batch}
            data-status={status}
            aria-pressed={focus === batch && tab === 1}
            title={tooltip}
            aria-label={tooltip}
            onClick={() => onSelectBatch(batch)}
          >
            <span className="platform-icon" aria-hidden>
              {identity.platform === "huggingface" ? (
                "🤗"
              ) : (
                <GitBranch size={14} />
              )}
            </span>
            <bdi dir="ltr" className="tab-name">
              {identity.displayName}
            </bdi>
            <span className="tab-progress" data-state={status}>
              {pillText}
            </span>
            <span className="tab-count">{jobs.length}</span>
            <span
              className={
                indeterminate ? "tab-bar indeterminate" : "tab-bar"
              }
              data-state={status}
              aria-hidden
            >
              <i
                style={
                  indeterminate
                    ? undefined
                    : {
                        width: `${
                          status === "done" ? 100 : (summary.percent ?? 0)
                        }%`,
                      }
                }
              />
            </span>
          </button>
        );
      })}
      <button
        className="add-project"
        title={newDownloadLabel}
        aria-label={newDownloadLabel}
        onClick={onAdd}
      >
        <Plus size={18} />
      </button>
    </div>
  );
});
