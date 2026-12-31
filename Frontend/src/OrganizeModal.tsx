import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, FolderSync, ShieldCheck, RotateCcw, X } from "lucide-react";
import { formatBytes } from "./format";

type L = (en: string, ar: string, ru: string) => string;

type Candidate = {
  sourceDir: string;
  repo?: string | null;
  kind?: string | null;
  revision?: string | null;
  wrapperChain: string[];
  outerWrapper: string;
  topLevelEntries: string[];
};

type OrganizePreview = {
  planId: string;
  alreadyOrganized: boolean;
  root: string;
  sourceDir: string;
  candidates: Candidate[];
  topLevelEntries: string[];
  outerWrapper: string;
  stagingWrapper: string;
  collisionWithWrapper: boolean;
  fileCount: number;
  totalBytes: number;
  emptyDirCount: number;
  recordedMatched: number;
  recordedMismatched: number;
  recordedMissing: number;
  redownloadBytes: number;
  conflicts: string[];
  rollbackPlan: string[];
};

type OrganizeResult = {
  id: string;
  status: string;
  root: string;
  fileCount: number;
  totalBytes: number;
  matchedCount: number;
  mismatchedCount: number;
  missingCount: number;
  redownloadBytes: number;
  topLevelEntries: string[];
  warnings: string[];
};

type PendingJournal = {
  id: string;
  phase: string;
  plan: { root: string; fileCount: number };
};

export function OrganizeModal({
  initialRoot = "",
  l,
  lang,
  onClose,
  onCompleted,
}: {
  initialRoot?: string;
  l: L;
  lang: string;
  onClose: () => void;
  onCompleted: () => void;
}) {
  const [root, setRoot] = useState(initialRoot);
  const [sourceDir, setSourceDir] = useState("");
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<{ count: number; bytes: number } | null>(null);
  const [error, setError] = useState("");
  const [preview, setPreview] = useState<OrganizePreview | null>(null);
  const [result, setResult] = useState<OrganizeResult | null>(null);
  const [pending, setPending] = useState<PendingJournal[]>([]);

  useEffect(() => {
    void invoke<PendingJournal[]>("organize_pending").then(setPending).catch(() => {});
    const un = listen<{ phase: string; count: number; bytes: number }>("organize-progress", (e) => {
      setProgress({ count: e.payload.count, bytes: e.payload.bytes });
    });
    return () => {
      void un.then((f) => f());
    };
  }, []);

  async function runPreview(explicitSrc = "") {
    setBusy(true);
    setError("");
    setResult(null);
    setProgress(null);
    try {
      const res = await invoke<OrganizePreview>("organize_preview", {
        root: root.trim(),
        sourceDir: explicitSrc || null,
      });
      setPreview(res);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  }

  async function runApply() {
    if (!preview?.planId) return;
    setBusy(true);
    setError("");
    try {
      const res = await invoke<OrganizeResult>("organize_apply", { planId: preview.planId });
      setResult(res);
      setPreview(null);
      setPending(await invoke<PendingJournal[]>("organize_pending"));
      onCompleted();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function recover(id: string, action: "resume" | "rollback") {
    setBusy(true);
    setError("");
    try {
      const res = await invoke<OrganizeResult>("organize_recover", { id, action });
      setResult(res);
      setPending(await invoke<PendingJournal[]>("organize_pending"));
      onCompleted();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <dialog open className="smart organize-dialog" aria-modal="true">
      <div className="smart-head">
        <FolderSync size={20} />
        <h2>{l("Organize Existing Repository", "تنظيم مجلد مستودع قائم", "Организация папки репозитория")}</h2>
        <button aria-label={l("Close", "إغلاق", "Закрыть")} onClick={onClose} disabled={busy}>
          <X size={18} />
        </button>
      </div>

      {pending.length > 0 && (
        <section role="alert">
          <strong>{l("Interrupted organization detected", "تم رصد عملية تنظيم متوقفة", "Найдена прерванная операция")}</strong>
          {pending.map((j) => (
            <div key={j.id} className="wrap">
              <code dir="ltr">{j.plan.root}</code>
              <small>{j.phase}</small>
              <button disabled={busy} onClick={() => recover(j.id, "resume")}>
                {l("Resume", "استئناف", "Продолжить")}
              </button>
              <button disabled={busy} onClick={() => recover(j.id, "rollback")}>
                <RotateCcw size={14} /> {l("Rollback", "تراجع", "Откат")}
              </button>
            </div>
          ))}
        </section>
      )}

      <p>
        {l(
          "Flattens redundant wrapper folders safely using local renames and full SHA-256 verification. Zero bytes are re-downloaded.",
          "يزيل طبقات التغليف الزائدة بأمان عبر إعادة تسمية محلية وفحص SHA-256 كامل دون إعادة تنزيل أي بايت.",
          "Безопасно убирает лишние папки через локальное переименование и полную проверку SHA-256 без повторной загрузки.",
        )}
      </p>

      <div className="smart-tools">
        <input
          id="organize-root-input"
          dir="ltr"
          aria-label={l("Project root folder", "جذر مجلد المشروع", "Корневая папка проекта")}
          value={root}
          onChange={(e) => {
            setRoot(e.target.value);
            setPreview(null);
            setResult(null);
            setSourceDir("");
          }}
        />
        <button
          disabled={busy}
          onClick={async () => {
            const p = await open({ directory: true });
            if (p) {
              setRoot(p);
              setPreview(null);
              setResult(null);
            }
          }}
        >
          <FolderOpen size={16} />
          {l("Browse", "استعراض", "Обзор")}
        </button>
        <button
          id="organize-preview-btn"
          className="primary"
          disabled={busy || !root.trim()}
          onClick={() => runPreview(sourceDir)}
        >
          <ShieldCheck size={16} />
          {busy ? l("Scanning…", "جارٍ الفحص…", "Сканирование…") : l("Preview", "معاينة", "Предпросмотр")}
        </button>
      </div>

      {progress && (
        <p role="status">
          {l("Hashing files", "فحص البصمات", "Хеширование")}: {progress.count} · {formatBytes(progress.bytes, lang)}
        </p>
      )}
      {error && <p role="alert">{error}</p>}

      {preview && preview.alreadyOrganized && (
        <section role="status">
          <strong>{l("Already organized", "المجلد منظم بالفعل", "Папка уже организована")}</strong>
          <div className="hub-path-preview"><code dir="ltr">{preview.root}</code></div>
          <p>{preview.topLevelEntries.join(" · ")}</p>
        </section>
      )}

      {preview && !preview.alreadyOrganized && !preview.planId && preview.candidates.length > 1 && (
        <section>
          <strong>{l("Choose nested source folder", "اختر مجلد المصدر المطلوب", "Выберите исходную папку")}</strong>
          {preview.candidates.map((c) => (
            <div key={c.sourceDir} className="wrap">
              <code dir="ltr">{c.sourceDir}</code>
              <button disabled={busy} onClick={() => { setSourceDir(c.sourceDir); void runPreview(c.sourceDir); }}>
                {l("Select", "اختيار", "Выбрать")}
              </button>
            </div>
          ))}
        </section>
      )}

      {preview && preview.planId && (
        <section className="organize-preview">
          <div className="hub-path-preview">
            <small>{l("Target root", "الجذر النهائي", "Целевая папка")}</small>
            <code dir="ltr">{preview.root}</code>
            <small>{l("Current source", "المصدر الحالي", "Текущий источник")}</small>
            <code dir="ltr">{preview.sourceDir}</code>
          </div>
          <div className="smart-stats">
            <span>{l("Files", "الملفات", "Файлы")} <b>{preview.fileCount}</b></span>
            <span>{l("Size", "الحجم", "Размер")} <b>{formatBytes(preview.totalBytes, lang)}</b></span>
            <span>{l("Recorded matched", "مطابق للمسجل", "Совпадает")} <b>{preview.recordedMatched}</b></span>
            <span>{l("Mismatched", "مختلف", "Различия")} <b>{preview.recordedMismatched}</b></span>
            <span>{l("Re-download", "إعادة التنزيل", "Загрузка")} <b>{formatBytes(preview.redownloadBytes, lang)}</b></span>
          </div>
          {preview.collisionWithWrapper && (
            <p role="status">
              {l(
                `Wrapper name "${preview.outerWrapper}" matches an inner folder. It will be staged safely as "${preview.stagingWrapper}" before moving items.`,
                `اسم الغلاف "${preview.outerWrapper}" يتطابق مع مجلد داخلي، لذا سيُعاد تسميته مرحليًا إلى "${preview.stagingWrapper}" دون نسخ المحتوى قبل النقل.`,
                `Имя папки "${preview.outerWrapper}" совпадает с внутренней. Она будет временно переименована в "${preview.stagingWrapper}".`,
              )}
            </p>
          )}
          <div className="hub-path-preview">
            <small>{l("Items to place at root level", "العناصر التي ستوضع في الجذر", "Элементы верхнего уровня")}</small>
            <code dir="ltr">{preview.topLevelEntries.join("  ·  ")}</code>
          </div>
          {preview.conflicts.map((c, i) => (
            <p key={i} role="alert">{c}</p>
          ))}
          <details>
            <summary>{l("Rollback plan", "خطة الرجوع", "План отката")}</summary>
            <ul>
              {preview.rollbackPlan.map((step, i) => <li key={i}>{step}</li>)}
            </ul>
          </details>
          <div className="wrap">
            <button disabled={busy} onClick={onClose}>{l("Cancel", "إلغاء", "Отмена")}</button>
            <button
              id="organize-confirm-btn"
              className="primary"
              disabled={busy || preview.conflicts.length > 0}
              onClick={runApply}
            >
              {busy ? l("Organizing…", "جارٍ التنظيم…", "Выполнение…") : l("Confirm and Organize", "تأكيد وتنفيذ التنظيم", "Подтвердить и организовать")}
            </button>
          </div>
        </section>
      )}

      {result && (
        <section role="status" className="organize-result">
          <strong>
            {result.status === "completed"
              ? l("Organization completed & verified", "اكتمل التنظيم والتحقق بنجاح", "Организация завершена и проверена")
              : l("Rolled back safely", "تم التراجع بأمان", "Выполнен безопасный откат")}
          </strong>
          <div className="smart-stats">
            <span>{l("Files", "الملفات", "Файлы")} <b>{result.fileCount}</b></span>
            <span>{l("Size", "الحجم", "Размер")} <b>{formatBytes(result.totalBytes, lang)}</b></span>
            <span>{l("Matched", "مطابق", "Совпало")} <b>{result.matchedCount}</b></span>
            <span>{l("Mismatched", "مختلف", "Различия")} <b>{result.mismatchedCount}</b></span>
            <span>{l("Missing", "ناقص", "Отсутствует")} <b>{result.missingCount}</b></span>
            <span>{l("Downloaded", "تنزيل شبكي", "Скачано")} <b>{formatBytes(result.redownloadBytes, lang)}</b></span>
          </div>
          <div className="hub-path-preview">
            <code dir="ltr">{result.topLevelEntries.join("  ·  ")}</code>
          </div>
          {result.warnings.map((w, i) => <p key={i}>{w}</p>)}
        </section>
      )}
    </dialog>
  );
}
