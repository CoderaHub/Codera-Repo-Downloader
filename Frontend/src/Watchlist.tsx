import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Bell,
  Download,
  FolderOpen,
  GitCompare,
  Globe,
  Plus,
  RefreshCw,
  SlidersHorizontal,
  Star,
  Trash2,
} from "lucide-react";
import Papa from "papaparse";
import {
  defaults,
  enqueue,
  select,
  store,
  type Config,
  type Plan,
  type Row,
} from "./main";

type Props = {
  visible: boolean;
  language: string;
  rows: Row[];
  ready: boolean;
  refresh: () => void;
  edit: (repo: string, config: Config) => void;
};
type Period = "manual" | "default" | "daily" | "weekly" | "monthly";
type Website = {
  page: string;
  filter: string;
  destination: string;
  extractName: string;
  digest: string;
  previous: string;
  lastPath?: string;
  auto: boolean;
};
type Preferences = {
  period?: Period;
  checked?: number;
  retryAfter?: number;
  alerted?: string;
  muted?: boolean;
  ignored?: string[];
  keep?: number;
  favorite?: boolean;
  website?: Website;
};
type Book = Record<string, Preferences>;
type Summary = {
  latest?: string;
  available?: string[];
  body?: string;
  tags?: string[];
  queued?: number;
  error?: string;
};
type Changes = { total: number; commits: { sha: string; message: string }[] };
type SiteResult = { signature: string; label: string; path: string | null };
const storageKey = "archivist-watch-v2";

function loadBook(): Book {
  try {
    const data = JSON.parse(localStorage.getItem(storageKey) || "{}");
    return data && typeof data === "object" && !Array.isArray(data) ? data : {};
  } catch {
    return {};
  }
}

function nextCheck(prefs: Preferences, minutes: number) {
  const period = prefs.period ?? "default";
  if (period === "manual" || (period === "default" && !(minutes > 0)))
    return null;
  if (prefs.retryAfter) return prefs.retryAfter;
  if (!prefs.checked) return 0;
  const date = new Date(prefs.checked);
  if (period === "default") return prefs.checked + Math.max(5, minutes) * 60000;
  if (period === "monthly") {
    const day = date.getDate();
    date.setMonth(date.getMonth() + 1, 1);
    const end = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
    date.setDate(Math.min(day, end));
  } else date.setDate(date.getDate() + (period === "weekly" ? 7 : 1));
  return date.getTime();
}

function localReleases(repo: string, dir: string, rows: Row[]) {
  return rows
    .filter(
      (h) =>
        h.state === "done" &&
        h.job.repo.toLowerCase() === repo.toLowerCase() &&
        h.job.dir === dir,
    )
    .sort(
      (a, b) => b.job.r.date.localeCompare(a.job.r.date) || b.time - a.time,
    );
}

function retention(rows: Row[], keep: number) {
  if (!Number.isInteger(keep) || keep < 1) return [];
  const protectedTags = new Set(
    Array.from(new Set(rows.map((row) => row.job.r.tag))).slice(0, keep),
  );
  return rows.filter(
    (row) => !protectedTags.has(row.job.r.tag) && !!row.result?.path,
  );
}

// A checkmark is valid only for the exact set of paths and ids reviewed.
function reviewKey(rows: Row[]) {
  return JSON.stringify(
    rows.map((h) => [h.job.id, h.job.r.tag, h.result?.path]),
  );
}

function formatTime(time: number | null | undefined, lang: string) {
  return time
    ? new Date(time).toLocaleString(lang, {
        dateStyle: "medium",
        timeStyle: "short",
      })
    : "—";
}

function PreferredWebsite({
  add,
  l,
}: {
  add: (site: Website) => void;
  l: (en: string, ar: string, ru: string) => string;
}) {
  const [dir, setDir] = useState("");
  const [error, fail] = useState("");
  return (
    <details>
      <summary>
        <span className="check">
          <Globe size={16} />
          {l("Follow a public website", "متابعة موقع عام", "Следить за сайтом")}
        </span>
      </summary>
      <p>
        {l(
          "Use a direct HTTPS link with an ETag or Last-Modified header, or the first matching link on a static page. No query parameters. Maximum 2 GiB. Files are never run.",
          "أدخل رابط HTTPS مباشرًا يوفّر ETag أو Last-Modified، أو اختر أول رابط مطابق في صفحة ثابتة. دون معاملات بحث. الحد 2 غيغابايت. لا تُشغّل الملفات.",
          "Укажите прямую ссылку HTTPS с ETag или Last-Modified, либо первое совпадение на статической странице. Без параметров запроса. До 2 ГиБ. Файлы не запускаются.",
        )}
      </p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          const form = new FormData(e.currentTarget);
          const read = (key: string) => String(form.get(key) ?? "").trim();
          try {
            const url = new URL(read("page"));
            if (
              url.protocol !== "https:" ||
              url.search ||
              url.username ||
              url.password ||
              url.hash ||
              url.port ||
              !dir
            )
              throw new Error(
                l(
                  "Choose a folder and a public HTTPS address",
                  "اختر مجلدًا ورابط HTTPS عامًا",
                  "Выберите папку и публичный адрес HTTPS",
                ),
              );
            add({
              page: url.href,
              filter: read("filter"),
              extractName: read("extractName"),
              digest: read("digest"),
              destination: dir,
              previous: "",
              auto: false,
            });
            e.currentTarget.reset();
            setDir("");
            fail("");
          } catch (e) {
            fail(String(e));
          }
        }}
      >
        <div className="line">
          <label>
            {l(
              "Download or page URL",
              "رابط الملف أو الصفحة",
              "Файл или страница",
            )}
            <input
              name="page"
              dir="ltr"
              type="url"
              placeholder="https://example.org/downloads/"
              required
            />
          </label>
          <label>
            {l(
              "Link filter (regex)",
              "فلتر الرابط (تعبير نمطي)",
              "Фильтр ссылки (regex)",
            )}
            <input
              dir="ltr"
              name="filter"
              placeholder="windows-x64\.zip$"
              maxLength={512}
            />
          </label>
        </div>
        <div className="line">
          <label>
            {l(
              "Extract only this file (ZIP or tar.gz)",
              "استخراج هذا الملف فقط (ZIP أو tar.gz)",
              "Извлечь только этот файл (ZIP или tar.gz)",
            )}
            <input name="extractName" dir="ltr" placeholder="tool.exe" />
          </label>
          <label>
            {l(
              "Optional download SHA-256",
              "بصمة التنزيل الاختيارية SHA-256",
              "SHA-256 загрузки (необязательно)",
            )}
            <input name="digest" dir="ltr" pattern="[a-fA-F0-9]{64}" />
          </label>
        </div>
        <div className="line">
          <button
            type="button"
            onClick={() =>
              open({ directory: true })
                .then((p) => {
                  if (p) setDir(p);
                })
                .catch((e) => fail(String(e)))
            }
          >
            <FolderOpen size={15} />
            {l("Destination", "الوجهة", "Папка")}
          </button>
          <input
            className="grow"
            dir="ltr"
            name="folder"
            aria-label={l("Website destination", "مجلد الموقع", "Папка сайта")}
            value={dir}
            onChange={(e) => setDir(e.target.value)}
          />
          <button disabled={!dir}>
            <Plus size={15} />
            {l("Follow", "متابعة", "Подписаться")}
          </button>
        </div>
        {error && (
          <p role="alert" className="notice">
            {error}
          </p>
        )}
      </form>
    </details>
  );
}

function Changelog({
  repo,
  tags,
  local,
  l,
}: {
  repo: string;
  tags: string[];
  local?: string;
  l: (en: string, ar: string, ru: string) => string;
}) {
  const [base, from] = useState(local && local !== tags[0] ? local : tags[1]);
  const [head, to] = useState(tags[0]);
  const [data, update] = useState<Changes>();
  const [error, fail] = useState("");
  const [busy, wait] = useState(false);
  const options = Array.from(new Set([...tags, ...(local ? [local] : [])])).map(
    (t) => <option key={t}>{t}</option>,
  );
  return (
    <details>
      <summary>
        {l("Compare changes", "مقارنة التغييرات", "Сравнить изменения")}
      </summary>
      <div className="line">
        <label>
          {l("From", "من", "От")}
          <select
            dir="ltr"
            value={base}
            disabled={busy}
            onChange={(e) => {
              from(e.target.value);
              update(undefined);
              fail("");
            }}
          >
            {options}
          </select>
        </label>
        <label>
          {l("To", "إلى", "До")}
          <select
            dir="ltr"
            value={head}
            disabled={busy}
            onChange={(e) => {
              to(e.target.value);
              update(undefined);
              fail("");
            }}
          >
            {options}
          </select>
        </label>
        <button
          disabled={busy || !base || !head || base === head}
          onClick={async () => {
            wait(true);
            fail("");
            try {
              update(
                await invoke<Changes>("watch_compare", { repo, base, head }),
              );
            } catch (e) {
              fail(String(e));
            } finally {
              wait(false);
            }
          }}
        >
          <GitCompare size={16} />
          {l("Compare commits", "مقارنة التعديلات", "Сравнить коммиты")}
        </button>
      </div>
      {error && (
        <p role="alert" className="notice">
          {error}
        </p>
      )}
      {data && (
        <div dir="ltr" style={{ overflowY: "auto", maxHeight: 240 }}>
          <small>
            {data.commits.length} / {data.total}
          </small>
          {data.commits.map((c) => (
            <p key={c.sha}>
              <code>{c.sha.slice(0, 8)}</code> · {c.message}
            </p>
          ))}
        </div>
      )}
    </details>
  );
}

export function Watchlist(props: Props) {
  const { visible, language, rows, ready, refresh, edit } = props;
  const l = (en: string, ar: string, ru: string) =>
    language === "ar" ? ar : language === "ru" ? ru : en;
  const watched = store((s) => s.watched);
  const minutes = store((s) => s.cfg.watch);
  const queue = store((s) => s.queue);
  const [book, setBook] = useState(loadBook);
  const [results, saveResults] = useState<Record<string, Summary>>({});
  const [notice, note] = useState("");
  const [active, mark] = useState("");
  const [favorites, filter] = useState(false);
  const [removing, confirm] = useState("");
  useEffect(() => {
    if (!visible) confirm("");
  }, [visible]);
  const [search, searchFor] = useState("");
  const [repoInput, type] = useState("");
  const current = useRef(book),
    locked = useRef(false),
    latest = useRef(props);
  latest.current = props;

  function update(id: string, patch?: Preferences) {
    const copy = { ...current.current };
    if (patch) copy[id] = { ...copy[id], ...patch };
    else delete copy[id];
    try {
      localStorage.setItem(storageKey, JSON.stringify(copy));
    } catch (e) {
      note(String(e));
      return;
    }
    current.current = copy;
    setBook(copy);
  }
  function summary(id: string, data: Summary) {
    saveResults((old) => ({ ...old, [id]: data }));
  }

  const ids = React.useMemo(
    () => [
      ...Object.keys(watched),
      ...Object.keys(book).filter((id) => book[id].website),
    ],
    [watched, book],
  );
  const label = (id: string) => book[id]?.website?.page ?? id;
  function statuses() {
    const data = ids.map((id) => {
      const p = book[id],
        s = results[id];
      return {
        project: label(id),
        checked: p?.checked ? new Date(p.checked).toISOString() : "",
        archived:
          p?.website?.lastPath ??
          localReleases(id, watched[id]?.dir, rows)[0]?.job.r.tag ??
          "",
        latest: s?.latest ?? "",
        available: s?.available?.join(", ") ?? "",
        queued: s?.queued ?? 0,
        error: s?.error ?? "",
      };
    });
    const blob = new Blob(
      ["\ufeff", Papa.unparse(data, { escapeFormulae: true })],
      { type: "text/csv;charset=utf-8" },
    );
    const anchor = document.createElement("a");
    anchor.download = "Watchlist.csv";
    anchor.href = URL.createObjectURL(blob);
    anchor.click();
    setTimeout(() => URL.revokeObjectURL(anchor.href), 5000);
  }

  async function check(id: string, manualDownload = false, preloaded?: Plan) {
    const prefs = current.current[id] || {};
    const site = prefs.website;
    const config = store.getState().watched[id];
    if (!config && !site) return;
    mark(id);
    try {
      let data: Summary = {},
        alertKey = "";
      if (site) {
        const result = await invoke<SiteResult>("watch_website", {
          ...site,
          destination: manualDownload || site.auto ? site.destination : null,
        });
        if (!current.current[id]?.website) return;
        if (result.path)
          update(id, {
            website: {
              ...site,
              lastPath: result.path,
              previous: result.signature,
            },
          });
        data.latest = result.label;
        data.available =
          result.path || site.previous === result.signature
            ? []
            : [result.label];
        if (site.previous !== result.signature) alertKey = result.signature;
      } else {
        const plan =
          preloaded ??
          (await invoke<Plan>("analyze", { repo: id, dir: config.dir, latestOnly: config.profile < 2 }));
        if (store.getState().watched[id] !== config) return;
        const c = { ...defaults, ...config, skip: true };
        const local = localReleases(id, c.dir, latest.current.rows);
        // Apply the profile once, then compare only matching releases against
        // the destination's history. Metadata changes invalidate the old hit.
        const match = select(plan, { ...c, skip: false }, []);
        const eligible = match.releases.filter((r) =>
          r.files.some((f) => f.selected),
        );
        const queued = new Set(
          store
            .getState()
            .queue.filter(
              (j) =>
                j.repo.toLowerCase() === id.toLowerCase() && j.dir === c.dir,
            )
            .map((j) => j.r.tag),
        );
        const key = (f: Plan["releases"][number]["files"][number]) =>
          JSON.stringify([f.name, f.size, f.digest, f.url]);
        const downloaded = new Map<string, Set<string>>();
        for (const row of local) {
          const release = row.job.r;
          let files = downloaded.get(release.tag);
          if (!files) downloaded.set(release.tag, (files = new Set<string>()));
          for (const f of release.files) if (f.selected) files.add(key(f));
        }
        const pending = eligible
          .filter((r) => !prefs.ignored?.includes(r.tag))
          .slice(0, prefs.keep || undefined)
          .filter(
            (r) =>
              !queued.has(r.tag) &&
              (!local.length || r.date >= local[0].job.r.date),
          )
          .map((r) => ({
            ...r,
            files: r.files.map((f) => ({
              ...f,
              selected: f.selected && !downloaded.get(r.tag)?.has(key(f)),
            })),
          }))
          .filter((r) => r.files.some((f) => f.selected));
        data = {
          latest: eligible[0]?.tag,
          body: eligible[0]?.body?.slice(0, 24000),
          tags: plan.releases
            .filter((r) => r.tag !== "no-published-release")
            .map((r) => r.tag),
          available: pending.map((r) => r.tag),
        };
        if (pending.length) {
          alertKey = pending[0].tag + "@" + pending[0].date;
          if (manualDownload || config.auto) {
            enqueue(
              { ...match, releases: pending },
              c,
              latest.current.language === "ar",
            );
            data.queued = pending.length;
          }
        }
      }
      summary(id, data);
      update(id, { checked: Date.now(), retryAfter: undefined });
      if (
        alertKey &&
        alertKey !== prefs.alerted &&
        !prefs.muted &&
        !manualDownload
      ) {
        try {
          await invoke("watch_notify", {
            message:
              l("Update available", "يتوفر تحديث", "Есть обновление") +
              " · " +
              (site ? new URL(site.page).hostname : id) +
              " · " +
              (data.available?.[0] || data.latest),
          });
          update(id, { alerted: alertKey });
        } catch (e) {
          note(String(e));
        }
      }
    } catch (e) {
      const reset = /^quota-until:(\d+)$/.exec(String(e));
      if (reset) {
        const at = Number(reset[1]) * 1000;
        summary(id, { error: l("GitHub quota resets", "تتجدد حصة GitHub", "Сброс лимита GitHub") + " · " + new Date(at).toLocaleString(language) });
        update(id, { checked: Date.now(), retryAfter: at + 1000 });
        return;
      }
      summary(id, { error: String(e) });
      // An offline check must not postpone the next attempt for an entire month.
      const retry = Number(/retry after (\d+)s/i.exec(String(e))?.[1] ?? 0);
      update(id, {
        checked: Date.now(),
        retryAfter: Date.now() + Math.max(900, retry) * 1000,
      });
    }
  }

  async function run(list: string[], download = false) {
    if (locked.current || !latest.current.ready) return;
    locked.current = true;
    try {
      for (const id of list) await check(id, download);
    } finally {
      locked.current = false;
      mark("");
    }
  }
  const tick = useRef(() => {});
  tick.current = () => {
    if (!ready || locked.current) return;
    const due = ids.filter((id) => {
      const date = nextCheck(current.current[id] ?? {}, minutes);
      return date !== null && Date.now() >= date;
    });
    if (due.length) void run(due);
  };
  useEffect(() => {
    if (!ready || !ids.length) return;
    const timer = window.setInterval(() => tick.current(), 60000);
    const startup = window.setTimeout(() => tick.current(), 1200);
    return () => {
      window.clearInterval(timer);
      window.clearTimeout(startup);
    };
  }, [ready, ids.length, minutes]);

  async function trim(id: string, confirmed: Row[]) {
    if (
      locked.current ||
      !confirmed.length ||
      removing !== reviewKey(confirmed)
    )
      return;
    locked.current = true;
    mark(id);
    note("");
    try {
      const config = store.getState().watched[id];
      const rows = localReleases(
        id,
        config.dir,
        await invoke<Row[]>("history"),
      );
      const remove = retention(rows, current.current[id].keep ?? 0);
      if (reviewKey(confirmed) !== reviewKey(remove))
        throw new Error(
          l(
            "Refresh and review the changed list",
            "حدّث القائمة وراجع التغييرات",
            "Обновите список и проверьте изменения",
          ),
        );
      const retained = rows.filter((row) => !remove.includes(row));
      const protectedPaths = new Set(
        retained.map((r) => r.result?.path.toLowerCase()),
      );
      if (
        !retained.length ||
        remove.some((r) => protectedPaths.has(r.result?.path.toLowerCase()))
      ) {
        throw new Error(
          l(
            "Shared output path. Review the files in Library.",
            "مسار مشترك. راجع الملفات في المكتبة.",
            "Общий путь. Проверьте файлы в библиотеке.",
          ),
        );
      }
      for (const h of retained) await invoke("audit", { id: h.job.id });
      for (const h of remove) {
        if (
          store
            .getState()
            .queue.some((j) => j.repo.toLowerCase() === id.toLowerCase())
        )
          throw new Error(l("Queue is busy", "التحميل جارٍ", "Очередь занята"));
        await invoke("remove_record", { id: h.job.id, files: true });
      }
    } catch (e) {
      note(String(e));
    } finally {
      refresh();
      confirm("");
      mark("");
      locked.current = false;
    }
  }

  if (!visible) return null;
  const matches = ids
    .filter(
      (id) =>
        (!favorites || book[id]?.favorite) &&
        label(id).toLowerCase().includes(search.toLowerCase()),
    )
    .sort(
      (a, b) =>
        Number(!!book[b]?.favorite) - Number(!!book[a]?.favorite) ||
        label(a).localeCompare(label(b)),
    );
  return (
    <div className="watchlist">
      <section>
        <div className="line" style={{ alignItems: "center" }}>
          <strong>
            {l("Following", "قيد المتابعة", "Подписки")} · {ids.length}
          </strong>
          <span className="grow" />
          <button disabled={!ids.length || !!active} onClick={statuses}>
            <Download size={15} />
            CSV
          </button>
          <button
            className="primary"
            disabled={!ready || !!active || !ids.length}
            onClick={() => run(ids)}
          >
            <RefreshCw size={16} />
            {l("Check all", "فحص الكل", "Проверить все")}
          </button>
        </div>
        <p>
          {l(
            "Checks run while the app is open. Overdue checks run on launch. Each project uses its saved download options.",
            "يُجرى الفحص أثناء تشغيل التطبيق. تُستدرك الفحوص الفائتة عند فتحه. لكل مشروع خيارات التنزيل المحفوظة الخاصة به.",
            "Проверка работает при открытом приложении. Пропущенные проверки выполняются при запуске. Настройки загрузки сохраняются для каждого проекта.",
          )}
        </p>
        <form
          className="line"
          onSubmit={async (e) => {
            e.preventDefault();
            if (locked.current) return;
            locked.current = true;
            mark("+");
            note("");
            try {
              const config = { ...defaults, ...store.getState().cfg };
              const plan = await invoke<Plan>("analyze", {
                repo: repoInput.trim(),
                dir: config.dir,
                latestOnly: config.profile < 2,
              });
              const current = store.getState().watched;
              const existing = Object.keys(current).find(
                (key) => key.toLowerCase() === plan.repo.toLowerCase(),
              );
              if (!existing) {
                store.setState({
                  watched: { ...current, [plan.repo]: config },
                });
                await check(plan.repo, false, plan);
              } else
                note(
                  l(
                    "Already following",
                    "المشروع قيد المتابعة",
                    "Уже в списке",
                  ) +
                    " · " +
                    existing,
                );
              type("");
            } catch (e) {
              note(String(e));
            } finally {
              locked.current = false;
              mark("");
            }
          }}
        >
          <input
            dir="ltr"
            aria-label={l(
              "GitHub repository",
              "مستودع GitHub",
              "Репозиторий GitHub",
            )}
            placeholder="owner/repository"
            value={repoInput}
            onChange={(e) => type(e.target.value)}
          />
          <button disabled={!repoInput.trim() || !!active}>
            <Plus size={16} />
            {l(
              "Follow with current options",
              "متابعة بالخيارات الحالية",
              "Следить с текущими настройками",
            )}
          </button>
        </form>
        <PreferredWebsite
          l={l}
          add={(website) => update("web:" + crypto.randomUUID(), { website })}
        />
      </section>
      {!!ids.length && (
        <div className="line" style={{ alignItems: "center" }}>
          <input
            placeholder={l(
              "Filter projects",
              "بحث في المشاريع",
              "Поиск по проектам",
            )}
            value={search}
            onChange={(e) => searchFor(e.target.value)}
          />
          <button aria-pressed={favorites} onClick={() => filter(!favorites)}>
            <Star size={16} fill={favorites ? "var(--accent)" : "none"} />
            {l("Favorites", "المفضلة", "Избранное")}
          </button>
        </div>
      )}
      {notice && (
        <p role="alert" className="notice">
          {notice}
        </p>
      )}
      {!ids.length && (
        <article className="empty">
          <Bell size={28} />
          {l(
            "Follow a project here or use Watch after analyzing a repository.",
            "أضف مشروعًا هنا، أو اضغط متابعة بعد تحليل المستودع.",
            "Добавьте проект здесь или подпишитесь после анализа репозитория.",
          )}
        </article>
      )}
      {matches.map((id) => {
        const p = book[id] ?? {},
          site = p.website,
          config = watched[id],
          state = results[id];
        const local = site ? [] : localReleases(id, config.dir, rows);
        const remove = retention(local, p.keep ?? 0);
        const pending =
          state?.available?.filter((tag) => !p.ignored?.includes(tag)) ?? [];
        const due = nextCheck(p, minutes);
        const busy = active === id;
        const change = (patch: Preferences) => update(id, patch);
        const busyRepo = queue.some(
          (j) => j.repo.toLowerCase() === id.toLowerCase(),
        );
        const approval = reviewKey(remove);
        const fav = l("Favorite", "مفضلة", "Избранное");
        return (
          <article key={id}>
            <div className="line" style={{ alignItems: "center" }}>
              <button
                className="flat"
                aria-label={fav}
                aria-pressed={!!p.favorite}
                title={fav}
                onClick={() => change({ favorite: !p.favorite })}
              >
                <Star size={18} fill={p.favorite ? "var(--accent)" : "none"} />
              </button>
              <strong className="grow" dir="ltr">
                {label(id)}
              </strong>
              {busy ? (
                <em>{l("Checking…", "جارٍ الفحص…", "Проверка…")}</em>
              ) : (
                state &&
                !state.error && (
                  <em>
                    {state.queued
                      ? l(
                          "Added to queue",
                          "أضيف للطابور",
                          "Добавлено в очередь",
                        ) +
                        " · " +
                        state.queued
                      : pending.length
                        ? l("Available", "متاح", "Доступно") +
                          " · " +
                          pending.length
                        : l(
                            "No pending updates",
                            "لا تحديثات معلقة",
                            "Нет ожидающих обновлений",
                          )}
                  </em>
                )
              )}
              <button disabled={!ready || !!active} onClick={() => run([id])}>
                <RefreshCw size={15} />
                {l("Check now", "فحص الآن", "Проверить")}
              </button>
              <button
                disabled={!ready || !!active || busyRepo}
                onClick={() => run([id], true)}
              >
                <Download size={15} />
                {l(
                  "Download updates",
                  "تنزيل التحديثات",
                  "Загрузить обновления",
                )}
              </button>
            </div>
            <small dir="ltr">{site?.destination ?? config.dir}</small>
            <div className="grid3">
              <div>
                <p>{l("Archived", "المحفوظ", "В архиве")}</p>
                <strong dir="ltr">
                  {site?.lastPath ?? local[0]?.job.r.tag ?? "—"}
                </strong>
              </div>
              <div>
                <p>
                  {l(
                    "Latest match",
                    "أحدث إصدار مطابق",
                    "Последнее совпадение",
                  )}
                </p>
                <strong dir="ltr">{state?.latest ?? "—"}</strong>
              </div>
              <label>
                {l("Schedule", "الجدولة", "Расписание")}
                <select
                  value={p.period ?? "default"}
                  onChange={(e) =>
                    change({
                      period: e.target.value as Period,
                      retryAfter: undefined,
                    })
                  }
                >
                  <option value="default">
                    {l("Settings", "الإعدادات", "Настройки")} ·{" "}
                    {minutes > 0
                      ? Math.max(5, minutes) + " min"
                      : l("Off", "معطل", "Выкл.")}
                  </option>
                  <option value="manual">
                    {l("Manual", "يدوي", "Вручную")}
                  </option>
                  <option value="daily">
                    {l("Daily", "يومي", "Ежедневно")}
                  </option>
                  <option value="weekly">
                    {l("Weekly", "أسبوعي", "Еженедельно")}
                  </option>
                  <option value="monthly">
                    {l("Monthly", "شهري", "Ежемесячно")}
                  </option>
                </select>
              </label>
            </div>
            <small>
              {l("Last checked", "آخر فحص", "Проверено")} ·{" "}
              {formatTime(p.checked, language)}　
              {l("Next check", "الفحص القادم", "Следующая проверка")} ·{" "}
              {due === 0
                ? l("Soon", "قريبًا", "Скоро")
                : formatTime(due, language)}
            </small>
            {state?.error && (
              <p role="alert" className="notice">
                {state.error}
              </p>
            )}
            <div className="wrap">
              <label className="check">
                <input
                  type="checkbox"
                  checked={!p.muted}
                  disabled={busy}
                  onChange={(e) => change({ muted: !e.target.checked })}
                />
                {l(
                  "Windows notifications",
                  "إشعارات Windows",
                  "Уведомления Windows",
                )}
              </label>
              <label className="check">
                <input
                  type="checkbox"
                  checked={!!(site?.auto ?? config.auto)}
                  disabled={busy}
                  onChange={(e) => {
                    const auto = e.target.checked;
                    if (site) change({ website: { ...site, auto } });
                    else
                      store.setState({
                        watched: { ...watched, [id]: { ...config, auto } },
                      });
                  }}
                />
                {l("Auto-download", "تنزيل تلقائي", "Автозагрузка")}
              </label>
              {!site && (
                <button onClick={() => edit(id, config)}>
                  <SlidersHorizontal size={15} />
                  {l(
                    "Edit and re-watch",
                    "تعديل وإعادة المتابعة",
                    "Изменить подписку",
                  )}
                </button>
              )}
              <button
                disabled={!!active}
                onClick={() => {
                  const copy = { ...watched };
                  delete copy[id];
                  store.setState({ watched: copy });
                  update(id);
                  saveResults((old) => {
                    const next = { ...old };
                    delete next[id];
                    return next;
                  });
                }}
              >
                <Trash2 size={15} />
                {l("Unfollow", "إلغاء المتابعة", "Отписаться")}
              </button>
            </div>
            {!site && (
              <>
                {state?.body && (
                  <details>
                    <summary>
                      {l(
                        "Latest release notes",
                        "ملاحظات آخر إصدار",
                        "Описание последнего релиза",
                      )}
                    </summary>
                    <p
                      dir="auto"
                      style={{
                        whiteSpace: "pre-wrap",
                        maxHeight: 260,
                        overflowY: "auto",
                      }}
                    >
                      {state.body}
                    </p>
                  </details>
                )}
                {!!state?.tags?.length && state.tags.length > 1 && (
                  <Changelog
                    key={state.tags[0] + "-" + local[0]?.job.r.tag}
                    repo={id}
                    tags={state.tags}
                    local={local[0]?.job.r.tag}
                    l={l}
                  />
                )}
                <div className="line">
                  <label>
                    {l("Ignore a release", "تجاهل إصدار", "Игнорировать релиз")}
                    <select
                      value=""
                      disabled={busy || !state?.tags?.length}
                      onChange={(e) => {
                        if (e.target.value)
                          change({
                            ignored: [...(p.ignored ?? []), e.target.value],
                          });
                      }}
                    >
                      <option value="">
                        {state?.tags
                          ? l("Choose tag", "اختر وسمًا", "Выберите тег")
                          : l("Check first", "افحص أولًا", "Сначала проверьте")}
                      </option>
                      {state?.tags
                        ?.filter((tag) => !p.ignored?.includes(tag))
                        .map((tag) => (
                          <option key={tag}>{tag}</option>
                        ))}
                    </select>
                  </label>
                  <label>
                    {l(
                      "Keep latest releases · 0 for all",
                      "الاحتفاظ بآخر الإصدارات · صفر للكل",
                      "Хранить последние · 0 для всех",
                    )}
                    <input
                      type="number"
                      min={0}
                      max={10000}
                      disabled={busy}
                      value={p.keep ?? 0}
                      onChange={(e) => {
                        change({
                          keep: Math.min(
                            10000,
                            Math.max(0, Math.floor(Number(e.target.value))),
                          ),
                        });
                        confirm("");
                      }}
                    />
                  </label>
                </div>
                {!!p.ignored?.length && (
                  <div className="wrap">
                    {l("Ignored", "متجاهل", "Пропущено")}
                    {p.ignored.map((tag) => (
                      <button
                        key={tag}
                        disabled={busy}
                        onClick={() =>
                          change({
                            ignored: p.ignored?.filter((t) => t !== tag),
                          })
                        }
                      >
                        {tag} ×
                      </button>
                    ))}
                  </div>
                )}
                {remove.length > 0 && (
                  <details
                    onToggle={(e) => {
                      if (!e.currentTarget.open) confirm("");
                    }}
                  >
                    <summary>
                      {l(
                        "Review older downloads",
                        "مراجعة التنزيلات الأقدم",
                        "Проверить старые загрузки",
                      )}{" "}
                      · {remove.length}
                    </summary>
                    {remove.map((h) => (
                      <p dir="ltr" key={h.job.id}>
                        {h.job.r.tag} · {h.result?.path}
                      </p>
                    ))}
                    <p className="notice">
                      {l(
                        "Only listed downloads will be permanently deleted. Changed files are protected.",
                        "سيُحذف نهائيًا ما هو مدرج فقط. الملفات المعدلة محمية.",
                        "Удалятся только указанные загрузки. Изменённые файлы защищены.",
                      )}
                    </p>
                    <div className="line">
                      <label className="check">
                        <input
                          type="checkbox"
                          checked={removing === approval}
                          onChange={(e) =>
                            confirm(e.target.checked ? approval : "")
                          }
                        />
                        {l(
                          "I reviewed these paths",
                          "راجعت هذه المسارات",
                          "Пути проверены",
                        )}
                      </label>
                      <button
                        className="danger"
                        disabled={busyRepo || !!active || removing !== approval}
                        onClick={() => trim(id, remove)}
                      >
                        {l(
                          "Delete listed releases",
                          "حذف الإصدارات المدرجة",
                          "Удалить перечисленные релизы",
                        )}
                      </button>
                    </div>
                  </details>
                )}
              </>
            )}
          </article>
        );
      })}
    </div>
  );
}
