import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, RefreshCw, ShieldCheck, Wrench, Link2, X } from "lucide-react";
import { formatBytes } from "./format";

type L = (en: string, ar: string, ru: string) => string;

type DiffEntry = {
  name: string;
  category: string;
  localSize?: number | null;
  remoteSize?: number | null;
  localDigest?: string | null;
  remoteDigest?: string | null;
  defaultSelected: boolean;
  actionable: boolean;
};

type VerifyReport = {
  root: string;
  mode: string;
  totalExpected: number;
  publisherVerified: number;
  localVerified: number;
  missing: number;
  corrupted: number;
  unverifiable: number;
  extra: number;
  limitNote: string;
  entries: DiffEntry[];
};

type DiffReport = {
  root: string;
  repo: string;
  kind: string;
  branch: string;
  baseRevision?: string | null;
  targetRevision: string;
  selectionMode: string;
  needsPolicyChoice: boolean;
  repairOnly: boolean;
  transferBytes: number;
  reusableBytes: number;
  freeSpace: number;
  extraSpaceNeeded: number;
  actionableCount: number;
  counts: Record<string, number>;
  warnings: string[];
  entries: DiffEntry[];
};

type Props = {
  mode: "verify" | "update" | "repair" | "link";
  initialRoot: string;
  repo: string;
  kind: "models" | "datasets" | "spaces";
  branch: string;
  revision?: string;
  rowId?: string;
  account: string;
  l: L;
  lang: string;
  onClose: () => void;
  onQueueFiles: (spec: {
    root: string;
    repo: string;
    kind: "models" | "datasets" | "spaces";
    branch: string;
    revision: string;
    selectionMode: "all" | "rules" | "manual";
    files: { name: string; size: number; digest: string }[];
  }) => void;
  onLinked: () => void;
};

export function RepoSync({
  mode,
  initialRoot,
  repo: initialRepo,
  kind: initialKind,
  branch: initialBranch,
  revision,
  rowId,
  account,
  l,
  lang,
  onClose,
  onQueueFiles,
  onLinked,
}: Props) {
  const [root, setRoot] = useState(initialRoot);
  const [repo, setRepo] = useState(initialRepo);
  const [kind, setKind] = useState<"models" | "datasets" | "spaces">(initialKind);
  const [branch, setBranch] = useState(initialBranch || "main");
  const [policy, setPolicy] = useState<"all" | "rules" | "manual">("manual");
  const [include, setInclude] = useState("");
  const [exclude, setExclude] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState("");
  const [verifyReport, setVerifyReport] = useState<VerifyReport | null>(null);
  const [diffReport, setDiffReport] = useState<DiffReport | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [backupBeforeReplace, setBackupBeforeReplace] = useState(true);

  const catLabels: Record<string, string> = {
    matched: l("Matched", "مطابق", "Совпадает"),
    publisher_verified: l("Publisher Verified", "مطابق لبصمة الناشر", "Проверено по издателю"),
    local_verified: l("Local Verified", "مطابق محليًا", "Проверено локально"),
    remote_new: l("New Remote", "جديد بعيدًا", "Новое на сервере"),
    local_missing: l("Missing Local", "ناقص محليًا", "Отсутствует локально"),
    corrupted: l("Corrupted", "تالف", "Повреждён"),
    remote_changed: l("Changed Remote", "تغيّر بعيدًا", "Изменён на сервере"),
    local_modified: l("Modified Local", "معدّل محليًا", "Изменён локально"),
    conflict: l("Conflict", "تعارض", "Конфликт"),
    local_extra: l("Local Extra", "محلي إضافي", "Локальный лишний"),
    remote_deleted: l("Removed Upstream", "محذوف من المصدر", "Удалён в источнике"),
    unverifiable: l("Unverifiable", "غير قابل للتحقق", "Непроверяемый"),
  };

  async function runVerify() {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const res = await invoke<VerifyReport>("repo_verify", { root, rowId: rowId || null });
      setVerifyReport(res);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function runDiff(overridePolicy?: "all" | "rules" | "manual") {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const res = await invoke<DiffReport>("repo_diff", {
        root,
        repo,
        kind,
        branch,
        account,
        selectionMode: overridePolicy || (diffReport?.needsPolicyChoice ? policy : null),
        include: include || null,
        exclude: exclude || null,
        pinnedRevision: mode === "repair" ? revision || null : null,
        repairOnly: mode === "repair",
      });
      setDiffReport(res);
      setSelected(new Set(res.entries.filter((e) => e.defaultSelected).map((e) => e.name)));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function runLink() {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const res = await invoke<{ matchedCount: number; totalBytes: number }>("repo_link_folder", {
        root,
        repo,
        kind,
        branch,
        revision: revision || "0".repeat(40),
      });
      setMessage(
        `${l("Folder linked", "تم ربط المجلد", "Папка привязана")} · ${res.matchedCount} · ${formatBytes(res.totalBytes, lang)}`,
      );
      onLinked();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function applySelected() {
    if (!diffReport) return;
    const chosen = diffReport.entries.filter((e) => selected.has(e.name));
    if (!chosen.length) return;
    const risky = chosen.filter((e) => e.category === "local_modified" || e.category === "conflict");
    setBusy(true);
    setError("");
    try {
      if (risky.length > 0 && backupBeforeReplace) {
        const backupPath = await invoke<string>("repo_backup_before_replace", {
          root,
          files: risky.map((e) => e.name),
        });
        setMessage(`${l("Recovery backup saved", "تم حفظ نسخة استرداد", "Резервная копия создана")}: ${backupPath}`);
      }
      onQueueFiles({
        root,
        repo: diffReport.repo,
        kind: diffReport.kind as "models" | "datasets" | "spaces",
        branch: diffReport.branch,
        revision: diffReport.targetRevision,
        selectionMode: policy,
        files: chosen.map((e) => ({
          name: e.name,
          size: e.remoteSize || 0,
          digest: e.remoteDigest || "",
        })),
      });
      onClose();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  const titles = {
    verify: l("Verify Repository (Read-Only)", "فحص المستودع (للقراءة فقط)", "Проверка репозитория"),
    update: l("Smart Repository Update", "التحديث الذكي للمستودع", "Обновление репозитория"),
    repair: l("Repair Missing or Corrupted Files", "إصلاح الملفات الناقصة أو التالفة", "Восстановление файлов"),
    link: l("Import / Link Existing Folder", "استيراد أو ربط مجلد موجود", "Привязать папку"),
  };

  return (
    <dialog open className="smart repo-sync-dialog" aria-modal="true">
      <div className="smart-head">
        {mode === "verify" ? <ShieldCheck size={20} /> : mode === "repair" ? <Wrench size={20} /> : mode === "link" ? <Link2 size={20} /> : <RefreshCw size={20} />}
        <h2>{titles[mode]}</h2>
        <button aria-label={l("Close", "إغلاق", "Закрыть")} onClick={onClose} disabled={busy}>
          <X size={18} />
        </button>
      </div>

      <div className="smart-tools">
        <input
          dir="ltr"
          value={root}
          aria-label={l("Project folder", "مجلد المشروع", "Папка проекта")}
          onChange={(e) => setRoot(e.target.value)}
        />
        <button
          disabled={busy}
          onClick={async () => {
            const p = await open({ directory: true });
            if (p) setRoot(p);
          }}
        >
          <FolderOpen size={16} />
          {l("Browse", "استعراض", "Обзор")}
        </button>
      </div>

      {mode !== "verify" && (
        <div className="smart-tools">
          <select value={kind} onChange={(e) => setKind(e.target.value as "models" | "datasets" | "spaces")}>
            <option value="models">{l("Model", "نموذج", "Модель")}</option>
            <option value="datasets">{l("Dataset", "بيانات", "Датасет")}</option>
            <option value="spaces">{l("Space", "مساحة", "Space")}</option>
          </select>
          <input dir="ltr" placeholder="owner/repository" value={repo} onChange={(e) => setRepo(e.target.value)} />
          <input dir="ltr" placeholder={l("Branch / Tag", "الفرع / الوسم", "Ветка / тег")} value={branch} onChange={(e) => setBranch(e.target.value)} />
        </div>
      )}

      {mode === "update" && (
        <div className="smart-tools">
          <select value={policy} onChange={(e) => setPolicy(e.target.value as "all" | "rules" | "manual")}>
            <option value="manual">{l("Manual selection", "اختيار يدوي", "Вручную")}</option>
            <option value="all">{l("All repository files", "جميع ملفات المستودع", "Все файлы")}</option>
            <option value="rules">{l("Include/exclude rules", "قواعد التضمين والاستبعاد", "По правилам")}</option>
          </select>
          {policy === "rules" && (
            <>
              <input placeholder={l("Include", "تضمين", "Включить")} value={include} onChange={(e) => setInclude(e.target.value)} />
              <input placeholder={l("Exclude", "استبعاد", "Исключить")} value={exclude} onChange={(e) => setExclude(e.target.value)} />
            </>
          )}
        </div>
      )}

      <div className="wrap">
        {mode === "verify" && (
          <button className="primary" disabled={busy || !root} onClick={runVerify}>
            <ShieldCheck size={16} />
            {busy ? l("Verifying…", "جارٍ الفحص…", "Проверка…") : l("Run Verification", "بدء الفحص", "Проверить")}
          </button>
        )}
        {(mode === "update" || mode === "repair") && (
          <button className="primary" disabled={busy || !root || !repo} onClick={() => runDiff(policy)}>
            <RefreshCw size={16} />
            {busy ? l("Comparing…", "جارٍ المقارنة…", "Сравнение…") : l("Compare Changes", "فحص الفروق", "Сравнить")}
          </button>
        )}
        {mode === "link" && (
          <button className="primary" disabled={busy || !root || !repo} onClick={runLink}>
            <Link2 size={16} />
            {busy ? l("Linking…", "جارٍ الربط…", "Привязка…") : l("Link Folder", "ربط المجلد", "Привязать")}
          </button>
        )}
      </div>

      {error && <p role="alert">{error}</p>}
      {message && <p role="status">{message}</p>}

      {verifyReport && (
        <section>
          <p>{verifyReport.limitNote}</p>
          <div className="smart-stats">
            <span>{l("Publisher Verified", "بصمة الناشر", "Издатель")} <b>{verifyReport.publisherVerified}</b></span>
            <span>{l("Local Verified", "محليًا", "Локально")} <b>{verifyReport.localVerified}</b></span>
            <span>{l("Missing", "ناقص", "Нет")} <b>{verifyReport.missing}</b></span>
            <span>{l("Corrupted", "تالف", "Повреждён")} <b>{verifyReport.corrupted}</b></span>
            <span>{l("Unverifiable", "غير محقق", "Не проверен")} <b>{verifyReport.unverifiable}</b></span>
            <span>{l("Extra", "إضافي", "Лишний")} <b>{verifyReport.extra}</b></span>
          </div>
        </section>
      )}

      {diffReport && (
        <section>
          <p dir="ltr">
            {diffReport.baseRevision ? diffReport.baseRevision.slice(0, 12) : "—"} → {diffReport.targetRevision.slice(0, 12)}
          </p>
          <p>
            {l("Download needed", "المطلوب تنزيله", "К загрузке")}: <b>{formatBytes(diffReport.transferBytes, lang)}</b> ·{" "}
            {l("Locally reusable", "متوفر محليًا", "Доступно локально")}: <b>{formatBytes(diffReport.reusableBytes, lang)}</b> ·{" "}
            {l("Free space", "المتاح", "Свободно")}: <b>{formatBytes(diffReport.freeSpace, lang)}</b>
          </p>
          {diffReport.warnings.map((w, i) => (
            <p key={i} role="status">{w}</p>
          ))}
          {diffReport.entries.some((e) => selected.has(e.name) && (e.category === "local_modified" || e.category === "conflict")) && (
            <label className="check">
              <input type="checkbox" checked={backupBeforeReplace} onChange={(e) => setBackupBeforeReplace(e.target.checked)} />
              {l("Save recovery backup before replacing modified files", "حفظ نسخة استرداد قبل استبدال الملفات المعدّلة", "Сохранить копию перед заменой")}
            </label>
          )}
          <div className="smart-list">
            {diffReport.entries.slice(0, 200).map((entry) => (
              <label key={entry.name} className="check">
                <input
                  type="checkbox"
                  disabled={!entry.actionable}
                  checked={selected.has(entry.name)}
                  onChange={() => {
                    const next = new Set(selected);
                    if (!next.delete(entry.name)) next.add(entry.name);
                    setSelected(next);
                  }}
                />
                <bdi dir="ltr" className="grow">{entry.name}</bdi>
                <small>{catLabels[entry.category] ?? entry.category}</small>
                <small dir="ltr">{entry.remoteSize != null ? formatBytes(entry.remoteSize, lang) : entry.localSize != null ? formatBytes(entry.localSize, lang) : "—"}</small>
              </label>
            ))}
          </div>
          <div className="wrap">
            <button onClick={onClose}>{l("Cancel", "إلغاء", "Отмена")}</button>
            <button
              className="primary"
              disabled={busy || selected.size === 0}
              onClick={applySelected}
            >
              {l("Add Approved Files to Queue", "إرسال الملفات المعتمدة للطابور", "Добавить выбранные в очередь")} ({selected.size})
            </button>
          </div>
        </section>
      )}
    </dialog>
  );
}
