import React, { useState, useEffect, useMemo, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { ShieldCheck, Files, FileDown } from "lucide-react";
import { defaults, store, type Config, type Row, type Job } from "./main";
import { parseProjectIdentity } from "./identity";
import { ProjectBadge } from "./ProjectBadge";
import { displayReleaseTag } from "./naming";
type Local = (en: string, ar: string, ru: string) => string;
type Feedback = { l: Local; note: (text: string) => void };
type Audit = { checked: number; failed: Record<string, string> };
export function Integrity({
  l,
  note,
  rows,
  retry,
  visible,
  minutes,
}: {
  rows: Row[];
  retry: (job: Job, fresh: boolean) => void;
  visible: boolean;
  minutes: number;
} & Feedback) {
  const [result, show] = useState<Audit>(),
    [busy, setBusy] = useState(false);
  const working = useRef(false);
  async function scan() {
    if (working.current) return;
    working.current = true;
    setBusy(true);
    try {
      show(await invoke<Audit>("audit_library"));
    } catch (e) {
      note(String(e));
    } finally {
      working.current = false;
      setBusy(false);
    }
  }
  useEffect(() => {
    if (!minutes) return;
    const timer = setInterval(
      scan,
      Math.min(30000, Math.max(minutes, 1)) * 60000,
    );
    return () => clearInterval(timer);
  }, [minutes]);
  const duplicates = useMemo(() => {
    if (!visible) return [];
    const all = new Map<string, Set<string>>();
    for (const row of rows) {
      const r = row.result;
      if (!r) continue;
      for (const [name, digest] of Object.entries(r.hashes)) {
        if (
          !row.job.r.files.some(
            (a) =>
              a.selected && (a.name === name || name.endsWith(" - " + a.name)),
          )
        )
          continue;
        if (!all.has(digest)) all.set(digest, new Set());
        all.get(digest)!.add(r.path + " / " + name);
      }
    }
    return [...all.entries()].filter(([, items]) => items.size > 1);
  }, [rows, visible]);
  if (!visible) return null;
  return (
    <section className="inventory">
      <div className="wrap">
        <button id="audit-all" onClick={scan} disabled={busy}>
          <ShieldCheck size={17} />
          {busy ? "…" : l("Audit library", "فحص المكتبة", "Проверить архивы")}
        </button>
        <button
          id="export-report"
          onClick={async () => {
            try {
              const dir = await open({ directory: true });
              if (dir) note(await invoke<string>("report", { dir }));
            } catch (e) {
              note(String(e));
            }
          }}
        >
          <FileDown size={17} />
          {l("Export report", "تصدير تقرير", "Сохранить отчёт")} · HTML + JSON
        </button>
      </div>
      {result && (
        <div role="status">
          {l("Checked", "تم فحص", "Проверено")} · {result.checked} /{" "}
          {l("Failed", "تالف أو مفقود", "Ошибки")} ·{" "}
          {Object.keys(result.failed).length}
          {rows
            .filter((r) => result.failed[r.job.id])
            .map((r) => (
              <p key={r.job.id}>
                <ProjectBadge identity={parseProjectIdentity(r.job.repo, r.job.hub)} l={l} compact /> · {displayReleaseTag(r.job.r.tag, l)} · {result.failed[r.job.id]}{" "}
                <button onClick={() => retry(r.job, true)}>
                  {l(
                    "Repair in new copy",
                    "إصلاح في نسخة جديدة",
                    "Восстановить копию",
                  )}
                </button>
              </p>
            ))}
        </div>
      )}
      <details>
        <summary>
          <Files size={16} />{" "}
          {l("Identical assets", "ملفات متطابقة", "Дубликаты")} ·{" "}
          {duplicates.length}
        </summary>
        {duplicates.map(([digest, items]) => (
          <article key={digest}>
            <code>{digest}</code>
            {[...items].map((f) => (
              <p key={f} dir="ltr">
                {f}
              </p>
            ))}
          </article>
        ))}
      </details>
    </section>
  );
}

const gradientKey = "archivist.gradient.v1";
function checked(raw: any, dir: string): Config {
  if (!raw || typeof raw !== "object" || Array.isArray(raw))
    throw Error("Invalid preset");
  const cfg = { ...defaults };
  for (const key of Object.keys(defaults) as (keyof Config)[]) {
    const value = raw[key];
    if (value === undefined) continue;
    if (
      typeof value !== typeof defaults[key] ||
      (typeof value === "number" && (!Number.isSafeInteger(value) || value < 0))
    )
      throw Error(key);
    if (
      key === "aliases" &&
      (!value ||
        Array.isArray(value) ||
        Object.values(value).some((a) => typeof a !== "string"))
    )
      throw Error(key);
    Object.assign(cfg, { [key]: value });
  }
  for (const mode of [cfg.engine, cfg.previousEngine])
    if (
      !["zip", "7zip", "winrar", "none", "7z", "tar.gz", "tar.xz"].includes(
        mode,
      )
    )
      throw Error("Archive engine");
  if (
    cfg.profile > 5 ||
    cfg.range > 6 ||
    cfg.parallel < 1 ||
    cfg.parallel > 6 ||
    cfg.lanes < 1 ||
    cfg.lanes > 6
  )
    throw Error("Invalid limits");
  for (const pattern of [cfg.pattern, cfg.exclude]) new RegExp(pattern);
  cfg.dir = dir;
  return cfg;
}
export function SettingsFile({ l, note }: Feedback) {
  const [pending, stage] = useState<any>();
  function download() {
    const { cfg, profiles, dark, limit } = store.getState();
    const json = JSON.stringify(
      {
        schema: 1,
        cfg,
        profiles,
        dark,
        limit,
        language: localStorage.archivistLanguage,
        gradient: localStorage.getItem(gradientKey),
      },
      null,
      2,
    );
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([json], { type: "application/json" }),
    );
    a.download = "Archivist-settings.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  async function read(file: File) {
    stage(undefined);
    try {
      if (file.size > 2 * 1024 * 1024) throw Error("2 MiB");
      const raw = JSON.parse(await file.text()),
        dir = store.getState().cfg.dir;
      if (
        raw.schema !== 1 ||
        typeof raw.dark !== "boolean" ||
        !["en", "ru", "ar"].includes(raw.language) ||
        !raw.profiles ||
        Array.isArray(raw.profiles) ||
        typeof raw.profiles !== "object"
      )
        throw Error("Invalid settings");
      const profiles = Object.fromEntries(
        Object.entries(raw.profiles)
          .filter(([name]) => !["__proto__", "constructor", "prototype"].includes(name))
          .map(([name, v]) => [name, checked(v, dir)]),
      );
      const cfg = checked(raw.cfg, dir);
      const limit = [1, 2, 3, 4, 6, 99999].includes(raw.limit) ? raw.limit : 1;
      let gradient: string | undefined;
      if (typeof raw.gradient === "string" && raw.gradient.length <= 512) {
        try {
          const parsedGrad = JSON.parse(raw.gradient);
          if (parsedGrad && typeof parsedGrad === "object" && !Array.isArray(parsedGrad)) {
            gradient = raw.gradient;
          }
        } catch {}
      }
      stage({
        cfg,
        profiles,
        dark: raw.dark,
        limit,
        language: raw.language,
        gradient,
      });
    } catch (e) {
      note(String(e));
    }
  }
  return (
    <details>
      <summary>
        {l("Settings and presets", "الإعدادات والقوالب", "Настройки и профили")}
      </summary>
      <p>
        {l(
          "Imports keep your destination, queue and accounts. Theme and language apply on restart.",
          "يحتفظ الاستيراد بمجلد الحفظ والطابور والحسابات. تُطبّق اللغة والألوان بعد إعادة التشغيل.",
          "Папка, очередь и аккаунты сохранятся. Цвет и язык после перезапуска.",
        )}
      </p>
      <div className="wrap">
        <button id="export-settings" onClick={download}>
          {l("Export", "تصدير", "Экспорт")}
        </button>
        <label className="button">
          {l("Import", "استيراد", "Импорт")}
          <input
            hidden
            id="import-settings"
            type="file"
            accept=".json"
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) read(f);
              e.target.value = "";
            }}
          />
        </label>
        {pending && (
          <button
            id="apply-settings"
            onClick={() => {
              const { language, gradient, ...settings } = pending;
              store.setState(settings);
              localStorage.archivistLanguage = language;
              if (typeof gradient === "string")
                localStorage.setItem(gradientKey, gradient);
              stage(undefined);
              note(l("Imported", "تم الاستيراد", "Импортировано"));
            }}
          >
            {l(
              "Replace settings and presets",
              "استبدال الإعدادات والقوالب",
              "Заменить настройки и профили",
            )}{" "}
            · {Object.keys(pending.profiles).length}
          </button>
        )}
      </div>
    </details>
  );
}
