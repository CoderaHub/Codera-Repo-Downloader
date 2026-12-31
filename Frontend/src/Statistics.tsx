import { memo, useMemo, useState } from "react";
import { ChartColumn, CheckCheck, Files, FolderGit2, HardDrive, RotateCcw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { formatBytes } from "./format";
import { parseProjectIdentity, platformOptionText, type ProjectIdentity } from "./identity";
import { ProjectBadge } from "./ProjectBadge";
import "./Statistics.css";

type RecordRow = {
  job: { repo: string; hub?: { kind?: string; repo?: string } | null };
  time: number;
  state: string;
  result?: { bytes: number; count: number };
};

type Totals = { bytes: number; files: number; done: number; attempts: number };
type Ranking = keyof Totals | "name";
const empty = (): Totals => ({ bytes: 0, files: 0, done: 0, attempts: 0 });
const periods = [7, 30, 90, 0];
const dayMs = 86_400_000;
const safe = (n?: number) => n && Number.isSafeInteger(n) && n > 0 ? n : 0;

// Index local calendar days without assuming a 24-hour interval between midnights.
function localDay(unixSeconds: number) {
  const date = new Date(unixSeconds * 1000);
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / dayMs;
}

function summarize(
  rows: readonly RecordRow[],
  project: string,
  days: number,
  today: number,
) {
  const totals = empty();
  const projects = new Map<string, Totals & { name: string; identity: ProjectIdentity }>();
  const timeline = new Map<number, { bytes: number; done: number }>();
  const states = { done: 0, failed: 0, cancelled: 0, pending: 0 };
  let first = today;
  let last = today;
  for (const row of rows) {
    const identity = parseProjectIdentity(row.job.repo, row.job.hub);
    const key = identity.key;
    if (project && project !== key) continue;
    const day = localDay(row.time);
    if (days && !(day > today - days && day <= today)) continue;
    const current = projects.get(key) ?? { name: identity.displayName, identity, ...empty() };
    projects.set(key, current);
    current.attempts++;
    totals.attempts++;
    if (Number.isFinite(day)) {
      first = Math.min(first, day);
      last = Math.max(last, day);
    }
    if (row.state !== "done") {
      if (row.state === "failed") states.failed++;
      else if (row.state === "cancelled") states.cancelled++;
      else states.pending++;
      continue;
    }
    states.done++;
    const bytes = safe(row.result?.bytes);
    const files = safe(row.result?.count);
    for (const target of [totals, current]) {
      target.done++;
      target.bytes += bytes;
      target.files += files;
    }
    if (Number.isFinite(day)) {
      const point = timeline.get(day) ?? { done: 0, bytes: 0 };
      point.done++;
      point.bytes += bytes;
      timeline.set(day, point);
    }
  }
  first = days ? today - days + 1 : Math.min(first, today - 6);
  const span = last - first + 1;
  const step = span <= 31 ? 1 : span <= 180 ? 7 : Math.ceil(span / 24);
  const series = Array.from({ length: Math.ceil(span / step) }, (_, index) => {
    const start = first + index * step;
    return { start, end: Math.min(last, start + step - 1), done: 0, bytes: 0 };
  });
  for (const [day, point] of timeline) {
    const bin = series[Math.floor((day - first) / step)];
    bin.done += point.done;
    bin.bytes += point.bytes;
  }
  return { totals, states, projects: Array.from(projects.values()), series };
}

function Statistics({ rows }: { rows: readonly RecordRow[] }) {
  const { i18n } = useTranslation();
  const lang = i18n.language;
  const l = (en: string, ar: string, ru: string) => lang === "ar" ? ar : lang === "ru" ? ru : en;
  const [days, setDays] = useState(0);
  const [selected, setSelected] = useState("");
  const [metric, setMetric] = useState<"bytes" | "done">("bytes");
  const [rank, setRank] = useState<Ranking>("bytes");
  const [ascending, setAscending] = useState(false);
  const [limit, setLimit] = useState(8);
  const repos = useMemo(() => {
    const names = new Map<string, ProjectIdentity>();
    for (const { job } of rows) {
      const id = parseProjectIdentity(job.repo, job.hub);
      names.set(id.key, id);
    }
    return new Map([...names].sort(([, a], [, b]) =>
      a.displayName.localeCompare(b.displayName) || a.key.localeCompare(b.key)));
  }, [rows]);
  const project = repos.has(selected) ? selected : "";
  const today = localDay(Date.now() / 1000);
  const { totals, states, projects, series } = useMemo(
    () => summarize(rows, project, days, today),
    [rows, project, days, today],
  );
  const ranked = useMemo(() => [...projects].sort((a, b) => {
    const comparison = rank === "name" ? a.name.localeCompare(b.name) : a[rank] - b[rank];
    return comparison * (ascending ? 1 : -1) || a.name.localeCompare(b.name);
  }), [projects, rank, ascending]);
  const numbers = new Intl.NumberFormat(lang);
  const percent = new Intl.NumberFormat(lang, { style: "percent", maximumFractionDigits: 1 });
  const dates = new Intl.DateTimeFormat(lang, {
    day: "numeric", month: "short", year: "numeric", timeZone: "UTC",
  });
  const date = (day: number) => dates.format(day * dayMs);
  const size = (n: number) => formatBytes(n, lang);
  const clear = () => { setSelected(""); setDays(0); setLimit(8); };
  const reset = l("Reset filters", "إعادة ضبط الفلاتر", "Сбросить фильтры");
  const repository = l("Project", "المشروع", "Проект");
  const all = l("All projects", "كل المشاريع", "Все проекты");
  const completed = l("Completed", "مكتملة", "Завершено");
  const volume = l("File size", "حجم الملفات", "Объём файлов");
  const files = l("Files", "الملفات", "Файлы");
  const jobs = l("Jobs", "العمليات", "Задачи");
  const periodNames = [
    l("7 days", "٧ أيام", "7 дней"), l("30 days", "٣٠ يومًا", "30 дней"),
    l("90 days", "٩٠ يومًا", "90 дней"), l("All time", "كل الفترات", "Всё время"),
  ];
  const cards = [
    { icon: HardDrive, label: volume, value: size(totals.bytes) },
    { icon: Files, label: files, value: numbers.format(totals.files) },
    { icon: FolderGit2, label: l("Projects", "المشاريع", "Проекты"), value: numbers.format(projects.length) },
    { icon: CheckCheck, label: l("Completion", "نسبة الإنجاز", "Завершено"),
      value: totals.attempts ? percent.format(totals.done / totals.attempts) : "—" },
  ];
  const legend = [
    { label: completed, count: states.done, color: "#14b8a6" },
    { label: l("Failed", "فاشلة", "С ошибкой"), count: states.failed, color: "#f06479" },
    { label: l("Cancelled", "ملغاة", "Отменено"), count: states.cancelled, color: "#eca439" },
    { label: l("Unfinished", "غير مكتملة", "Не завершено"), count: states.pending, color: "#7596dd" },
  ];
  let offset = 0;
  const segments = legend.map(({ count, color }) => {
    const start = offset;
    offset += 100 * count / (totals.attempts || 1);
    return color + " " + start + "% " + offset + "%";
  });
  const max = Math.max(...series.map(point => point[metric]));
  const format = metric === "bytes" ? size : numbers.format;
  const columns: [Ranking, string][] = [
    ["name", repository], ["attempts", jobs], ["done", completed], ["files", files], ["bytes", volume],
  ];

  return (
    <div className="gra-insights">
      <div className="insight-filters">
        <select aria-label={repository} value={project}
          onChange={e => { setSelected(e.target.value); setLimit(8); }}>
          <option value="">{all}</option>
          {Array.from(repos, ([key, id]) => <option key={key} value={key}>{platformOptionText(id, l)}</option>)}
        </select>
        <div className="insight-switch" role="group" aria-label={l("Period", "الفترة", "Период")}>
          {periods.map((n, i) => <button key={n} aria-pressed={days === n}
            onClick={() => { setDays(n); setLimit(8); }}>{periodNames[i]}</button>)}
        </div>
        <button className="insight-reset" aria-label={reset} title={reset}
          disabled={!days && !project} onClick={clear}><RotateCcw size={16} /></button>
      </div>
      {!totals.attempts ? (
        <div className="insight-panel insight-empty">
          <ChartColumn size={38} />
          <h3>{rows.length
            ? l("No jobs match these filters", "لا توجد عمليات تطابق الفلاتر", "Нет задач по выбранным фильтрам")
            : l("No history yet", "لا توجد عمليات مسجلة بعد", "История пока пуста")}</h3>
          {rows.length ? <button onClick={clear}>{reset}</button> :
            <small>{l("Start a download to see statistics here.", "ابدأ تنزيلًا لعرض الإحصائيات هنا.", "Начните загрузку, чтобы увидеть статистику.")}</small>}
        </div>
      ) : (
        <>
          <div className="insight-cards" aria-live="polite">
            {cards.map(({ icon: Icon, label, value }) =>
              <div className="insight-panel insight-card" key={label}>
                <div><Icon size={17} /> {label}</div>
                <strong><bdi>{value}</bdi></strong>
              </div>)}
          </div>
          <div className="insight-charts">
            <div className="insight-panel">
              <div className="insight-heading">
                <h3>{l("Activity", "النشاط", "Активность")}</h3>
                <div className="insight-switch" role="group" aria-label={l("Measure", "المقياس", "Показатель")}>
                  {(["bytes", "done"] as const).map(key => (
                    <button key={key} aria-pressed={metric === key} onClick={() => setMetric(key)}>
                      {key === "bytes" ? volume : completed}
                    </button>
                  ))}
                </div>
              </div>
              <div className="insight-plot">
                <div className="insight-scale" aria-hidden="true">
                  <span>{max ? format(max) : ""}</span>
                  <span>{max > 1 ? format(Math.round(max / 2)) : ""}</span>
                  <span>{format(0)}</span>
                </div>
                <div className="insight-bars">
                  {series.map(({ start, end, bytes, done }, index) => {
                    const value = metric === "bytes" ? bytes : done;
                    const range = date(start) + (start === end ? "" : " – " + date(end));
                    const detail = numbers.format(done) + " " + completed + " · " + size(bytes);
                    return (
                      <div key={start} role="img" aria-label={range + ", " + detail} tabIndex={0}
                        className="insight-column" data-side={index < series.length / 2 ? "start" : "end"}>
                        <span style={{ height: value ? Math.max(2, 100 * value / max) + "%" : 0 }} />
                        <div className="insight-tip" aria-hidden="true">{range}<br />{detail}</div>
                      </div>
                    );
                  })}
                  <div className="insight-axis" aria-hidden="true">
                    <span>{date(series[0].start)}</span><span>{date(series.at(-1)!.end)}</span>
                  </div>
                </div>
              </div>
            </div>
            <div className="insight-panel">
              <h3>{l("Job status", "حالة العمليات", "Статус задач")}</h3>
              <div className="insight-status">
                <div className="insight-donut" style={{ background: "conic-gradient(" + segments.join(",") + ")" }}>
                  <div><strong>{numbers.format(totals.attempts)}</strong><small>{jobs}</small></div>
                </div>
                <div className="insight-legend">
                  {legend.map(({ label, count, color }) => (
                    <div key={label}>
                      <span style={{ backgroundColor: color }} />{label}
                      <b>{numbers.format(count)}</b>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </div>
          <div className="insight-panel">
            <div className="insight-heading">
              <h3>{l("Project breakdown", "تفاصيل المشاريع", "По проектам")}</h3>
              {project && <button onClick={() => setSelected("")}>{all}</button>}
            </div>
            <div className="insight-grid">
              <table>
                <thead><tr>{columns.map(([key, title]) =>
                  <th key={key} aria-sort={key !== rank ? "none" : ascending ? "ascending" : "descending"}>
                    <button onClick={() => {
                      setRank(key);
                      setAscending(key === rank ? !ascending : key === "name");
                    }}>{title} {rank === key && (ascending ? "↑" : "↓")}</button>
                  </th>)}</tr></thead>
                <tbody>{ranked.slice(0, limit).map(row => (
                  <tr key={row.identity.key}>
                    <td><button onClick={() => setSelected(row.identity.key)}
                      aria-label={l("Filter by ", "تصفية حسب ", "Выбрать ") + platformOptionText(row.identity, l)}>
                      <ProjectBadge identity={row.identity} l={l} compact />
                    </button></td>
                    <td>{numbers.format(row.attempts)}</td>
                    <td>{numbers.format(row.done)}</td>
                    <td>{numbers.format(row.files)}</td>
                    <td>
                      <bdi title={numbers.format(row.bytes) + " B"}>{size(row.bytes)}</bdi>
                      <div className="insight-track"><div style={{ width: 100 * row.bytes / (totals.bytes || 1) + "%" }} /></div>
                    </td>
                  </tr>
                ))}</tbody>
              </table>
            </div>
            {ranked.length > limit && <button className="insight-more" onClick={() => setLimit(limit + 20)}>
              {l("Show more", "عرض المزيد", "Показать ещё")} ({numbers.format(ranked.length - limit)})
            </button>}
          </div>
          <small className="insight-note">
            {l("Based on history, by local start date. File counts and sizes include completed jobs only, before compression. Repeated jobs count separately.",
              "تستند الإحصائيات إلى السجل حسب تاريخ البدء المحلي. عدد الملفات وحجمها قبل الضغط يخصّان العمليات المكتملة فقط. تُحتسب كل عملية مكررة على حدة.",
              "Данные истории по местной дате начала. Количество и объём файлов до сжатия учитываются только для завершённых задач. Повторы считаются отдельно.")}
          </small>
        </>
      )}
    </div>
  );
}

export default memo(Statistics);
