import React, { useMemo, useRef, useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  Folder,
  FolderOpen,
  ChevronsDownUp,
  ChevronsUpDown,
} from "lucide-react";
import {
  buildFileTree,
  flattenVisibleTree,
  type TreeFolderNode,
} from "./fileTree";
import { summarize } from "./progress";
import { formatBytes, formatRate, formatDurationSeconds } from "./format";

export type TransferItem = {
  name: string;
  size: number;
  estimate: number;
  done: number;
  rate: number;
  etaRate: number;
  state: string;
  wait: number;
};

type Translate = (en: string, ar: string, ru: string) => string;

type Props = {
  jobId: string;
  jobName: string;
  engine: string;
  items: TransferItem[];
  paused: boolean;
  packing: boolean;
  lang: string;
  l: Translate;
  t: (ar: string, en: string) => string;
  unknownSize: string;
  estimatedSize: string;
  sourceDetail?: React.ReactNode;
};

const ROW_HEIGHT = 54;
const VIRTUAL_THRESHOLD = 60;
const OVERSCAN = 8;

function statePriority(state: string): number {
  switch (state) {
    case "downloading":
      return 0;
    case "checking":
      return 1;
    case "connecting":
      return 2;
    case "waiting":
      return 3;
    case "retry":
      return 4;
    default:
      return 5;
  }
}

function approxMark(estimated: boolean): string {
  return estimated ? "≈ " : "";
}

function formatTotalSize(
  total: number,
  unknown: boolean,
  estimated: boolean,
  lang: string,
  unknownSize: string,
): string {
  if (unknown) {
    return total > 0 && !estimated
      ? "≥ " + formatBytes(total, lang)
      : unknownSize;
  }
  return formatBytes(total, lang, { estimated });
}

function formatPercent(
  percent: number | null,
  estimated: boolean,
  l: Translate,
): string {
  if (percent === null) return l("Streaming", "نقل مستمر", "Поток");
  return approxMark(estimated) + percent.toFixed(1) + "%";
}

function etaLabel(
  n: ReturnType<typeof summarize>,
  stopped: boolean,
  packing: boolean,
  engine: string,
  l: Translate,
): string {
  if (packing) {
    return engine === "none"
      ? l("Saving files", "حفظ الملفات", "Сохранение")
      : l("Packing", "جارٍ الضغط", "Упаковка");
  }
  if (n.checking && n.remaining === 0) {
    return l("Verifying", "جارٍ التحقق", "Проверка");
  }
  if (stopped) return l("Paused", "متوقف مؤقتًا", "Пауза");
  if (n.unknown)
    return l("Unknown size", "الحجم غير معروف", "Размер неизвестен");
  if (n.remaining === 0 && !n.checking) return "00:00:00";
  return n.seconds === null
    ? l("Waiting for data", "بانتظار البيانات", "Ожидание данных")
    : "≈ " + formatDurationSeconds(n.seconds);
}

const FileRow = React.memo(function FileRow({
  name,
  displayName,
  depth,
  stateLabel,
  state,
  wait,
  done,
  total,
  unknown,
  estimated,
  percent,
  rate,
  paused,
  lang,
  unknownSize,
  streamingLabel,
  pinned = false,
}: {
  name: string;
  displayName: string;
  depth: number;
  stateLabel: string;
  state: string;
  wait: number;
  done: number;
  total: number;
  unknown: boolean;
  estimated: boolean;
  percent: number | null;
  rate: number;
  paused: boolean;
  lang: string;
  unknownSize: string;
  streamingLabel: string;
  pinned?: boolean;
}) {
  const pctText =
    percent === null
      ? streamingLabel
      : approxMark(estimated) + percent.toFixed(1) + "%";
  return (
    <div
      className={pinned ? "sample pinned-row" : "sample tree-row"}
      data-state={state}
      style={pinned ? undefined : { paddingInlineStart: `${10 + depth * 18}px` }}
    >
      <div className="line">
        <b dir="ltr" className="grow" title={name}>
          {displayName}
        </b>
        <small className="file-status" data-state={state}>
          {stateLabel}
          {!paused && state === "retry" && wait > 0 ? ` ${wait}s` : ""}
        </small>
      </div>
      <div className="tree-meta" dir="ltr">
        <span>
          {formatBytes(done, lang)} /{" "}
          {formatTotalSize(total, unknown, estimated, lang, unknownSize)}
        </span>
        <span>{pctText}</span>
        {state === "downloading" && !paused && rate > 0 && (
          <strong className="rate-pill">{formatRate(rate, lang)}</strong>
        )}
      </div>
      <progress
        aria-label={name}
        max={100}
        value={percent ?? undefined}
        aria-valuetext={pctText}
        className={estimated ? "forecast" : ""}
      />
    </div>
  );
});

const FolderRow = React.memo(function FolderRow({
  folder,
  isOpen,
  doneCount,
  totalCount,
  doneBytes,
  totalBytes,
  unknown,
  estimated,
  lang,
  unknownSize,
  onToggle,
}: {
  folder: TreeFolderNode;
  isOpen: boolean;
  doneCount: number;
  totalCount: number;
  doneBytes: number;
  totalBytes: number;
  unknown: boolean;
  estimated: boolean;
  lang: string;
  unknownSize: string;
  onToggle: (key: string) => void;
}) {
  return (
    <button
      type="button"
      className="tree-folder"
      aria-expanded={isOpen}
      style={{ paddingInlineStart: `${8 + folder.depth * 18}px` }}
      onClick={() => onToggle(folder.key)}
    >
      <span className="tree-chevron" aria-hidden>
        {isOpen ? <ChevronDown size={15} /> : <ChevronRight size={15} />}
      </span>
      <span className="tree-icon" aria-hidden>
        {isOpen ? <FolderOpen size={15} /> : <Folder size={15} />}
      </span>
      <bdi dir="ltr" className="tree-folder-name" title={folder.path}>
        {folder.name}
      </bdi>
      <span className="tree-count" dir="ltr">
        {doneCount}/{totalCount}
      </span>
      <small className="tree-bytes" dir="ltr">
        {formatBytes(doneBytes, lang)} /{" "}
        {formatTotalSize(totalBytes, unknown, estimated, lang, unknownSize)}
      </small>
    </button>
  );
});

export function TransferView({
  jobId,
  jobName,
  engine,
  items,
  paused,
  packing,
  lang,
  l,
  t,
  unknownSize,
  estimatedSize,
  sourceDetail,
}: Props) {
  const n = summarize(items);
  const doneCount = items.filter((v) => v.state === "done").length;

  const states: Record<string, string> = {
    paused: l("Paused", "متوقف مؤقتًا", "Пауза"),
    restored: l("Last reported", "آخر تقدم مسجل", "Последние данные"),
    waiting: l("Waiting for data", "بانتظار البيانات", "Ожидание данных"),
    queued: l("Queued", "بالانتظار", "В очереди"),
    connecting: l("Connecting", "جارٍ الاتصال", "Подключение"),
    retry: l("Retry in", "إعادة المحاولة بعد", "Повтор через"),
    checking: l("Verifying", "جارٍ التحقق", "Проверка"),
    done: l("Verified", "تم التحقق", "Проверено"),
    downloading: t("جارٍ التنزيل", "Downloading"),
    failed: l("Failed", "فشل", "Ошибка"),
  };

  // Static tree topology is memoized strictly on jobId + relative paths,
  // never rebuilt on incoming speed/progress samples.
  const namesSignature = items.map((v) => v.name).join("\n");
  const tree = useMemo(
    () =>
      items.length > 1
        ? buildFileTree(jobId, namesSignature.split("\n"))
        : null,
    [jobId, namesSignature],
  );

  const [openFolders, setOpenFolders] = useState<Set<string>>(() => {
    if (!tree || !tree.hasFolders) return new Set();
    return items.length <= 20 ? new Set(tree.topFolderKeys) : new Set();
  });

  const scrollRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);

  const toggleFolder = React.useCallback((key: string) => {
    setOpenFolders((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  }, []);

  const activeItems = useMemo(() => {
    if (items.length <= 1 || paused || packing) return [];
    return items
      .filter((v) =>
        ["downloading", "checking", "connecting", "waiting", "retry"].includes(
          v.state,
        ),
      )
      .sort((a, b) => statePriority(a.state) - statePriority(b.state));
  }, [items, paused, packing]);

  const visibleNodes = useMemo(
    () => (tree ? flattenVisibleTree(tree.nodes, openFolders) : []),
    [tree, openFolders],
  );

  const streamingLabel = l("Streaming", "نقل مستمر", "Поток");
  const isVirtualized = visibleNodes.length > VIRTUAL_THRESHOLD;
  const viewHeight = 360;
  const startIdx = isVirtualized
    ? Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN)
    : 0;
  const endIdx = isVirtualized
    ? Math.min(
        visibleNodes.length,
        Math.ceil((scrollTop + viewHeight) / ROW_HEIGHT) + OVERSCAN,
      )
    : visibleNodes.length;
  const renderedNodes = isVirtualized
    ? visibleNodes.slice(startIdx, endIdx)
    : visibleNodes;
  const topPad = isVirtualized ? startIdx * ROW_HEIGHT : 0;
  const bottomPad = isVirtualized
    ? Math.max(0, (visibleNodes.length - endIdx) * ROW_HEIGHT)
    : 0;

  const overallLabel = packing
    ? engine === "none"
      ? l("Saving files", "حفظ الملفات", "Сохранение")
      : l(
          "Packing and verifying",
          "ضغط الأرشيف وفحصه",
          "Упаковка и проверка",
        )
    : paused
      ? l("Paused", "متوقف مؤقتًا", "Пауза")
      : n.checking && n.remaining === 0
        ? l("Verifying", "جارٍ التحقق", "Проверка")
        : formatPercent(n.percent, n.estimated, l);

  return (
    <div className="metrics">
      <div className="stats">
        {[
          [
            l("Downloaded", "تم تنزيل", "Загружено"),
            formatBytes(n.done, lang),
          ],
          [
            l("Total size", "الحجم الكلي", "Размер"),
            formatTotalSize(n.total, n.unknown, n.estimated, lang, unknownSize),
          ],
          [
            l("Speed", "السرعة الحالية", "Скорость"),
            packing ? "—" : formatRate(n.rate, lang),
          ],
          [
            l(
              "Download time left",
              "وقت التنزيل المتبقي",
              "Осталось до загрузки",
            ),
            etaLabel(n, paused && !packing, packing, engine, l),
          ],
        ].map(([k, v]) => (
          <div key={k}>
            <small>{k}</small>
            <b dir="ltr">{v}</b>
          </div>
        ))}
      </div>

      <div className="line">
        <strong>{overallLabel}</strong>
        <progress
          aria-label={jobName}
          max={100}
          value={
            packing || (n.checking && n.remaining === 0)
              ? undefined
              : (n.percent ?? undefined)
          }
          aria-valuetext={overallLabel}
          className={n.estimated ? "forecast" : ""}
        />
        <span dir="ltr">
          {doneCount}/{items.length}
        </span>
      </div>

      <div className="transfer-detail">
        {sourceDetail}
        {n.estimated && <span>{estimatedSize}</span>}
        {n.remaining !== null && (
          <span>
            {l("Remaining", "المتبقي", "Осталось")}{" "}
            <bdi>
              {approxMark(n.estimated)}
              {formatBytes(n.remaining, lang)}
            </bdi>
          </span>
        )}
        {paused && <bdi>{formatPercent(n.percent, n.estimated, l)}</bdi>}
      </div>

      {items.length <= 1 ? (
        items.map((v) => {
          const file = summarize([v]);
          const effectiveState =
            paused && ["downloading", "retry", "connecting"].includes(v.state)
              ? "paused"
              : v.state;
          return (
            <FileRow
              key={jobId + "::" + v.name}
              name={v.name}
              displayName={v.name}
              depth={0}
              state={effectiveState}
              stateLabel={states[effectiveState] ?? effectiveState}
              wait={v.wait}
              done={v.done}
              total={file.total}
              unknown={file.unknown}
              estimated={file.estimated}
              percent={file.percent}
              rate={v.rate}
              paused={paused}
              lang={lang}
              unknownSize={unknownSize}
              streamingLabel={streamingLabel}
            />
          );
        })
      ) : (
        <>
          {activeItems.length > 0 && (
            <div
              className="active-files-pin"
              aria-label={l("Active files", "الملفات النشطة", "Активные файлы")}
            >
              <div className="active-files-header">
                <strong>
                  {l("Active now", "الجاري الآن", "Активные сейчас")}
                </strong>
                <span className="tab-count">{activeItems.length}</span>
              </div>
              <div className="active-files-list">
                {activeItems.map((v) => {
                  const file = summarize([v]);
                  return (
                    <FileRow
                      key={jobId + "::pin::" + v.name}
                      name={v.name}
                      displayName={v.name}
                      depth={0}
                      state={v.state}
                      stateLabel={states[v.state] ?? v.state}
                      wait={v.wait}
                      done={v.done}
                      total={file.total}
                      unknown={file.unknown}
                      estimated={file.estimated}
                      percent={file.percent}
                      rate={v.rate}
                      paused={paused}
                      lang={lang}
                      unknownSize={unknownSize}
                      streamingLabel={streamingLabel}
                      pinned
                    />
                  );
                })}
              </div>
            </div>
          )}

          {tree && (
            <div className="transfer-tree">
              {tree.hasFolders && (
                <div className="tree-toolbar">
                  <small>
                    {l("Files", "الملفات", "Файлы")} · {items.length}
                  </small>
                  <span className="grow" />
                  <button
                    type="button"
                    className="tree-action"
                    onClick={() => setOpenFolders(new Set(tree.folderKeys))}
                  >
                    <ChevronsUpDown size={14} />
                    {l("Expand All", "توسيع الكل", "Развернуть все")}
                  </button>
                  <button
                    type="button"
                    className="tree-action"
                    onClick={() => setOpenFolders(new Set())}
                  >
                    <ChevronsDownUp size={14} />
                    {l("Collapse All", "طي الكل", "Свернуть все")}
                  </button>
                </div>
              )}
              <div
                ref={scrollRef}
                className="transfer-tree-scroll"
                onScroll={
                  isVirtualized
                    ? (e) => setScrollTop(e.currentTarget.scrollTop)
                    : undefined
                }
              >
                {topPad > 0 && <div style={{ height: topPad }} aria-hidden />}
                {renderedNodes.map((node) => {
                  if (node.kind === "folder") {
                    let fDoneCount = 0;
                    let fDoneBytes = 0;
                    let fTotalBytes = 0;
                    let fUnknown = false;
                    let fEstimated = false;
                    for (const idx of node.fileIndices) {
                      const f = items[idx];
                      if (!f) continue;
                      if (f.state === "done") fDoneCount++;
                      fDoneBytes += f.done;
                      if (f.size > 0 && f.size >= f.done) {
                        fTotalBytes += f.size;
                      } else if (f.estimate && f.estimate > f.done) {
                        fTotalBytes += f.estimate;
                        fEstimated = true;
                      } else if (
                        f.size === 0 &&
                        f.done === 0 &&
                        f.state === "done"
                      ) {
                        fTotalBytes += 0;
                      } else {
                        fUnknown = true;
                        fTotalBytes += f.done;
                      }
                    }
                    return (
                      <FolderRow
                        key={node.key}
                        folder={node}
                        isOpen={openFolders.has(node.key)}
                        doneCount={fDoneCount}
                        totalCount={node.fileIndices.length}
                        doneBytes={fDoneBytes}
                        totalBytes={fTotalBytes}
                        unknown={fUnknown}
                        estimated={fEstimated}
                        lang={lang}
                        unknownSize={unknownSize}
                        onToggle={toggleFolder}
                      />
                    );
                  }

                  const v = items[node.index];
                  if (!v) return null;
                  const file = summarize([v]);
                  const effectiveState =
                    paused &&
                    ["downloading", "retry", "connecting"].includes(v.state)
                      ? "paused"
                      : v.state;
                  return (
                    <FileRow
                      key={node.key}
                      name={v.name}
                      displayName={node.baseName}
                      depth={node.depth}
                      state={effectiveState}
                      stateLabel={states[effectiveState] ?? effectiveState}
                      wait={v.wait}
                      done={v.done}
                      total={file.total}
                      unknown={file.unknown}
                      estimated={file.estimated}
                      percent={file.percent}
                      rate={v.rate}
                      paused={paused}
                      lang={lang}
                      unknownSize={unknownSize}
                      streamingLabel={streamingLabel}
                    />
                  );
                })}
                {bottomPad > 0 && (
                  <div style={{ height: bottomPad }} aria-hidden />
                )}
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
