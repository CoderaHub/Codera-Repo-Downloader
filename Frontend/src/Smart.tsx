import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, RefreshCw, ShieldCheck, X } from "lucide-react";
import { formatBytes } from "./format";
import { displayReleaseTag } from "./naming";
import "./Smart.css";

export type Target = {
  repo: string;
  roots: string[];
  initial?: string;
  windows?: boolean;
};
type Item = {
  tag: string;
  name: string;
  size: number;
  path: string;
  source: boolean;
  pre: boolean;
  new: boolean;
  status: string;
};
type Plan = {
  first?:boolean;
  key: string;
  repo: string;
  lines: Item[];
  warnings: string[];
  free: number;
};
type Props = {
  target: Target;
  l: (en: string, ar: string, ru: string) => string;
  close: () => void;
  refresh: () => Promise<unknown>;
};
const actionable = (x: Item) => ["missing", "damaged"].includes(x.status);
const size = (n: number) => formatBytes(n, document.documentElement.lang || "en");
export function Smart({ target, l, close, refresh }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [win, onlyWindows] = useState(!!target.windows);
  const [root, setRoot] = useState(target.initial || target.roots[0] || "");
  const [repo, setRepo] = useState(target.repo);
  const [label, setLabel] = useState(target.repo.split("/")[1] || "");
  const [plan, set] = useState<Plan>();
  const [choices, choose] = useState<number[]>([]);
  const [busy, work] = useState(false),
    [error, fail] = useState(""),
    [message, say] = useState("");
  const [zip, pack] = useState(true),
    [merge, combine] = useState(true);
  const [filter, show] = useState("all"),
    [q, search] = useState("");
  const [step, progress] = useState(""),
    [confirm, ask] = useState(false);
  const state: Record<string, string> = {
    verified: l("Verified", "مطابق للبصمة", "Проверено"),
    local: l("Local check only", "تحقق محلي فقط", "Локальная проверка"),
    damaged: l("Repair copy", "إصلاح في نسخة", "Копия для ремонта"),
    missing: l("Missing", "ناقص", "Отсутствует"),
    review: l("Review", "راجع يدويًا", "Проверить"),
  };
  const reset = () => {
    set(undefined);
    choose([]);
    ask(false);
    fail("");
    say("");
    show("all");
    search("");
  };
  useEffect(() => {
    const el = dialog.current!;
    el.showModal();
    const end = listen<{ tag: string }>("smart-step", (e) =>
      progress(e.payload.tag),
    );
    return () => {
      void end.then((f) => f());
      el.close();
    };
  }, []);
  async function folder(path: string) {
    reset();
    setRoot(path);
    const origin = await invoke<string | null>("smart_origin", { root: path });
    if (origin) {
      setRepo(origin);
      const folderName = path
        .split(/[\\/│]/)
        .pop()
        ?.trim();
      const projectName = origin.split("/")[1];
      setLabel(
        folderName?.toLowerCase() === projectName.toLowerCase()
          ? folderName
          : projectName,
      );
    }
  }
  useEffect(() => {
    if (target.initial) void folder(target.initial);
  }, []);
  async function run(fn: () => Promise<void>) {
    work(true);
    fail("");
    progress("");
    try {
      await fn();
    } catch (e) {
      fail(String(e));
    } finally {
      work(false);
      progress("");
    }
  }
  async function scan() {
    const next = await invoke<Plan>("smart_scan", {
      repo: repo.trim(),
      root: root.trim(),
    });
    set(next);
    choose(next.first ? next.lines.flatMap((x,i)=>x.source&&x.new&&x.status==="missing"?[i]:[]) : []);
    show("all");
    search("");
    ask(false);
    if (!label) setLabel(next.repo.split("/")[1]);
  }
  const lines = plan?.lines || [];
  const windows = (x: Item) =>
    x.source || (!x.pre && /windows-x64(-setup\.exe|\.zip)$/i.test(x.name));
  const scope = win ? lines.filter(windows) : lines;
  const remaining = scope.filter(actionable).length;
  const visible = lines
    .map((x, i) => ({ x, i }))
    .filter(
      ({ x }) =>
        (!win || windows(x)) &&
        (filter === "all" ||
          (filter === "new" && x.new) ||
          (filter === "missing" && !x.new && x.status === "missing") ||
          (filter === x.status && filter !== "missing") ||
          (filter === "changes" && actionable(x))) &&
        [x.tag, x.name, x.path]
          .join(" ")
          .toLowerCase()
          .includes(q.trim().toLowerCase()),
    );
  const ids = new Set(choices);
  const total = choices.reduce((n, i) => n + lines[i].size, 0);
  function select(predicate: (x: Item) => boolean) {
    choose(lines.flatMap((x, i) => (actionable(x) && predicate(x) ? [i] : [])));
  }
  async function apply() {
    if (!plan) return;
    fail("");
    say("");
    const outputs = await invoke<string[]>("smart_apply", {
      repo: plan.repo,
      root: root.trim(),
      key: plan.key,
      choices,
      zip,
      merge,
      label,
      ar: document.documentElement.lang === "ar",
    });
    say(
      l("Saved and checked", "تم الحفظ والفحص", "Сохранено и проверено") +
        " · " +
        outputs.length,
    );
    await scan();
  }
  const t = l("Update", "تحديث", "Обновить");
  return (
    <dialog
      ref={dialog}
      className="smart"
      onCancel={(e) => {
        e.preventDefault();
        if (!busy) close();
      }}
    >
      <div className="smart-head">
        <RefreshCw />
        <h2>
          {l(
            "Smart Archive Update",
            "التحديث الذكي للأرشيف",
            "Обновление архива",
          )}
        </h2>
        <button
          disabled={busy}
          aria-label={l("Close", "إغلاق", "Закрыть")}
          onClick={close}
        >
          <X />
        </button>
      </div>
      <p>
        {l(
          "Scan a project folder, including manual files. Originals are always preserved.",
          "افحص مجلد المشروع بما فيه الملفات المضافة يدويًا. نحافظ دائمًا على الملفات الأصلية.",
          "Проверка папки и ручных загрузок. Исходные файлы сохраняются.",
        )}
      </p>
      <fieldset className="smart-paths" disabled={busy || confirm}>
        <div className="smart-tools">
          <input
            id="smart-root"
            dir="ltr"
            aria-label={l("Project folder", "مجلد المشروع", "Папка проекта")}
            placeholder={l("Project folder", "مجلد المشروع", "Папка проекта")}
            value={root}
            list="smart-folders"
            onChange={(e) => {
              reset();
              setRoot(e.target.value);
            }}
          />
          <datalist id="smart-folders">
            {target.roots.map((x) => (
              <option key={x}>{x}</option>
            ))}
          </datalist>
          <button
            onClick={() =>
              run(async () => {
                const path = await open({ directory: true });
                if (path) await folder(path);
              })
            }
          >
            <FolderOpen />
            {l("Browse", "استعراض", "Обзор")}
          </button>
        </div>
        <div className="smart-tools">
          <input
            id="smart-repo"
            dir="ltr"
            aria-label="GitHub"
            placeholder="https://github.com/owner/repo"
            value={repo}
            onChange={(e) => {
              reset();
              setRepo(e.target.value);
              setLabel("");
            }}
          />
          <button
            id="smart-scan"
            className="primary"
            disabled={!root.trim() || !repo.trim()}
            onClick={() =>
              run(async () => {
                reset();
                await scan();
              })
            }
          >
            <ShieldCheck />
            {l("Scan and verify", "فحص وتحقق", "Проверить")}
          </button>
        </div>
      </fieldset>
      {busy && (
        <p role="status">
          <progress /> {l("Working…", "جارٍ التنفيذ…", "Обработка…")} {step}
        </p>
      )}
      {message && <p role="status">{message}</p>}
      {error && <p role="alert">{error}</p>}
      {plan && (
        <>
          <div className="smart-tools">
            <b id="smart-summary">
              {win
                ? "Windows x64 + Source"
                : l("All assets", "جميع الملفات", "Все файлы")}{" "}
              · {new Set(scope.map((x) => x.tag)).size}{" "}
              {l("releases", "إصدار", "версий")} · {remaining}{" "}
              {l("to download", "للتنزيل", "для загрузки")}
            </b>
            {win && (
              <button
                disabled={busy || confirm}
                onClick={() => {
                  onlyWindows(false);
                  choose([]);
                  show("all");
                  search("");
                }}
              >
                {l("Show all assets", "عرض كل الملفات", "Все файлы")}
              </button>
            )}
          </div>
          <div className="smart-stats">
            {Object.entries(state).map(([k, v]) => (
              <span key={k} data-count={k}>
                {v} <b>{scope.filter((x) => x.status === k).length}</b>
              </span>
            ))}
          </div>
          {plan.warnings.length > 0 && (
            <details>
              <summary>
                {l(
                  "Unreadable or skipped items",
                  "عناصر تعذّر فحصها",
                  "Пропущено",
                )}{" "}
                · {plan.warnings.length}
              </summary>
              {plan.warnings.map((x) => (
                <div key={x} dir="ltr">
                  {x}
                </div>
              ))}
            </details>
          )}
          {!confirm ? (
            <fieldset disabled={busy}>
              <div className="smart-tools">
                <select value={filter} onChange={(e) => show(e.target.value)}>
                  {Object.entries({
                    all: l("All", "الكل", "Все"),
                    changes: l("All changes", "كل التغييرات", "Все изменения"),
                    new: l("Missing releases", "إصدارات ناقصة", "Новые версии"),
                    ...state,
                    missing: l(
                      "Missing assets",
                      "ملفات ناقصة",
                      "Недостающие файлы",
                    ),
                  }).map(([k, v]) => (
                    <option key={k} value={k}>
                      {v}
                    </option>
                  ))}
                </select>
                <input
                  type="search"
                  placeholder={l(
                    "Filter tags and files",
                    "تصفية الإصدارات والملفات",
                    "Поиск версий и файлов",
                  )}
                  value={q}
                  onChange={(e) => search(e.target.value)}
                />
                <button
                  id="smart-visible"
                  onClick={() =>
                    choose(
                      visible.filter((v) => actionable(v.x)).map((v) => v.i),
                    )
                  }
                >
                  {l("Select visible", "تحديد المعروض", "Выбрать видимые")}
                </button>
                <button
                  id="smart-win"
                  onClick={() => {
                    onlyWindows(true);
                    show("all");
                    search("");
                    select(windows);
                  }}
                >
                  {l(
                    "Windows x64 + source",
                    "ويندوز x64 والمصدر",
                    "Windows x64 и исходники",
                  )}
                </button>
                <button onClick={() => choose([])}>
                  {l("Clear", "إلغاء التحديد", "Снять")}
                </button>
              </div>
              <div className="smart-list">
                {!visible.length && (
                  <div>
                    {l(
                      "No files match this filter.",
                      "لا توجد ملفات مطابقة لهذا الفلتر.",
                      "Нет файлов для этого фильтра.",
                    )}
                  </div>
                )}
                {visible.map(({ x, i }) => (
                  <label key={i} data-kind={x.status}>
                    <input
                      type="checkbox"
                      disabled={!actionable(x)}
                      checked={ids.has(i)}
                      onChange={(e) =>
                        choose(
                          e.target.checked
                            ? [...choices, i]
                            : choices.filter((n) => n !== i),
                        )
                      }
                    />
                    <b dir="ltr">
                      {displayReleaseTag(x.tag, l)}
                      {x.pre ? " · Pre" : ""}
                    </b>
                    <span dir="ltr">
                      {x.name}
                      <small>{x.path}</small>
                    </span>
                    <small>{x.size ? size(x.size) : "—"}</small>
                    <strong>{state[x.status]}</strong>
                  </label>
                ))}
              </div>
              <div className="smart-tools">
                <input
                  aria-label={l("Project name", "اسم المشروع", "Имя проекта")}
                  id="smart-label"
                  value={label}
                  onChange={(e) => setLabel(e.target.value)}
                />
                <label>
                  <input
                    type="checkbox"
                    checked={zip}
                    onChange={(e) => pack(e.target.checked)}
                  />{" "}
                  Zip
                </label>
                <label>
                  <input
                    type="checkbox"
                    checked={zip && merge}
                    disabled={!zip}
                    onChange={(e) => combine(e.target.checked)}
                  />
                  {l(
                    "Reuse valid ZIP and loose files",
                    "دمج الملفات السليمة من ZIP والمجلد",
                    "Добавить проверенные файлы из ZIP и папок",
                  )}
                </label>
              </div>
            </fieldset>
          ) : (
            <div className="smart-list">
              {choices.map((i) => (
                <div key={i} dir="ltr">
                  {displayReleaseTag(lines[i].tag, l)} · {lines[i].name} · {state[lines[i].status]}
                </div>
              ))}
            </div>
          )}
          <p>
            {l(
              "New sibling copies only. Extra files stay in the originals. Local checks do not prove publisher authenticity.",
              "الحفظ في نسخ جديدة بجوار الأصل. تبقى الملفات الإضافية في الأصل. الفحص المحلي لا يثبت هوية الناشر.",
              "Только новые копии рядом с оригиналом. Дополнительные файлы остаются в оригинале. Локальная проверка не подтверждает издателя.",
            )}
          </p>
          <div className="smart-tools smart-footer">
            <b>
              {choices.length} · {size(total)}
              {choices.some((i) => !lines[i].size) ? " + ?" : ""} ·{" "}
              {zip ? "Zip" : l("Folder", "مجلد", "Папка")}
            </b>
            {confirm && (
              <button disabled={busy} onClick={() => ask(false)}>
                {l("Back", "رجوع", "Назад")}
              </button>
            )}
            <button
              id="smart-apply"
              className="primary"
              disabled={busy || !choices.length}
              onClick={() => {
                if (!confirm) ask(true);
                else
                  void run(async () => {
                    try {
                      await apply();
                    } finally {
                      ask(false);
                      await refresh();
                    }
                  });
              }}
            >
              {confirm
                ? t
                : l(
                    "Preview changes",
                    "معاينة التغييرات",
                    "Просмотр изменений",
                  )}
            </button>
            {!import.meta.env.DEV && (
              <button
                id="smart-shortcut"
                disabled={busy || confirm}
                onClick={() =>
                  run(async () => {
                    await invoke("smart_shortcut", {
                      root: root.trim(),
                      repo: plan.repo,
                      windows: win,
                    });
                    say(
                      l(
                        "Shortcut created",
                        "تم إنشاء الاختصار",
                        "Ярлык создан",
                      ),
                    );
                  })
                }
              >
                {l(
                  "Create folder shortcut",
                  "إنشاء اختصار داخل المجلد",
                  "Создать ярлык в папке",
                )}
              </button>
            )}
          </div>
        </>
      )}
    </dialog>
  );
}
