import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Search, Star, FolderOpen, Download, ChevronRight, ShieldCheck } from "lucide-react";
import type { Job, Config } from "./main";
import { formatBytes } from "./format";
import "./Platforms.css";

type L = (en: string, ar: string, ru: string) => string;
const types = ["models", "datasets", "spaces"] as const;
type Kind = (typeof types)[number];
export type RevisionMode = "full" | "short" | "ref_short";
export type LayoutMode = "project" | "owner_project" | "separate_revisions" | "legacy";
export type SelectionMode = "all" | "rules" | "manual";
type PlannedPath = {
  path: string;
  folder: string;
  layoutMode: LayoutMode;
  directTarget: boolean;
  collision: boolean;
  existingStatus: "none" | "same_project" | "different_project" | "unidentified";
  existingRepo?: string | null;
  existingRevision?: string | null;
  antiDupApplied?: boolean;
  cliAllowed: boolean;
  cliReason?: string | null;
};
export type HubSpec = {
  repo: string;
  kind: Kind;
  revision: string;
  account: string;
  cli: boolean;
  folder: string;
  import: boolean;
  include?: string;
  exclude?: string;
  revisionRef?: string;
  revisionMode?: RevisionMode;
  resolvedFolder?: string;
  layoutMode?: LayoutMode;
  directTarget?: boolean;
  selectionMode?: SelectionMode;
  resolvedRoot?: string;
};
type FileInfo = { name: string; digest: string; size: number; safe: boolean };
type Preview = { revision: string; files: FileInfo[]; free: number; license?: unknown; gated?: boolean | string };
type Hit = { id: string; likes: number; downloads: number };
type Bookmark = {
  spec: HubSpec;
  pin: string;
  latest?: string;
  error?: boolean;
  autoUpdate?: boolean;
  lastNotifiedSha?: string;
  lastAutoQueuedSha?: string;
  reviewRequired?: boolean;
};
const call = <T,>(action: string, request: object = {}) => invoke<T>("hub_api", { action, request });
const bytes = (n: number) => formatBytes(n, document.documentElement.lang || "en");
function home(kind: Kind, repo: string) {
  return "https://huggingface.co/" + (kind === "models" ? "" : kind + "/") + repo;
}
export function isHub(url: string) {
  return /^(?:https:\/\/)?huggingface\.co\//i.test(url.trim());
}
function parse(url: string, kind: Kind = "models") {
  let repo = url.trim(),
    revision = "",
    file = "";
  if (isHub(repo)) {
    const u = new URL(/^https:/i.test(repo) ? repo : "https://" + repo);
    const p = u.pathname.split("/").filter(Boolean).map(decodeURIComponent);
    kind = p[0] === "datasets" || p[0] === "spaces" ? (p.shift() as Kind) : "models";
    const at = p.length > 2 ? p.findIndex((v, i) => i > 0 && ["tree", "blob", "resolve"].includes(v)) : -1;
    if (at > 0) {
      revision = p[at + 1];
      file = p.slice(at + 2).join("/");
      p.splice(at);
    }
    repo = p.join("/");
  }
  if (!/^[\w.-]+(\/[\w.-]+)?$/.test(repo)) throw Error("Hugging Face · owner/repository");
  return { repo, kind, revision, file };
}
function makeJob(
  config: Config,
  h: HubSpec,
  files: FileInfo[],
  zip: boolean,
  id: string = crypto.randomUUID(),
): Job {
  return {
    ...config,
    id,
    batch: id,
    hub: h,
    repo: "hf/" + h.kind + "/" + h.repo,
    home: home(h.kind, h.repo),
    name: h.repo,
    branch: h.revision,
    engine: zip ? "zip" : "none",
    ar: false,
    r: {
      tag: h.revision,
      date: new Date().toISOString(),
      pre: false,
      latest: true,
      body: "",
      files: files.map(({ name, size, digest }) => ({
        name,
        size,
        digest,
        url: "",
        source: false,
        selected: true,
      })),
    },
  };
}
export async function migrate(config: Config) {
  const raw = localStorage.getItem("archivist.hub.v1");
  if (!raw || raw === "[]") return;
  type Legacy = {
    id: string;
    url: string;
    revision: string;
    dir: string;
    cli: boolean;
    include: string;
    exclude: string;
    time: number;
    result?: string;
    total: number;
    status: string;
  };
  const entries = (JSON.parse(raw) as Legacy[]).map((old) => {
    const { kind, repo } = parse(old.url);
    const job = makeJob(
      { ...config, dir: old.dir },
      {
        kind,
        repo,
        revision: old.revision,
        account: "",
        cli: old.cli,
        folder: "",
        import: false,
        include: old.include,
        exclude: old.exclude,
      },
      [],
      false,
      old.id,
    );
    return {
      job,
      state: ["done", "failed", "cancelled"].includes(old.status) ? old.status : "paused",
      path: old.status === "done" ? old.result || old.dir : old.dir,
      time: Math.floor(old.time / 1000),
      bytes: old.total,
    };
  });
  await invoke("migrate_hub", { entries });
}
function match(text: string, patterns = "") {
  return patterns
    .split(/[,;\n]/)
    .map((v) => v.trim())
    .filter(Boolean)
    .some((p) => {
      if (!/[*?]/.test(p)) return text.toLowerCase().includes(p.toLowerCase());
      const escaped = p
        .replace(/[.+^$(){}|[\]\\]/g, "\\$&")
        .replace(/\*/g, ".*")
        .replace(/\?/g, ".");
      return new RegExp("^" + escaped + "$", "i").test(text);
    });
}
export function HubAccounts({ l, account, select }: { l: L; account: string; select: (s: string) => void }) {
  const [users, setUsers] = useState<string[]>([]),
    [remember, save] = useState(false),
    [error, note] = useState(""),
    [busy, wait] = useState(false);
  const secret = useRef<HTMLInputElement>(null);
  useEffect(() => {
    call<string[]>("accounts")
      .then(setUsers)
      .catch((e) => note(String(e)));
  }, []);
  async function change(login: boolean) {
    wait(true);
    note("");
    try {
      const token = secret.current?.value.trim();
      if (secret.current) secret.current.value = "";
      const name = await call<string>(login ? "login" : "logout", login ? { token, remember } : { account });
      select(login ? name : "");
      setUsers(await call<string[]>("accounts"));
    } catch (e) {
      note(String(e));
    } finally {
      wait(false);
    }
  }
  return (
    <section>
      <h2>Hugging Face</h2>
      <div className="wrap controls">
        <select aria-label="Hugging Face" value={account} onChange={(e) => select(e.target.value)}>
          <option value="">{l("Public access", "وصول عام", "Публичный доступ")}</option>
          {users.map((n) => (
            <option key={n}>{n}</option>
          ))}
        </select>
        <button disabled={!account || busy} onClick={() => change(false)}>
          {l("Sign out", "خروج", "Выйти")}
        </button>
      </div>
      <div className="wrap controls">
        <input
          ref={secret}
          dir="ltr"
          type="password"
          autoComplete="off"
          placeholder={l("Read token", "رمز القراءة", "Токен чтения")}
        />
        <label className="check">
          <input type="checkbox" checked={remember} onChange={(e) => save(e.target.checked)} />
          {l("Remember on Windows", "تذكر على ويندوز", "Сохранить в Windows")}
        </label>
        <button disabled={busy} onClick={() => change(true)}>
          {l("Sign in", "تسجيل الدخول", "Войти")}
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
type Props = {
  validTime: boolean;
  l: L;
  visible: boolean;
  explore: boolean;
  config: Config;
  url: string;
  setUrl: (url: string) => void;
  completed: Job[];
  patch: (s: Partial<Config>) => void;
  submit: (j: Job) => boolean;
  account: string;
  accounts: () => void;
  previous?: Job;
  clear: () => void;
};
function stored<T>(key: string, fallback: T): T {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null") ?? fallback;
  } catch {
    return fallback;
  }
}
export function Hub({
  validTime,
  completed,
  l,
  visible,
  explore,
  config,
  url,
  setUrl,
  patch,
  submit,
  account,
  accounts,
  previous,
  clear,
}: Props) {
  const [kind, choose] = useState<Kind>("models"),
    [revision, rev] = useState("main"),
    [refs, branches] = useState<string[]>([]);
  const [query, search] = useState(""),
    [hits, results] = useState<Hit[]>([]),
    [page, tab] = useState(0);
  const [busy, wait] = useState(false),
    [error, note] = useState(""),
    [data, show] = useState<Preview>(),
    [card, read] = useState("");
  const [include, filter] = useState(""),
    [exclude, omit] = useState(""),
    [format, ext] = useState(""),
    [quant, variant] = useState(""),
    [min, minimum] = useState(""),
    [max, maximum] = useState("");
  const [folder, rename] = useState(""),
    [cli, useCli] = useState(false),
    [zip, compress] = useState(localStorage.hubZip === "1"),
    [importing, inspect] = useState(false);
  const [layoutMode, setLayoutMode] = useState<LayoutMode>(() => {
    const saved = localStorage.hubLayoutMode;
    return saved === "owner_project" || saved === "separate_revisions" || saved === "legacy"
      ? saved
      : "project";
  });
  const [directTarget, setDirectTarget] = useState(false);
  const [selectionMode, setSelectionMode] = useState<SelectionMode>("manual");
  const [revisionMode, setRevisionMode] = useState<RevisionMode>(() => {
    const saved = localStorage.hubRevisionMode;
    return saved === "short" || saved === "ref_short" ? saved : "full";
  });
  const [analyzedRef, setAnalyzedRef] = useState("");
  const [plannedPath, setPlannedPath] = useState<PlannedPath | null>(null);
  const [planError, setPlanError] = useState("");
  const [picked, pick] = useState(new Set<string>()),
    [path, enter] = useState(""),
    [limit, more] = useState(80);
  const [bookmarks, setMarks] = useState(() => stored<Bookmark[]>("codera.hub.watch", []));
  const [presets, save] = useState(() => stored<Record<string, string[]>>("codera.hub.filters", {})),
    [label, title] = useState("");
  const [interval, timer] = useState(Number(localStorage.hubInterval) || 0);
  const generation = useRef(0),
    checking = useRef(false);
  const names = [
    l("Models", "النماذج", "Модели"),
    l("Datasets", "البيانات", "Данные"),
    l("Spaces", "المساحات", "Пространства"),
  ];
  const dir = config.dir;
  useEffect(() => {
    generation.current++;
    show(undefined);
    read("");
    branches([]);
    note("");
    enter("");
    pick(new Set());
    wait(false);
    try {
      const p = parse(url, kind);
      choose(p.kind);
      rev(p.revision || previous?.branch || "main");
      filter(previous?.hub?.include || p.file || "");
    } catch {
      rev("main");
      filter("");
    }
    omit(previous?.hub?.exclude || "");
    ext("");
    variant("");
    minimum("");
    maximum("");
    rename(previous?.hub?.folder || "");
    if (previous?.hub?.revisionMode) setRevisionMode(previous.hub.revisionMode);
    if (previous?.hub?.layoutMode) setLayoutMode(previous.hub.layoutMode);
    if (previous?.hub?.directTarget !== undefined) setDirectTarget(previous.hub.directTarget);
    if (previous?.hub?.selectionMode) setSelectionMode(previous.hub.selectionMode);
    setAnalyzedRef("");
    setPlannedPath(null);
    setPlanError("");
    inspect(false);
    useCli(false);
    tab(0);
  }, [url, previous, account]);
  useEffect(() => {
    show(undefined);
    setPlannedPath(null);
    setPlanError("");
    generation.current++;
    wait(false);
    read("");
  }, [revision, dir]);
  useEffect(() => {
    if (!data || !dir) {
      setPlannedPath(null);
      setPlanError("");
      return;
    }
    let cancelled = false;
    setPlanError("");
    try {
      const p = parse(url, kind);
      void call<PlannedPath>("plan_path", {
        repo: p.repo,
        kind: p.kind,
        account,
        revision: data.revision,
        revisionRef: analyzedRef || revision,
        revisionMode,
        layoutMode,
        directTarget,
        cli: false,
        folder,
        import: importing,
        dir,
      })
        .then((res) => {
          if (!cancelled) {
            setPlannedPath(res);
            if (!res.cliAllowed) useCli(false);
          }
        })
        .catch((err) => {
          if (!cancelled) {
            setPlannedPath(null);
            setPlanError(String(err));
          }
        });
    } catch (err) {
      setPlannedPath(null);
      setPlanError(String(err));
    }
    return () => {
      cancelled = true;
    };
  }, [data, dir, folder, layoutMode, directTarget, revisionMode, importing, analyzedRef, url, kind, account]);
  useEffect(() => {
    localStorage.setItem("codera.hub.watch", JSON.stringify(bookmarks));
  }, [bookmarks]);
  async function refresh() {
    if (checking.current) return;
    checking.current = true;
    try {
      for (const b of bookmarks) {
        try {
          const latest = await call<string>("head", b.spec);
          const alreadyNotified = b.lastNotifiedSha === latest;
          setMarks((list) =>
            list.map((m) =>
              m === b
                ? {
                    ...b,
                    latest,
                    error: false,
                    lastNotifiedSha: latest !== b.pin ? latest : b.lastNotifiedSha,
                    reviewRequired:
                      latest !== b.pin && b.autoUpdate && b.lastAutoQueuedSha !== latest
                        ? true
                        : m.reviewRequired && latest !== b.pin,
                  }
                : m,
            ),
          );
          if (!alreadyNotified && latest !== b.pin && b.autoUpdate) {
            // Auto-update never silently overwrites conflicts or manual files;
            // it marks the bookmark for explicit review when changes are detected.
          }
        } catch {
          setMarks((list) => list.map((m) => (m === b ? { ...b, error: true } : m)));
        }
      }
    } finally {
      checking.current = false;
    }
  }
  useEffect(() => {
    setMarks((list) =>
      list.map((m) => {
        const j = completed.find(
          (j) => j.hub?.repo === m.spec.repo && j.hub.kind === m.spec.kind && j.branch === m.spec.revision,
        );
        return j?.hub && m.latest === j.hub.revision && m.pin !== m.latest ? { ...m, pin: j.hub.revision } : m;
      }),
    );
  }, [completed]);
  const refreshRef = useRef(refresh);
  refreshRef.current = refresh;
  useEffect(() => {
    if (interval > 0) {
      const id = setInterval(() => void refreshRef.current(), interval * 60000);
      return () => clearInterval(id);
    }
  }, [interval]);
  if (!visible) return null;
  if (data) {
    try {
      parse(url, kind);
    } catch {
      return null;
    }
  }
  function spec(): HubSpec {
    const p = parse(url, kind);
    return {
      repo: p.repo,
      kind: p.kind,
      account,
      revision,
      cli,
      folder,
      import: importing,
      revisionRef: analyzedRef || revision,
      revisionMode,
      resolvedFolder: plannedPath?.folder || "",
      layoutMode,
      directTarget,
      selectionMode,
      resolvedRoot: plannedPath?.path || "",
    };
  }
  function route(v: string) {
    clear();
    setUrl(v);
    tab(0);
  }
  async function perform(fn: () => Promise<() => void>) {
    const id = ++generation.current;
    wait(true);
    note("");
    try {
      const update = await fn();
      if (id === generation.current) update();
    } catch (e) {
      if (id === generation.current) note(String(e));
    } finally {
      if (id === generation.current) wait(false);
    }
  }
  function preview() {
    perform(async () => {
      const h = spec(),
        reqRef = revision,
        next = await call<Preview>("preview", { ...h, dir });
      return () => {
        setAnalyzedRef(reqRef);
        show(next);
        enter("");
        more(80);
        const old = new Set(previous?.r.files.map((f) => f.name));
        const selected = next.files.filter(
          (f) =>
            f.safe &&
            (old.size ? old.has(f.name) : !!include && match(f.name, include) && !match(f.name, exclude)),
        );
        pick(new Set(selected.map((f) => f.name)));
        if (old.size && old.size !== selected.length)
          note(
            l(
              "Some previous files are absent. Review selection.",
              "بعض الملفات السابقة غير موجودة. راجع الاختيار.",
              "Проверьте отсутствующие файлы.",
            ),
          );
        const at = generation.current;
        void call<string[]>("refs", h)
          .then((v) => {
            if (at === generation.current) branches(v);
          })
          .catch(() => {});
      };
    });
  }
  const files = data?.files || [],
    selected = files.filter((f) => picked.has(f.name)),
    total = selected.reduce((s, f) => s + f.size, 0);
  const visibleFiles = files.filter(
    (f) =>
      f.safe &&
      f.name.startsWith(path) &&
      (!include || match(f.name, include)) &&
      !match(f.name, exclude) &&
      f.name.toLowerCase().endsWith(format) &&
      (!quant || f.name.toUpperCase().includes(quant)) &&
      f.size >= Number(min) * 1048576 &&
      (!max || f.size <= Number(max) * 1048576),
  );
  const folders = new Set(
    visibleFiles
      .map((f) => f.name.slice(path.length))
      .filter((n) => n.includes("/"))
      .map((n) => n.split("/")[0] + "/"),
  );
  const quantizations = [
    ...new Set(files.flatMap((f) => f.name.toUpperCase().match(/I?Q[0-9][A-Z0-9_]*/g) || [])),
  ];
  const visibleNames = new Set(visibleFiles.map((f) => f.name));
  const outside = selected.filter((f) => !visibleNames.has(f.name)).length;
  const mark =
    data &&
    bookmarks.find((b) => b.spec.kind === kind && b.spec.repo === spec().repo && b.spec.revision === revision);
  const over = data && !importing && data.free < total * (zip ? 2 : 1);
  const validCli =
    !config.speed &&
    !folder &&
    !importing &&
    !directTarget &&
    layoutMode === "legacy" &&
    revisionMode === "full" &&
    (!plannedPath || plannedPath.cliAllowed) &&
    url.replace(/^https:\/\/huggingface\.co\/(datasets\/|spaces\/)?/, "").includes("/");
  const reset = () => {
    filter("");
    omit("");
    ext("");
    variant("");
    minimum("");
    maximum("");
    enter("");
    more(80);
  };
  function start() {
    if (!data || (!importing && !plannedPath)) return;
    const j = makeJob(
      config,
      {
        ...spec(),
        revision: data.revision,
        revisionRef: analyzedRef || revision,
        revisionMode,
        resolvedFolder: importing ? "" : plannedPath?.folder || "",
        layoutMode,
        directTarget: importing || directTarget,
        selectionMode,
        resolvedRoot: importing ? dir : plannedPath?.path || "",
        cli: cli && validCli && !!plannedPath?.cliAllowed,
      },
      selected,
      zip && !importing,
    );
    j.branch = analyzedRef || revision;
    if (submit(j)) show(undefined);
  }
  return (
    <div className="hub-pane">
      {explore && (
        <div className="platforms">
          {[...names, l("Watchlist", "المتابعة", "Наблюдение")].map((n, i) => (
            <button
              key={n}
              aria-pressed={i === 3 ? page === 1 : !page && types[i] === kind}
              onClick={() => {
                if (i === 3) tab(1);
                else {
                  choose(types[i]);
                  results([]);
                  route("");
                  show(undefined);
                }
              }}
            >
              {n}
            </button>
          ))}
        </div>
      )}
      {page && explore ? (
        <section>
          <div className="wrap controls">
            <button onClick={refresh}>{l("Check updates", "فحص التحديثات", "Проверить обновления")}</button>
            <select
              value={interval}
              onChange={(e) => {
                timer(+e.target.value);
                localStorage.hubInterval = e.target.value;
              }}
            >
              <option value="0">{l("Manual", "يدوي", "Вручную")}</option>
              {[15, 30, 60, 180].map((n) => (
                <option key={n} value={n}>
                  {n} {l("minutes", "دقيقة", "мин.")}
                </option>
              ))}
            </select>
          </div>
          {!bookmarks.length && (
            <p>
              {l(
                "Analyze a repository and select Watch.",
                "حلّل المستودع ثم اضغط متابعة.",
                "Проверьте репозиторий и нажмите «Следить».",
              )}
            </p>
          )}
          {bookmarks.map((b, i) => (
            <article key={i} className="wrap controls">
              <bdi>
                {b.spec.repo} · {b.spec.revision}
              </bdi>
              <em>
                {b.error
                  ? "⚠"
                  : !b.latest
                    ? "—"
                    : b.latest === b.pin
                      ? "✓"
                      : l("Update available", "تحديث متاح", "Есть обновление")}
              </em>
              <button
                onClick={() =>
                  route(home(b.spec.kind, b.spec.repo) + "/tree/" + encodeURIComponent(b.spec.revision))
                }
              >
                {l("Open", "فتح", "Открыть")}
              </button>
              <label className="check">
                <input
                  type="checkbox"
                  checked={!!b.autoUpdate}
                  onChange={(e) =>
                    setMarks(bookmarks.map((m) => (m === b ? { ...m, autoUpdate: e.target.checked } : m)))
                  }
                />
                {l("Auto-update (safe only)", "تحديث تلقائي (آمن فقط)", "Автообновление")}
              </label>
              {b.reviewRequired && (
                <em>{l("Review required", "يتطلب مراجعة", "Нужна проверка")}</em>
              )}
              <button onClick={() => setMarks(bookmarks.filter((m) => m !== b))}>
                {l("Unwatch", "إلغاء المتابعة", "Не следить")}
              </button>
            </article>
          ))}
        </section>
      ) : (
        <>
          <section>
            {explore && (
              <>
                <form
                  className="hub-line"
                  onSubmit={(e) => {
                    e.preventDefault();
                    perform(async () => {
                      const rows = await call<Hit[]>("search", {
                        repo: "search",
                        kind,
                        revision: "main",
                        query,
                        account,
                      });
                      return () => results(rows);
                    });
                  }}
                >
                  <input
                    aria-label={names[types.indexOf(kind)]}
                    placeholder={names[types.indexOf(kind)]}
                    value={query}
                    onChange={(e) => search(e.target.value)}
                  />
                  <button disabled={busy}>
                    <Search size={16} />
                    {l("Search", "بحث", "Поиск")}
                  </button>
                </form>
                {!!hits.length && (
                  <div className="hub-list">
                    {hits.map((h) => (
                      <button
                        key={h.id}
                        onClick={() => {
                          route(home(kind, h.id));
                          results([]);
                        }}
                      >
                        <bdi>{h.id}</bdi>
                        <span>
                          ↓ {h.downloads || 0}　☆ {h.likes || 0}
                        </span>
                      </button>
                    ))}
                  </div>
                )}
              </>
            )}
            <div className="hub-line">
              <input
                dir="ltr"
                placeholder="https://huggingface.co/owner/repository"
                value={url}
                onChange={(e) => route(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && !busy) preview();
                }}
              />
              <button onClick={accounts}>{account || l("Public access", "وصول عام", "Публичный доступ")}</button>
            </div>
            <div className="hub-line">
              <input
                dir="ltr"
                aria-label={l("Destination", "الوجهة", "Папка")}
                value={dir}
                onChange={(e) => patch({ dir: e.target.value })}
              />
              <button
                onClick={async () => {
                  const d = await open({ directory: true });
                  if (d) patch({ dir: d });
                }}
              >
                <FolderOpen size={17} />
                {l("Browse", "تصفح", "Выбрать")}
              </button>
            </div>
            <div className="hub-line">
              <input
                list="hub-refs"
                dir="ltr"
                placeholder={l("Branch, tag or commit", "الفرع أو الوسم أو الالتزام", "Ветка, тег или коммит")}
                value={revision}
                onChange={(e) => rev(e.target.value)}
              />
              <datalist id="hub-refs">
                {refs.map((x) => (
                  <option key={x}>{x}</option>
                ))}
              </datalist>
              <button className="primary" disabled={!url || !revision || !dir || busy} onClick={preview}>
                <Search size={16} />
                {busy ? "…" : l("Analyze", "تحليل", "Проверить")}
              </button>
            </div>
            {error && <p role="alert">{error}</p>}
            {data && (
              <>
                <div className="wrap controls">
                  <code>{data.revision.slice(0, 12)}</code>
                  <em>
                    {files.length} · {bytes(files.reduce((s, f) => s + f.size, 0))}
                  </em>
                  {data.license != null && <span>{String(data.license)}</span>}
                  {!!data.gated && <em>{l("Approval required", "يتطلب موافقة", "Нужен доступ")}</em>}
                  <button
                    disabled={busy}
                    onClick={() =>
                      card
                        ? read("")
                        : perform(async () => {
                            const text = await call<string>("card", { ...spec(), revision: data.revision });
                            return () => read(text);
                          })
                    }
                  >
                    {l("Repository card", "بطاقة المستودع", "Карточка")}
                  </button>
                  <button
                    onClick={() =>
                      setMarks(
                        mark
                          ? bookmarks.filter((b) => b !== mark)
                          : [...bookmarks, { spec: spec(), pin: data.revision }],
                      )
                    }
                  >
                    <Star size={15} fill={mark ? "currentColor" : "none"} />
                    {mark ? l("Unwatch", "إلغاء المتابعة", "Не следить") : l("Watch", "متابعة", "Следить")}
                  </button>
                </div>
                {card && <pre dir="auto">{card}</pre>}
              </>
            )}
          </section>
          {data && (
            <section>
              <div className="hub-grid">
                <input
                  placeholder={l("Include · *.json, *.md", "تضمين · *.json, *.md", "Включить · *.json, *.md")}
                  value={include}
                  onChange={(e) => filter(e.target.value)}
                />
                <input
                  placeholder={l("Exclude", "استبعاد", "Исключить")}
                  value={exclude}
                  onChange={(e) => omit(e.target.value)}
                />
                <select value={format} onChange={(e) => ext(e.target.value)}>
                  <option value="">{l("All formats", "كل الصيغ", "Все форматы")}</option>
                  {[".gguf", ".safetensors", ".onnx", ".bin", ".pt", ".json", ".parquet", ".csv"].map((x) => (
                    <option key={x}>{x}</option>
                  ))}
                </select>
                <select value={quant} onChange={(e) => variant(e.target.value)}>
                  <option value="">{l("Quantization", "التكميم", "Квантование")}</option>
                  {quantizations.map((x) => (
                    <option key={x}>{x}</option>
                  ))}
                </select>
                <input
                  type="number"
                  min="0"
                  placeholder={l("Minimum MiB", "الحد الأدنى MiB", "Мин. MiB")}
                  value={min}
                  onChange={(e) => minimum(e.target.value)}
                />
                <input
                  type="number"
                  min="0"
                  placeholder={l("Maximum MiB", "الحد الأقصى MiB", "Макс. MiB")}
                  value={max}
                  onChange={(e) => maximum(e.target.value)}
                />
              </div>
              <div className="hub-line">
                <input
                  list="hf-presets"
                  placeholder={l("Filter preset", "قالب التصفية", "Шаблон фильтра")}
                  value={label}
                  onChange={(e) => {
                    const key = e.target.value;
                    title(key);
                    if (Array.isArray(presets[key]))
                      presets[key].forEach((x, i) => [filter, omit, ext, variant, minimum, maximum][i]?.(x));
                  }}
                />
                <datalist id="hf-presets">
                  {Object.keys(presets).map((k) => (
                    <option key={k}>{k}</option>
                  ))}
                </datalist>
                <button
                  disabled={!label.trim()}
                  onClick={() => {
                    const p = { ...presets, [label]: [include, exclude, format, quant, min, max] };
                    save(p);
                    localStorage.setItem("codera.hub.filters", JSON.stringify(p));
                  }}
                >
                  {l("Save", "حفظ", "Сохранить")}
                </button>
                <button onClick={reset}>{l("Reset", "إعادة ضبط", "Сбросить")}</button>
              </div>
              <div className="wrap controls">
                <button onClick={() => { pick(new Set(visibleFiles.map((f) => f.name))); setSelectionMode(include || exclude || format || quant || min || max ? "rules" : "all"); }}>
                  {l("Only matching", "المطابق فقط", "Только совпадения")} · {visibleFiles.length}
                </button>
                <button onClick={() => { pick(new Set([...picked, ...visibleFiles.map((f) => f.name)])); setSelectionMode("manual"); }}>
                  {l("Add matching", "إضافة المطابق", "Добавить")}
                </button>
                <button onClick={() => pick(new Set())}>{l("Clear", "إلغاء التحديد", "Очистить")}</button>
                {path && <button onClick={() => enter("")}>/ {path}</button>}
              </div>
              <div className="hub-list">
                {[...folders].slice(0, 80).map((n) => (
                  <button
                    key={n}
                    onClick={() => {
                      enter(path + n);
                      more(80);
                    }}
                  >
                    {n}
                    <ChevronRight size={15} />
                  </button>
                ))}
                {visibleFiles.slice(0, limit).map((f) => (
                  <label key={f.name} className="check" dir="ltr">
                    <input
                      type="checkbox"
                      checked={picked.has(f.name)}
                      onChange={() => {
                        const v = new Set(picked);
                        if (!v.delete(f.name)) v.add(f.name);
                        pick(v);
                        setSelectionMode("manual");
                      }}
                    />
                    <bdi>{f.name}</bdi>
                    <small>
                      {f.digest.startsWith("git:") ? "Git" : "LFS"} · {bytes(f.size)}
                    </small>
                  </label>
                ))}
                {limit < visibleFiles.length && <button onClick={() => more(limit + 80)}>+ 80</button>}
              </div>
              {files.some((f) => !f.safe) && (
                <p>
                  {l(
                    "Unsupported Windows paths excluded",
                    "استُبعدت المسارات غير المدعومة في ويندوز",
                    "Исключены недопустимые пути Windows",
                  )}
                </p>
              )}
              <div className="wrap controls">
                <label className="check">
                  <input type="checkbox" checked={importing} onChange={(e) => inspect(e.target.checked)} />
                  {l(
                    "Verify and import destination",
                    "فحص مجلد الوجهة واستيراده",
                    "Проверить и импортировать папку",
                  )}
                </label>
                {!importing && (
                  <>
                    <label className="check">
                      <input
                        type="checkbox"
                        checked={zip}
                        onChange={(e) => {
                          compress(e.target.checked);
                          localStorage.hubZip = e.target.checked ? "1" : "0";
                        }}
                      />
                      {l("Create Zip copy", "إنشاء نسخة Zip", "Копия Zip")}
                    </label>
                    <label className="check">
                      <input
                        type="checkbox"
                        disabled={!validCli}
                        checked={cli && validCli}
                        onChange={(e) => useCli(e.target.checked)}
                      />
                      hf CLI
                    </label>
                  </>
                )}
              </div>
              {!importing && (
                <>
                  <div className="hub-line">
                    <label className="grow">
                      {l("Folder layout", "سياسة تنظيم المجلد", "Структура папок")}
                      <select
                        aria-label={l("Folder layout", "سياسة تنظيم المجلد", "Структура папок")}
                        value={layoutMode}
                        onChange={(e) => {
                          const mode = e.target.value as LayoutMode;
                          setLayoutMode(mode);
                        }}
                      >
                        <option value="project">
                          {l("Project Folder (default · direct contents)", "مجلد المشروع (افتراضي · محتوى مباشر)", "Папка проекта (по умолчанию)")}
                        </option>
                        <option value="owner_project">
                          {l("Owner / Project", "المالك / المشروع", "Владелец / Проект")}
                        </option>
                        <option value="separate_revisions">
                          {l("Separate Revisions", "فصل المراجعات", "Отдельные ревизии")}
                        </option>
                        <option value="legacy">
                          {l("Legacy Layout (kind/owner/project/sha)", "البنية القديمة (النوع/المالك/المشروع/SHA)", "Старый формат (тип/владелец/проект/sha)")}
                        </option>
                      </select>
                    </label>
                    <label className="check">
                      <input
                        type="checkbox"
                        checked={directTarget}
                        onChange={(e) => setDirectTarget(e.target.checked)}
                      />
                      {l("Use selected folder directly", "استخدام المجلد المحدد مباشرة", "Использовать выбранную папку напрямую")}
                    </label>
                  </div>
                  {(layoutMode === "separate_revisions" || layoutMode === "legacy") && !directTarget && (
                    <div className="hub-line">
                      <label className="grow">
                        {l("Revision folder naming", "تسمية مجلد المراجعة", "Имя папки ревизии")}
                        <select
                          aria-label={l("Revision folder naming", "تسمية مجلد المراجعة", "Имя папки ревизии")}
                          value={revisionMode}
                          onChange={(e) => {
                            const mode = e.target.value as RevisionMode;
                            setRevisionMode(mode);
                            localStorage.hubRevisionMode = mode;
                          }}
                        >
                          <option value="full">
                            {l("Full commit ID (default · compatible)", "معرّف الالتزام الكامل (افتراضي متوافق)", "Полный ID коммита (по умолчанию)")}
                          </option>
                          <option value="short">
                            {l("Short commit ID (12 characters)", "معرّف مختصر (12 خانة)", "Короткий ID коммита (12 символов)")}
                          </option>
                          <option value="ref_short">
                            {l("Branch/tag + short commit ID", "اسم الفرع أو الوسم + معرّف مختصر", "Ветка/тег + короткий ID")}
                          </option>
                        </select>
                      </label>
                    </div>
                  )}
                  {!directTarget && (
                    <div className="hub-line">
                      <input
                        dir="ltr"
                        aria-label={l("Custom subfolder", "مجلد فرعي مخصص", "Пользовательская подпапка")}
                        placeholder={spec().repo.split("/").pop() || spec().repo}
                        value={folder}
                        onChange={(e) => rename(e.target.value)}
                      />
                    </div>
                  )}
                  <div className="hub-path-preview">
                    <small>
                      {l("Final destination path", "المسار النهائي للحفظ", "Итоговый путь сохранения")}
                    </small>
                    {plannedPath ? (
                      <code dir="ltr">{plannedPath.path}</code>
                    ) : planError ? (
                      <span role="alert">{planError}</span>
                    ) : (
                      <small>{l("Calculating path…", "جارٍ حساب المسار…", "Расчёт пути…")}</small>
                    )}
                    {plannedPath?.antiDupApplied && (
                      <small role="status">
                        {l(
                          "Using selected folder directly to avoid repeating the project name.",
                          "سيُستخدم المجلد المحدد مباشرة لتجنب تكرار اسم المشروع.",
                          "Используется выбранная папка без дублирования имени проекта.",
                        )}
                      </small>
                    )}
                    {plannedPath?.existingStatus === "different_project" && (
                      <small role="alert">
                        {l(
                          "Destination belongs to another project — choose another folder or name.",
                          "الوجهة مرتبطة بمشروع آخر — اختر مجلدًا أو اسمًا مختلفًا.",
                          "Папка привязана к другому проекту — выберите другое имя.",
                        )}
                      </small>
                    )}
                    {plannedPath?.existingStatus === "unidentified" && (
                      <small role="alert">
                        {l(
                          "Folder already has files without a verified binding — use Verify & Import or choose another folder.",
                          "يحتوي المجلد على ملفات دون ربط موثوق — استخدم الفحص والاستيراد أو اختر مجلدًا آخر.",
                          "В папке есть файлы без привязки — используйте проверку и импорт или другую папку.",
                        )}
                      </small>
                    )}
                    {plannedPath?.collision && plannedPath.existingStatus === "none" && (
                      <small role="status">
                        {l(
                          "Short name collision detected — extended automatically to keep revisions separate.",
                          "تم رصد تصادم في الاسم المختصر، وجرى تمديده تلقائيًا لفصل المراجعات.",
                          "Обнаружено совпадение имени — оно автоматически расширено.",
                        )}
                      </small>
                    )}
                    {!validCli && (
                      <small>
                        {l(
                          "hf CLI requires Legacy Layout, default folder, full commit ID, and unlimited speed. Native Rust transfer supports all layouts.",
                          "يتطلب hf CLI البنية القديمة والمجلد الافتراضي ومعرّف الالتزام الكامل وسرعة غير مقيدة. يدعم محرك Rust الأصلي جميع الأنماط.",
                          "Для hf CLI нужны старый формат, папка по умолчанию, полный ID и безлимитная скорость. Встроенный движок Rust поддерживает все режимы.",
                        )}
                      </small>
                    )}
                  </div>
                </>
              )}
              {outside > 0 && (
                <p role="alert">
                  {l("Selected outside these results", "ملفات محددة خارج النتائج", "Выбрано вне результатов")} ·{" "}
                  {outside}
                  <button
                    onClick={() => pick(new Set(selected.filter((f) => visibleNames.has(f.name)).map((f) => f.name)))}
                  >
                    {l("Deselect hidden", "إلغاء تحديد المخفي", "Снять скрытые")}
                  </button>
                </p>
              )}
              {!selected.length && (
                <p>
                  {l(
                    "Select files or choose Only matching.",
                    "حدد ملفات أو اختر «المطابق فقط».",
                    "Выберите файлы или нажмите «Только совпадения».",
                  )}
                </p>
              )}
              <footer className="wrap controls">
                <span>
                  {selected.length} / {files.length} · {bytes(total)} · {l("Free", "متاح", "Свободно")}{" "}
                  {bytes(data.free)}
                </span>
                <button
                  className="primary"
                  disabled={
                    !!outside ||
                    !validTime ||
                    !selected.length ||
                    !!over ||
                    busy ||
                    (!importing && (!plannedPath || !!planError))
                  }
                  onClick={start}
                >
                  {importing ? <ShieldCheck size={17} /> : <Download size={17} />}
                  {importing ? l("Verify", "تحقق", "Проверить") : l("Add to queue", "إضافة للطابور", "В очередь")}
                </button>
              </footer>
            </section>
          )}
        </>
      )}
    </div>
  );
}
