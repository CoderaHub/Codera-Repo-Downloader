import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Archive,
  BookOpen,
  CheckCircle2,
  CircleAlert,
  FolderOpen,
  GitBranch,
  GitFork,
  ListFilter,
  Square,
  Users,
} from "lucide-react";

type Catalog = { branches: string[]; tags: string[] };
type ResultRow = {
  repo: string;
  path?: string;
  mirror?: { updated: boolean };
  pages?: { releases: number };
  source?: { commit: string; downloaded: number; reused: number };
  error?: string;
};
type Props = { dir: string };

export default function Repository({ dir }: Props) {
  const { i18n } = useTranslation();
  const t = (en: string, ar: string, ru: string) =>
    i18n.language === "ar" ? ar : i18n.language === "ru" ? ru : en;
  const [account, setAccount] = useState(false),
    [input, setInput] = useState(""),
    [owners, setOwners] = useState("");
  const [folder, setFolder] = useState<string>(),
    [mirror, setMirror] = useState(true),
    [pages, setPages] = useState(true),
    [source, setSource] = useState(false);
  const [names, setNames] = useState<string[]>([]),
    [chosen, setChosen] = useState(new Set<string>()),
    [filter, setFilter] = useState("");
  const [refs, setRefs] = useState<Catalog>(),
    [reference, setReference] = useState(""),
    [paths, setPaths] = useState("");
  const [rows, setRows] = useState<ResultRow[]>([]),
    [error, setError] = useState(""),
    [busy, setBusy] = useState(false),
    [current, setCurrent] = useState("");
  const active = useRef("");
  const destination = folder ?? dir;
  const selected = account
    ? names.filter((n) => chosen.has(n))
    : input.trim()
      ? [input.trim()]
      : [];
  const visible = names.filter((n) =>
    n.toLowerCase().includes(filter.trim().toLowerCase()),
  );
  const disabled =
    busy ||
    !selected.length ||
    !destination.trim() ||
    (!mirror && !source && !pages);

  function parse(value: string) {
    setRefs(undefined);
    const link = value
      .trim()
      .match(
        /^https:\/\/github\.com\/([^/]+\/[^/]+)\/(?:tree|blob)\/([^/?#]+)(?:\/([^?#]*))?/,
      );
    if (link) {
      try {
        const ref = decodeURIComponent(link[2]),
          path = decodeURIComponent(link[3] || "");
        setReference(ref);
        setPaths(path);
        setSource(true);
        setInput(link[1]);
        return;
      } catch {
        setError(t("Invalid GitHub link", "رابط غير صالح", "Неверная ссылка"));
      }
    }
    setInput(value);
  }

  async function lookup() {
    setBusy(true);
    setError("");
    try {
      if (account) {
        const result = await invoke<string[]>("catalog", { owners });
        setNames(result);
        setChosen(new Set());
        setFilter("");
        if (!result.length)
          setError(
            t(
              "No accessible repositories",
              "لا توجد مستودعات متاحة",
              "Нет доступных репозиториев",
            ),
          );
      } else {
        setRefs(await invoke<Catalog>("refs", { repo: input }));
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function run() {
    if (disabled) return;
    setBusy(true);
    setError("");
    setRows([]);
    try {
      for (let i = 0; i < selected.length; i++) {
        const repo = selected[i],
          id = crypto.randomUUID();
        active.current = id;
        setCurrent(i + 1 + " / " + selected.length + " · " + repo);
        try {
          const item = await invoke<ResultRow>("backup", {
            id,
            repo,
            dir: destination.trim(),
            reference: source ? reference.trim() : "",
            paths: source ? paths.trim() || "." : "",
            mirror,
            pages,
          });
          setRows((previous) => [item, ...previous]);
        } catch (e) {
          const message = active.current
            ? String(e)
            : t("Stopped", "تم الإيقاف", "Остановлено");
          setRows((previous) => [{ repo, error: message }, ...previous]);
        }
        if (!active.current) break;
      }
    } finally {
      active.current = "";
      setCurrent("");
      setBusy(false);
    }
  }

  async function stop() {
    const id = active.current;
    active.current = "";
    if (id)
      await invoke("stop_backup", { id }).catch((e) => setError(String(e)));
  }

  return (
    <div className="repository">
      <header>
        <GitFork size={26} color="var(--accent)" />
        <h1>
          {t("Repository Archive", "أرشفة المستودعات", "Архив репозиториев")}
        </h1>
      </header>
      <fieldset disabled={busy} style={{ minWidth: 0 }}>
        <section>
          <div className="line">
            <button
              type="button"
              aria-pressed={!account}
              className={account ? "" : "primary"}
              onClick={() => {
                setAccount(false);
                setError("");
              }}
            >
              <GitBranch size={17} />
              {t("Repository", "مستودع", "Репозиторий")}
            </button>
            <button
              type="button"
              id="archive-accounts"
              aria-pressed={account}
              className={account ? "primary" : ""}
              onClick={() => {
                setAccount(true);
                setError("");
              }}
            >
              <Users size={17} />
              {t(
                "Users & Organizations",
                "المستخدمون والمؤسسات",
                "Пользователи и организации",
              )}
            </button>
          </div>
          {account ? (
            <>
              <div className="line">
                <label>
                  {t(
                    "Accounts separated by commas",
                    "أسماء الحسابات مفصولة بفاصلة إنجليزية",
                    "Имена аккаунтов через запятую",
                  )}
                  <input
                    dir="ltr"
                    id="archive-owners"
                    value={owners}
                    onChange={(e) => {
                      setOwners(e.target.value);
                      setNames([]);
                      setChosen(new Set());
                    }}
                    placeholder="octocat, github"
                  />
                </label>
                <button
                  id="archive-list"
                  disabled={!owners.trim()}
                  onClick={lookup}
                >
                  <ListFilter size={17} />
                  {t(
                    "List Repositories",
                    "عرض المستودعات",
                    "Показать репозитории",
                  )}
                </button>
              </div>
              {!!names.length && (
                <>
                  <div className="line">
                    <input
                      aria-label={t("Filter", "تصفية", "Фильтр")}
                      value={filter}
                      onChange={(e) => setFilter(e.target.value)}
                      placeholder={t(
                        "Filter repositories",
                        "تصفية المستودعات",
                        "Фильтр репозиториев",
                      )}
                    />
                    <button
                      onClick={() =>
                        setChosen(new Set([...chosen, ...visible]))
                      }
                    >
                      {t("Select Visible", "تحديد الظاهر", "Выбрать видимые")}
                    </button>
                    <button onClick={() => setChosen(new Set())}>
                      {t("Clear", "إلغاء التحديد", "Сбросить")}
                    </button>
                    <em>
                      {chosen.size} / {names.length}
                    </em>
                  </div>
                  <div
                    className="grid2"
                    style={{ maxHeight: 220, overflow: "auto" }}
                  >
                    {visible.map((name) => (
                      <label key={name} className="check">
                        <input
                          type="checkbox"
                          checked={chosen.has(name)}
                          onChange={(e) => {
                            const copy = new Set(chosen);
                            if (e.target.checked) copy.add(name);
                            else copy.delete(name);
                            setChosen(copy);
                          }}
                        />
                        <bdi style={{ overflowWrap: "anywhere" }}>{name}</bdi>
                      </label>
                    ))}
                  </div>
                </>
              )}
            </>
          ) : (
            <label>
              {t(
                "Repository or GitHub file link",
                "المستودع أو رابط ملف على GitHub",
                "Репозиторий или ссылка на файл GitHub",
              )}
              <input
                dir="ltr"
                id="archive-repo"
                value={input}
                onChange={(e) => parse(e.target.value)}
                placeholder="owner/repository"
              />
            </label>
          )}
          <div className="line">
            <label>
              {t("Destination", "وجهة الحفظ", "Папка назначения")}
              <input
                id="archive-dir"
                dir="ltr"
                value={destination}
                onChange={(e) => setFolder(e.target.value)}
              />
            </label>
            <button
              onClick={async () => {
                const path = await open({ directory: true });
                if (path) setFolder(path);
              }}
            >
              <FolderOpen size={17} />
              {t("Browse", "استعراض", "Выбрать")}
            </button>
          </div>
        </section>
        <section>
          <label className="check">
            <input
              id="archive-mirror"
              type="checkbox"
              checked={mirror}
              onChange={(e) => setMirror(e.target.checked)}
            />
            <GitBranch size={17} />
            <strong>
              {t("Full Git History", "سجل Git بالكامل", "Полная история Git")}
            </strong>
          </label>
          <p>
            {t(
              "Mirror all branches and tags. Run again to fetch changes. Requires Git.",
              "نسخة من جميع الفروع والوسوم. أعد التشغيل لجلب التغييرات. يلزم تثبيت Git.",
              "Зеркало всех веток и тегов. Повторный запуск загружает изменения. Требуется Git.",
            )}
          </p>
          <label className="check">
            <input
              id="archive-pages"
              type="checkbox"
              checked={pages}
              onChange={(e) => setPages(e.target.checked)}
            />
            <BookOpen size={17} />
            <strong>
              {t("Offline Pages", "الصفحات دون اتصال", "Автономные страницы")}
            </strong>
          </label>
          <p>
            {t(
              "Readme, release index and release notes as local HTML. Asset links open GitHub.",
              "ملف التعريف وفهرس الإصدارات وملاحظاتها بصيغة HTML محلية. روابط الملفات تفتح GitHub.",
              "Локальные HTML-страницы с Readme, списком и описаниями выпусков. Ссылки на файлы ведут на GitHub.",
            )}
          </p>
          <label className="check">
            <input
              id="archive-source"
              type="checkbox"
              checked={source}
              onChange={(e) => setSource(e.target.checked)}
            />
            <Archive size={17} />
            <strong>
              {t(
                "Source Snapshot",
                "نسخة من الكود المصدري",
                "Снимок исходного кода",
              )}
            </strong>
          </label>
          {source && (
            <>
              <div className="line">
                <label>
                  {t(
                    "Branch, tag or commit",
                    "الفرع أو الوسم أو معرّف التعديل",
                    "Ветка, тег или коммит",
                  )}
                  <input
                    id="archive-ref"
                    dir="ltr"
                    value={reference}
                    list={account ? undefined : "archive-refs"}
                    onChange={(e) => setReference(e.target.value)}
                    placeholder={t(
                      "Default branch",
                      "الفرع الافتراضي",
                      "Основная ветка",
                    )}
                  />
                </label>
                {!account && (
                  <button
                    id="archive-refs-button"
                    disabled={!input.trim()}
                    onClick={lookup}
                  >
                    {t(
                      "Load Branches & Tags",
                      "جلب الفروع والوسوم",
                      "Загрузить ветки и теги",
                    )}
                  </button>
                )}
              </div>
              {!account && refs && (
                <>
                  <datalist id="archive-refs">
                    {[...new Set([...refs.branches, ...refs.tags])].map((r) => (
                      <option key={r} value={r} />
                    ))}
                  </datalist>
                  <div className="grid2">
                    {(["branches", "tags"] as const).map((type) => (
                      <select
                        key={type}
                        aria-label={type}
                        value=""
                        onChange={(e) => setReference(e.target.value)}
                      >
                        <option disabled value="">
                          {type === "branches"
                            ? t("Branches", "الفروع", "Ветки")
                            : t("Tags", "الوسوم", "Теги")}{" "}
                          ({refs[type].length})
                        </option>
                        {refs[type].map((r) => (
                          <option key={r} value={r}>
                            {r}
                          </option>
                        ))}
                      </select>
                    ))}
                  </div>
                </>
              )}
              <label>
                {t(
                  "File and directory paths or globs, one per line. Leave empty for a full Zip archive.",
                  "مسارات الملفات والمجلدات أو الأنماط، كل مسار في سطر. اتركها فارغة لأرشيف Zip كامل.",
                  "Пути к файлам, папкам или шаблоны по одному на строку. Оставьте пустым для полного Zip-архива.",
                )}
                <textarea
                  id="archive-paths"
                  dir="ltr"
                  spellCheck={false}
                  rows={3}
                  placeholder={"README.md\nsrc/\ndocs/*.md"}
                  value={paths}
                  onChange={(e) => setPaths(e.target.value)}
                  style={{
                    display: "block",
                    width: "100%",
                    marginTop: 8,
                    border: "1px solid var(--line)",
                    background: "var(--field)",
                    color: "var(--ink)",
                    padding: 12,
                    borderRadius: 9,
                  }}
                />
              </label>
            </>
          )}
        </section>
      </fieldset>
      <div className="line" aria-live="polite">
        {busy ? (
          <>
            <em>
              <bdi>
                {current || t("Loading…", "جاري التحميل…", "Загрузка…")}
              </bdi>
            </em>
            {current && (
              <button onClick={stop}>
                <Square size={15} />
                {t("Stop", "إيقاف", "Остановить")}
              </button>
            )}
          </>
        ) : (
          <button
            id="archive-start"
            className="primary"
            disabled={disabled}
            onClick={run}
          >
            <Archive size={16} />
            {t("Archive", "أرشفة", "Архивировать")} ({selected.length})
          </button>
        )}
        {!!rows.length && (
          <small>
            {rows.filter((row) => !row.error).length} / {rows.length}{" "}
            {t("saved", "تم الحفظ", "сохранено")}
          </small>
        )}
      </div>
      {error && <p role="alert">{error}</p>}
      <div id="archive-results">
        {rows.map((row) => (
          <article key={row.repo}>
            <div className="line">
              {row.error ? (
                <CircleAlert size={18} />
              ) : (
                <CheckCircle2 size={18} color="var(--accent)" />
              )}
              <strong dir="ltr">{row.repo}</strong>
            </div>
            {row.error ? (
              <p role="alert">{row.error}</p>
            ) : (
              <>
                <p dir="ltr">{row.path}</p>
                <div className="wrap">
                  {row.mirror && (
                    <em>
                      {row.mirror.updated
                        ? t(
                            "History updated",
                            "تم تحديث السجل",
                            "История обновлена",
                          )
                        : t(
                            "History saved",
                            "تم حفظ السجل",
                            "История сохранена",
                          )}
                    </em>
                  )}
                  {row.pages && (
                    <em>
                      {t(
                        "Release pages",
                        "صفحات الإصدارات",
                        "Страницы выпусков",
                      )}{" "}
                      · {row.pages.releases}
                    </em>
                  )}
                  {row.source && (
                    <em>
                      {row.source.commit.slice(0, 10)} · {row.source.downloaded}{" "}
                      {t("downloaded", "تم تحميله", "загружено")} ·{" "}
                      {row.source.reused}{" "}
                      {t(
                        "reused",
                        "تمت إعادة استخدامه",
                        "повторно использовано",
                      )}
                    </em>
                  )}
                </div>
              </>
            )}
          </article>
        ))}
      </div>
    </div>
  );
}
