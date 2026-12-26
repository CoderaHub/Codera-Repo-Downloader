import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import {
  Code2,
  Copy,
  Eye,
  ChevronLeft,
  ChevronRight,
  ShieldCheck,
} from "lucide-react";

type Entry = Record<string, unknown>;
type Output = {
  result?: unknown;
  command?: string;
  key?: string;
  review?: Entry;
  done?: boolean;
};
const stringify = (v: unknown) =>
  typeof v === "string" ? v : JSON.stringify(v, null, 2);
const readStyle: React.CSSProperties = {
  maxHeight: 360,
  overflow: "auto",
  fontSize: 13,
  userSelect: "text",
  background: "var(--field)",
  borderRadius: 8,
  padding: 14,
  whiteSpace: "pre-wrap",
  overflowWrap: "anywhere",
};
export function Developer() {
  const { i18n } = useTranslation();
  const t = (en: string, ar: string, ru: string) =>
    i18n.language === "ar" ? ar : i18n.language === "ru" ? ru : en;
  const [repo, setRepo] = useState("");
  const [view, setView] = useState("branches");
  const [endpoint, setEndpoint] = useState("metadata");
  const [result, setResult] = useState<Output>();
  const [page, setPage] = useState(1);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [operation, setOperation] = useState("");
  const [details, setDetails] = useState<Record<string, string>>({});
  const [review, setReview] = useState<Output>();
  const [copied, setCopied] = useState(false);
  const views: Record<string, string> = {
    branches: t("Branches", "الفروع", "Ветки"),
    issues: t("Issues", "المشكلات", "Задачи"),
    pulls: t("Pull requests", "طلبات الدمج", "Запросы на слияние"),
    runs: t("Actions runs", "تشغيل المهام", "Запуски Actions"),
    extensions: t(
      "Installed extensions",
      "الإضافات المثبتة",
      "Установленные расширения",
    ),
    api: t("Read GitHub API", "قراءة GitHub API", "Чтение GitHub API"),
  };
  const options: Record<string, string[]> = {
    branches: ["createBranch"],
    issues: ["createIssue", "issueState"],
    pulls: ["createPull", "pullState"],
    runs: ["rerun", "cancel"],
  };
  const actions: Record<string, string> = {
    createBranch: t("Create a branch", "إنشاء فرع", "Создать ветку"),
    createIssue: t("Open an issue", "فتح مشكلة", "Создать задачу"),
    issueState: t(
      "Change issue state",
      "تغيير حالة مشكلة",
      "Изменить статус задачи",
    ),
    createPull: t(
      "Open a pull request",
      "فتح طلب دمج",
      "Создать запрос на слияние",
    ),
    pullState: t(
      "Change pull request state",
      "تغيير حالة طلب دمج",
      "Изменить статус запроса",
    ),
    rerun: t("Re-run workflow", "إعادة تشغيل المهمة", "Перезапустить процесс"),
    cancel: t("Cancel workflow run", "إلغاء تشغيل المهمة", "Отменить запуск"),
  };
  const fields: Record<string, string[]> = {
    createBranch: ["branch", "sha"],
    createIssue: ["title", "body"],
    createPull: ["head", "base", "title", "body"],
    issueState: ["number", "state"],
    pullState: ["number", "state"],
    rerun: ["number"],
    cancel: ["number"],
  };
  const labels: Record<string, string> = {
    branch: t("New branch", "اسم الفرع الجديد", "Новая ветка"),
    sha: t("Source commit SHA", "بصمة الـ Commit المصدر", "SHA коммита"),
    title: t("Title", "العنوان", "Название"),
    body: t("Description", "الوصف", "Описание"),
    head: t("Source branch", "فرع المصدر", "Исходная ветка"),
    base: t("Target branch", "الفرع المستهدف", "Целевая ветка"),
    number:
      view === "runs"
        ? t("Run ID", "معرّف التشغيل", "ID запуска")
        : t("Number", "الرقم", "Номер"),
    state: t("New state", "الحالة المطلوبة", "Новый статус"),
  };
  const pages =
    view !== "extensions" &&
    !(view === "api" && ["metadata", "languages"].includes(endpoint));
  function reset() {
    setPage(1);
    setResult(undefined);
    setCopied(false);
    setOperation("");
    setDetails({});
    setReview(undefined);
    setError("");
  }
  async function request(write: boolean, pageToRead = 1, confirm?: string) {
    setBusy(true);
    setError("");
    setCopied(false);
    const data: Entry = write ? { ...details } : { page: pageToRead, endpoint };
    if (write && details.number) data.number = Number(details.number);
    try {
      const res = await invoke<Output>("github", {
        repo: repo.trim(),
        operation: write ? operation : view,
        data,
        confirm,
      });
      if (res.key) {
        setReview(res);
        return;
      }
      if (res.done) {
        reset();
        setResult(res);
        return;
      }
      setResult(res);
      setPage(pageToRead);
    } catch (e) {
      setError(String(e));
      setReview(undefined);
    } finally {
      setBusy(false);
    }
  }
  const locked = busy || !!review;
  const rows = Array.isArray(result?.result)
    ? (result.result as Entry[])
    : undefined;
  return (
    <>
      <h1 className="line">
        <Code2 size={26} />
        {t("Developer tools", "أدوات المطور", "Для разработчиков")}
      </h1>
      <section>
        <p>
          {t(
            "Uses the optional GitHub CLI for Windows in the background. The selected account or environment token takes priority, followed by the local gh session.",
            "يعمل GitHub CLI الاختياري في الخلفية. الأولوية للحساب المحدد أو رمز البيئة ثم جلسة gh المحلية.",
            "Используется установленный GitHub CLI для Windows. Сначала выбранный аккаунт или токен окружения, затем сеанс gh.",
          )}
        </p>
        <div className="grid2">
          <label>
            {t("Repository", "المستودع", "Репозиторий")}
            <input
              id="gh-repo"
              dir="ltr"
              disabled={locked || view === "extensions"}
              value={repo}
              placeholder="owner/repository"
              onChange={(e) => {
                setRepo(e.target.value);
                reset();
              }}
            />
          </label>
          <label>
            {t("View", "عرض", "Раздел")}
            <select
              id="gh-view"
              value={view}
              disabled={locked}
              onChange={(e) => {
                setView(e.target.value);
                reset();
              }}
            >
              {Object.entries(views).map(([v, label]) => (
                <option key={v} value={v}>
                  {label}
                </option>
              ))}
            </select>
          </label>
        </div>
        {view === "api" && (
          <label>
            {t("Read endpoint", "مسار القراءة", "Ресурс")}
            <select
              dir="ltr"
              value={endpoint}
              disabled={locked}
              onChange={(e) => {
                setEndpoint(e.target.value);
                reset();
              }}
            >
              {[
                "metadata",
                "languages",
                "contributors",
                "tags",
                "commits",
                "releases",
                "workflows",
              ].map((x) => (
                <option value={x} key={x}>
                  {x}
                </option>
              ))}
            </select>
          </label>
        )}
        <div className="wrap">
          <button
            id="gh-run"
            className="primary"
            disabled={locked || (view !== "extensions" && !repo.trim())}
            onClick={() => void request(false)}
          >
            <Eye size={17} />
            {t("Load", "عرض النتائج", "Загрузить")}
          </button>
          {pages && result?.command && (
            <div className="line" dir="ltr">
              <button
                aria-label={t("Previous", "السابق", "Назад")}
                disabled={locked || page <= 1}
                onClick={() => void request(false, page - 1)}
              >
                <ChevronLeft size={16} />
              </button>
              <strong>{page}</strong>
              <button
                aria-label={t("Next", "التالي", "Вперёд")}
                disabled={
                  locked ||
                  page >= 10000 ||
                  (!!rows && !rows.length && view !== "issues")
                }
                onClick={() => void request(false, page + 1)}
              >
                <ChevronRight size={16} />
              </button>
            </div>
          )}
          {busy && (
            <small role="status">
              {t("Working…", "جارٍ التنفيذ…", "Подождите…")}
            </small>
          )}
        </div>
        {result?.done && (
          <em role="status">
            <ShieldCheck size={18} />
            {t(
              "GitHub accepted the request. Reload to check its state.",
              "قبل GitHub الطلب. حدّث النتائج للتحقق من الحالة.",
              "GitHub принял запрос. Обновите данные для проверки.",
            )}
          </em>
        )}
        {result?.command && (
          <>
            {rows && view !== "api" && rows.length ? (
              <div
                style={{ overflow: "auto", maxHeight: 350, userSelect: "text" }}
                dir="ltr"
              >
                <table style={{ marginInline: "auto" }}>
                  <thead>
                    <tr>
                      {Object.keys(rows[0]).map((k) => (
                        <th key={k}>{k}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {rows.map((row, i) => (
                      <tr key={i}>
                        {Object.values(row).map((value, j) => (
                          <td
                            key={j}
                            style={{
                              minWidth: 90,
                              maxWidth: 280,
                              overflowWrap: "anywhere",
                            }}
                          >
                            {String(value ?? "—")}
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            ) : (
              <pre dir="ltr" style={readStyle}>
                {rows?.length === 0 || !result.result
                  ? t(
                      "No entries on this page",
                      "لا توجد نتائج في هذه الصفحة",
                      "Нет записей на этой странице",
                    )
                  : stringify(result.result)}
              </pre>
            )}
            <details style={{ marginTop: 16 }}>
              <summary>
                {t(
                  "Automation command for PowerShell",
                  "أمر الأتمتة لـ PowerShell",
                  "Команда для PowerShell",
                )}
              </summary>
              <p>
                {t(
                  "Runs with the shell's own GitHub credentials.",
                  "يستخدم حساب GitHub المعتمد في سطر الأوامر.",
                  "Используются учётные данные GitHub из консоли.",
                )}
              </p>
              <pre style={readStyle} dir="ltr">
                {result.command}
              </pre>
              <button
                style={{ marginTop: 10 }}
                onClick={() =>
                  void navigator.clipboard
                    .writeText(result.command!)
                    .then(() => setCopied(true))
                    .catch((e) => setError(String(e)))
                }
              >
                <Copy size={15} />
                {copied
                  ? t("Copied", "تم النسخ", "Скопировано")
                  : t("Copy command", "نسخ الأمر", "Скопировать команду")}
              </button>
            </details>
          </>
        )}
      </section>
      {options[view] && (
        <section>
          <h2>
            {t(
              "Manage on GitHub",
              "الإدارة على GitHub",
              "Управление на GitHub",
            )}
          </h2>
          <div className="wrap">
            {options[view].map((op) => (
              <button
                className={op === operation ? "primary" : ""}
                disabled={locked || !repo.trim()}
                key={op}
                onClick={() => {
                  setOperation(op);
                  setDetails({ state: "open" });
                  setError("");
                }}
              >
                {actions[op]}
              </button>
            ))}
          </div>
          {operation && (
            <form
              onSubmit={(e) => {
                e.preventDefault();
                if (!locked) void request(true);
              }}
            >
              <div className="grid2">
                {fields[operation].map((name) => {
                  const control = {
                    disabled: locked,
                    value: details[name] || "",
                    onChange: (
                      e: React.ChangeEvent<
                        | HTMLInputElement
                        | HTMLSelectElement
                        | HTMLTextAreaElement
                      >,
                    ) => setDetails({ ...details, [name]: e.target.value }),
                  };
                  return (
                    <label key={name}>
                      {labels[name]}
                      {name === "state" ? (
                        <select {...control}>
                          <option value="open">
                            {t("Open", "مفتوح", "Открыто")}
                          </option>
                          <option value="closed">
                            {t("Closed", "مغلق", "Закрыто")}
                          </option>
                        </select>
                      ) : name === "body" ? (
                        <textarea
                          {...control}
                          rows={4}
                          style={{
                            display: "block",
                            resize: "vertical",
                            background: "var(--field)",
                            color: "var(--ink)",
                            border: "1px solid var(--line)",
                            borderRadius: 8,
                            padding: 10,
                            width: "100%",
                            marginTop: 6,
                          }}
                        />
                      ) : (
                        <input
                          {...control}
                          dir="auto"
                          required
                          type={name === "number" ? "number" : "text"}
                          min={name === "number" ? 1 : undefined}
                        />
                      )}
                    </label>
                  );
                })}
              </div>
              {!review ? (
                <button disabled={locked} type="submit">
                  {t(
                    "Review changes",
                    "مراجعة التغييرات",
                    "Проверить изменения",
                  )}
                </button>
              ) : (
                <>
                  <p className="notice" role="alert">
                    {t(
                      "Confirm this remote change within two minutes. Running workflows may incur charges.",
                      "تأكيدك خلال دقيقتين سيغيّر المستودع على GitHub. قد يترتب على تشغيل المهام رسوم.",
                      "Подтвердите удалённое изменение в течение двух минут. Запуск процессов может повлечь расходы.",
                    )}
                  </p>
                  <pre dir="ltr" style={readStyle}>
                    {stringify(review.review)}
                  </pre>
                  <div className="wrap">
                    <button
                      className="primary"
                      type="button"
                      disabled={busy}
                      onClick={() => void request(true, 1, review.key)}
                    >
                      {t(
                        "Confirm on GitHub",
                        "تأكيد التغيير على GitHub",
                        "Подтвердить на GitHub",
                      )}
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => setReview(undefined)}
                    >
                      {t(
                        "Back to editing",
                        "العودة للتعديل",
                        "Назад к редактированию",
                      )}
                    </button>
                  </div>
                </>
              )}
            </form>
          )}
        </section>
      )}
      {error && (
        <p className="notice" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
