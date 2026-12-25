import { useGradient } from "./GradientPicker";
import { TitleBar, Tray } from "./Chrome";
import { ru } from "./ru";
import {
  Github,
  SlidersHorizontal,
  FolderDown,
  PackageOpen,
  Shield,
  HardDrive,
  PanelLeft,
} from "lucide-react";
import React, { useState, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { desktopDir } from "@tauri-apps/api/path";
import { open } from "@tauri-apps/plugin-dialog";
import {
  QueryClient,
  QueryClientProvider,
  useMutation,
  useQuery,
} from "@tanstack/react-query";
import {
  getCoreRowModel,
  useReactTable,
  flexRender,
  ColumnDef,
} from "@tanstack/react-table";
import { create } from "zustand";
import { persist } from "zustand/middleware";
import { motion } from "motion/react";
import { Slot } from "@radix-ui/react-slot";
import {
  Archive,
  ArrowDownToLine,
  FolderOpen,
  History,
  Library,
  Layers,
  Settings,
  Plus,
  Sun,
  Moon,
  Search,
  Play,
  Pause,
  RotateCcw,
  ChevronDown,
  ShieldCheck,
  Trash2,
  ArrowUp,
  Download,
  FileUp,
  Globe,
  RefreshCw,
} from "lucide-react";
import { BarChart, Bar, Tooltip, ResponsiveContainer, XAxis } from "recharts";
import Papa from "papaparse";
import i18n from "i18next";
import { initReactI18next, useTranslation } from "react-i18next";
import "./style.css";
i18n.use(initReactI18next).init({
  lng: localStorage.archivistLanguage || "en",
  resources: {
    ar: { translation: {} },
    en: { translation: {} },
    ru: { translation: ru },
  },
});
type FileRow = {
  name: string;
  size: number;
  selected: boolean;
  source: boolean;
  digest: string;
  url: string;
};
type Rel = {
  tag: string;
  date: string;
  pre: boolean;
  latest: boolean;
  body: string;
  files: FileRow[];
};
type Plan = {
  repo: string;
  home: string;
  branch: string;
  free: number;
  existing: string[];
  releases: Rel[];
};
const defaults = {
  dir: "",
  profile: 3,
  range: 0,
  last: 5,
  from: "",
  until: "",
  min: "",
  max: "",
  pre: true,
  stable: "setup,portable,source",
  beta: "source",
  os: "windows",
  arch: "x64",
  pattern: "",
  exclude: "",
  template: "{ProjectName} v{Version}",
  custom: "",
  engine: "zip",
  speed: 0,
  parallel: 1,
  docs: true,
  links: true,
  skip: true,
  watch: 0,
  auto: false,
};
type Config = typeof defaults;
type Job = Config & {
  id: string;
  batch: string;
  name: string;
  r: Rel;
  ar: boolean;
  home: string;
  branch: string;
  repo: string;
};
type Row = {
  job: Job;
  state: string;
  time: number;
  root: string;
  error?: string;
  result?: {
    bytes: number;
    path: string;
    count: number;
    hashes: Record<string, string>;
  };
};
type Store = {
  cfg: Config;
  dark: boolean;
  profiles: Record<string, Config>;
  queue: Job[];
  watched: Record<string, Config>;
};
const store = create<Store>()(
  persist<Store>(
    () => ({ cfg: defaults, dark: true, profiles: {}, queue: [], watched: {} }),
    { name: "archivist-v1" },
  ),
);
const set = store.setState;
const bytes = (n: number) => {
  let k = 0;
  while (n >= 1024 && k < 4) {
    n /= 1024;
    k++;
  }
  return n.toFixed(k ? 1 : 0) + " " + ["B", "KB", "MB", "GB", "TB"][k];
};
const version = (x: string) => x.replace(/^v(?=\d)/i, "");
function nameOf(p: Plan, r: Rel, c: Config) {
  const project = p.repo.split("/")[1];
  const values: Record<string, string> = {
    ProjectName: project,
    Repository: project,
    Owner: p.repo.split("/")[0],
    Version: version(r.tag),
    Tag: r.tag,
    PublishDate: r.date.slice(0, 10),
    ReleaseType: r.pre ? "Pre-release" : "Stable",
    CustomName: c.custom || project,
  };
  return r.tag === "no-published-release"
    ? project + "-" + r.tag
    : c.template.replace(/\{(\w+)\}/g, (_, k) => values[k] ?? k);
}
function classify(a: FileRow) {
  const n = a.name.toLowerCase();
  if (a.source) return "source";
  if (/checksum|sha(256|512)|\.md5/.test(n)) return "hash";
  if (/\.(asc|sig)$/.test(n)) return "sig";
  if (/debug|symbols|\.pdb/.test(n)) return "debug";
  if (/delta|update|\.yml/.test(n)) return "update";
  if (/portable|standalone/.test(n)) return "portable";
  if (/setup|installer|\.(msi|msix|deb|rpm|pkg)$/.test(n)) return "setup";
  if (/\.(zip|7z|tar.gz)$/.test(n)) return "archive";
  return "unknown";
}
function select(p: Plan, c: Config, rows: Row[]) {
  const stable = p.releases.find((r) => !r.pre);
  const inc = c.pattern ? new RegExp(c.pattern, "i") : null,
    exc = c.exclude ? new RegExp(c.exclude, "i") : null;
  const eligible = p.releases.filter((r) => c.pre || !r.pre);
  return {
    ...p,
    releases: p.releases.map((r, i) => {
      const v = version(r.tag),
        date = r.date.slice(0, 10);
      const scope =
        c.profile < 2
          ? r === stable
          : [
              true,
              i !== 0,
              i === 0,
              r.latest,
              eligible.indexOf(r) < c.last,
              r === stable,
              false,
            ][c.range];
      const ok =
        scope &&
        (c.pre || !r.pre) &&
        (!c.from || date >= c.from) &&
        (!c.until || date <= c.until) &&
        (!c.min || v.localeCompare(c.min, "en", { numeric: true }) >= 0) &&
        (!c.max || v.localeCompare(c.max, "en", { numeric: true }) <= 0);
      const known = rows.filter(
        (h) =>
          h.state === "done" &&
          h.job.repo === p.repo &&
          h.job.r.tag === r.tag &&
          h.job.dir === c.dir,
      );
      return {
        ...r,
        files: r.files.map((a) => {
          const n = a.name,
            kind = classify(a);
          const os =
            c.os === "all" ||
            (
              {
                windows:
                  /(?<!dar)win(dows|32|64)?[-_.]|win64|\.(msi|msix|exe)$|win-x/i,
                linux: /linux|appimage|\.deb|\.rpm/i,
                mac: /mac|darwin|osx|\.dmg/i,
                android: /android|\.apk/i,
                ios: /ios|\.ipa/i,
              } as Record<string, RegExp>
            )[c.os]?.test(n);
          const arch =
            c.arch === "all" ||
            (
              {
                x64: /x64|amd64|x86_64|win64/i,
                x86: /x86(?!_64)|i[3-6]86|win32/i,
                arm64: /arm64|aarch64/i,
                arm32: /arm32|armv7/i,
                universal: /universal/i,
              } as Record<string, RegExp>
            )[c.arch]?.test(n);
          const types = (r.pre ? c.beta : c.stable).split(",");
          const match =
            c.profile === 0 || c.profile === 2
              ? !a.source
              : c.profile === 4
                ? a.source
                : types.includes(kind) &&
                  (a.source || ["hash", "sig"].includes(kind) || (os && arch));
          const done =
            c.skip &&
            known.some((h) =>
              h.job.r.files.some(
                (f) =>
                  f.selected &&
                  f.name === n &&
                  f.size === a.size &&
                  f.digest === a.digest &&
                  f.url === a.url,
              ),
            );
          return {
            ...a,
            selected: !!(
              ok &&
              !done &&
              !exc?.test(n) &&
              (r.tag === "no-published-release" || (inc ? inc.test(n) : match))
            ),
          };
        }),
      };
    }),
  };
}
const uid = () => crypto.randomUUID();
function enqueue(p: Plan, c: Config, ar: boolean) {
  const batch = uid();
  const jobs = p.releases
    .filter((r) => r.files.some((a) => a.selected))
    .map((r) => ({
      ...c,
      ar,
      batch,
      id: uid(),
      repo: p.repo,
      home: p.home,
      branch: p.branch,
      r,
      name: nameOf(p, r, c),
    }));
  set((s) => ({ queue: [...s.queue, ...jobs] }));
  return jobs.length;
}
function Button({
  asChild = false,
  ...props
}: React.ButtonHTMLAttributes<HTMLButtonElement> & { asChild?: boolean }) {
  const C = asChild ? Slot : "button";
  return <C {...props} />;
}
const qc = new QueryClient();
function App() {
  const { i18n: i } = useTranslation(),
    ar = i.language === "ar",
    t = (a: string, b: string) =>
      ar ? a : i.language === "ru" ? (ru[b] ?? b) : b;
  const { cfg: c, dark, profiles, queue, watched } = store();
  const gradient = useGradient(dark);
  const patch = (v: Partial<Config>) => {
    if (v.parallel !== undefined)
      v.parallel = Math.min(6, Math.max(1, v.parallel));
    set((s) => ({ cfg: { ...s.cfg, ...v } }));
    if (plan) {
      try {
        show(select(plan, { ...c, ...v }, rows));
      } catch (e) {
        note(String(e));
        show(undefined);
      }
    }
  };
  const [tab, go] = useState(0),
    [repo, input] = useState(""),
    [plan, show] = useState<Plan>(),
    [msg, note] = useState(""),
    [busy, running] = useState(""),
    [paused, pause] = useState(false),
    [expanded, expand] = useState(""),
    [label, title] = useState(""),
    [filter, search] = useState(""),
    [progress, update] = useState({
      id: "",
      file: "",
      done: 0,
      size: 0,
      rate: 0,
    });
  const hist = useQuery({
    queryKey: ["history"],
    queryFn: () => invoke<Row[]>("history"),
  });
  const lock = useRef(false),
    power = useRef(false);
  const [shutdown, setShutdown] = useState(false);
  const [updates, setUpdates] = useState<Record<string, string>>({});
  useEffect(() => {
    if (hist.isSuccess || hist.error)
      invoke<boolean>("smoke_mode").then(async (mode) => {
        if (!mode) return;
        const ok =
          hist.isSuccess &&
          document.querySelectorAll("aside button").length >= 6 &&
          !!document.querySelector("main input");
        await invoke("smoke_done", { ok });
      });
  }, [hist.isSuccess, hist.error]);
  const rows = hist.data || [];
  const analyze = useMutation({
    mutationFn: async () =>
      invoke<Plan>("analyze", { repo: repo.trim(), dir: c.dir }),
    onSuccess: (p) => {
      show(select(p, c, rows));
      note("");
    },
    onError: (e) => note(String(e)),
  });
  useEffect(() => {
    document.documentElement.dir = ar ? "rtl" : "ltr";
    document.documentElement.lang = i.language;
    localStorage.archivistLanguage = i.language;
  }, [i.language]);
  useEffect(() => {
    if (!c.dir) desktopDir().then((dir) => patch({ dir }));
    const un = listen<typeof progress>("progress", (e) => update(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);
  useEffect(() => {
    if (!queue.length || lock.current || !hist.isSuccess || paused) return;
    const job = queue[0];
    lock.current = true;
    running(job.id);
    const done = rows.some((h) => h.job.id === job.id && h.state === "done");
    (done ? Promise.resolve() : invoke("run_job", { job }))
      .catch((e) => {
        power.current = false;
        setShutdown(false);
        note(String(e));
      })
      .finally(async () => {
        await hist.refetch();
        lock.current = false;
        running("");
        set((s) => ({ queue: s.queue.filter((q) => q.id !== job.id) }));
        if (power.current && !store.getState().queue.length) {
          power.current = false;
          setShutdown(false);
          invoke("shutdown_after_queue").catch((e) => note(String(e)));
        }
      });
  }, [queue, busy, hist.isSuccess, paused]);
  async function check() {
    for (const [repo, config] of Object.entries(watched))
      try {
        const p = select(
          await invoke<Plan>("analyze", { repo, dir: config.dir }),
          { ...config, skip: true },
          rows,
        );
        const count = p.releases.filter((r) =>
          r.files.some((a) => a.selected),
        ).length;
        setUpdates((u) => ({
          ...u,
          [repo]:
            p.releases
              .filter((r) => r.files.some((a) => a.selected))
              .map((r) => r.tag)
              .join(" · ") || "✓",
        }));
        if (count) {
          note(
            repo +
              " · " +
              count +
              " " +
              t("إصدارات متاحة", "available releases"),
          );
          if (
            config.auto &&
            !store.getState().queue.some((j) => j.repo === repo)
          )
            enqueue(p, config, ar);
        }
      } catch (e) {
        note(String(e));
      }
  }
  useEffect(() => {
    if (c.watch > 0) {
      const id = setInterval(check, Math.max(5, c.watch) * 60000);
      return () => clearInterval(id);
    }
  }, [watched, c.watch, rows]);
  const nav = [
    t("تنزيل جديد", "New download"),
    t("قائمة الانتظار", "Queue"),
    t("المكتبة", "Library"),
    t("السجل", "History"),
    t("القوالب", "Presets"),
    t("الإعدادات", "Settings"),
  ];
  const icons = [FolderDown, Layers, Library, History, Archive, Settings];
  const modes = [
    t("آخر مستقر · جميع الملفات", "Latest stable · all assets"),
    t("آخر مستقر · ملفات محددة", "Latest stable · selective"),
    t("كل الإصدارات · جميع الملفات", "All releases · all assets"),
    t("كل الإصدارات · ملفات محددة", "All releases · selective"),
    t("المصدر فقط", "Source only"),
    t("مخصص", "Custom"),
  ];
  const ranges = [
    t("جميع الإصدارات", "All releases"),
    t("باستثناء الأحدث", "Exclude newest"),
    t("الأحدث زمنيًا", "Newest published"),
    "GitHub Latest",
    t("آخر عدد محدد", "Last N"),
    t("آخر مستقر", "Newest stable"),
    t("تحديد يدوي", "Manual"),
  ];
  const pick = (
    k: keyof Config,
    label: string,
    opts: string[],
    values?: string[],
  ) => (
    <label>
      {label}
      <select
        value={String(c[k])}
        onChange={(e) =>
          patch({ [k]: values ? e.target.value : +e.target.value })
        }
      >
        {opts.map((o, i) => (
          <option key={o} value={values?.[i] ?? i}>
            {o}
          </option>
        ))}
      </select>
    </label>
  );
  const field = (k: keyof Config, label: string, type = "text") => (
    <label>
      {label}
      <input
        dir="ltr"
        type={type}
        min={type === "number" ? 0 : undefined}
        value={String(c[k])}
        onChange={(e) =>
          patch({
            [k]:
              type === "number"
                ? Math.max(0, Math.floor(+e.target.value))
                : e.target.value,
          })
        }
      />
    </label>
  );
  const flag = (k: keyof Config, label: string) => (
    <label className="check">
      <input
        type="checkbox"
        checked={!!c[k]}
        onChange={() => patch({ [k]: !c[k] })}
      />
      {label}
    </label>
  );
  const folder = (
    <div className="line grow">
      {field("dir", t("مجلد الحفظ", "Destination"))}
      <button
        onClick={async () => {
          const dir = await open({ directory: true });
          if (dir) patch({ dir });
        }}
      >
        <FolderOpen size={17} />
        {t("استعراض", "Browse")}
      </button>
    </div>
  );
  const rules = (
    <details open={tab === 4}>
      <summary>
        {t("قواعد الملفات والتسمية", "File rules and naming")}{" "}
        <ChevronDown size={16} />
      </summary>
      <div className="grid3">
        {pick(
          "range",
          t("النطاق للقوالب المتعددة", "Multi-release scope"),
          ranges,
        )}
        {field("last", t("العدد", "Count"), "number")}
        {flag("pre", t("تضمين التجريبية", "Include pre-releases"))}
        {field("from", t("من", "From"), "date")}
        {field("until", t("إلى", "Until"), "date")}
        {field("min", t("أقل إصدار", "Minimum version"))}
        {field("max", t("أعلى إصدار", "Maximum version"))}
        {pick(
          "os",
          t("النظام", "Platform"),
          ["Windows", "Linux", "macOS", "Android", "iOS", t("الكل", "All")],
          ["windows", "linux", "mac", "android", "ios", "all"],
        )}
        {pick(
          "arch",
          t("المعمارية", "Architecture"),
          ["x64", "x86", "arm64", "arm32", "universal", "all"],
          ["x64", "x86", "arm64", "arm32", "universal", "all"],
        )}
      </div>
      {(["stable", "beta"] as const).map((k) => (
        <div key={k}>
          <h4>
            {k === "stable"
              ? t("المستقرة", "Stable")
              : t("التجريبية", "Pre-release")}
          </h4>
          <div className="wrap">
            {[
              "setup",
              "portable",
              "source",
              "archive",
              "hash",
              "sig",
              "debug",
              "update",
              "unknown",
            ].map((kind, m) => (
              <label key={kind} className="check">
                <input
                  type="checkbox"
                  checked={c[k].split(",").includes(kind)}
                  onChange={(e) =>
                    patch({
                      profile:
                        c.profile === 0
                          ? 1
                          : c.profile === 2 || c.profile === 4
                            ? 3
                            : c.profile,
                      [k]: e.target.checked
                        ? [c[k], kind].filter(Boolean).join(",")
                        : c[k]
                            .split(",")
                            .filter((x) => x !== kind)
                            .join(","),
                    })
                  }
                />
                {ar
                  ? [
                      "مثبّت",
                      "محمول",
                      "مصدر",
                      "أرشيف",
                      "بصمات",
                      "توقيعات",
                      "تصحيح",
                      "تحديث",
                      "غير مصنف",
                    ][m]
                  : t(kind, kind)}
              </label>
            ))}
          </div>
        </div>
      ))}
      <div className="grid2">
        {field(
          "pattern",
          t("استبدال قواعد الملفات بتعبير منتظم", "Override with regex"),
        )}
        {field("exclude", t("استبعاد بتعبير منتظم", "Exclude regex"))}
        {field("template", t("قالب التسمية", "Naming template"))}
        {field("custom", t("الاسم المخصص", "Custom name"))}
      </div>
      <small dir="ltr">
        {
          "{ProjectName} {Repository} {Owner} {Version} {Tag} {PublishDate} {ReleaseType} {CustomName}"
        }
      </small>
    </details>
  );
  const options = (
    <>
      <div className="grid2">
        {pick("profile", t("قالب التنزيل", "Download profile"), modes)}
        {pick(
          "engine",
          t("محرك الأرشفة", "Archive engine"),
          [
            t("ضغط مدمج · أفضل", "Built-in Zip · best"),
            "WinRAR",
            "7-Zip",
            t("مجلد فقط", "Folder only"),
          ],
          ["zip", "winrar", "7zip", "none"],
        )}
      </div>
      <div className="wrap">
        {flag("docs", t("التوثيق", "Documentation"))}
        {flag("links", t("الاختصارات", "Shortcuts"))}
        {flag("skip", t("تخطي المحفوظ", "Skip archived"))}
      </div>
      {rules}
    </>
  );
  const files =
    plan?.releases.flatMap((r) => r.files.filter((a) => a.selected)) || [];
  const size = files.reduce((n, a) => n + a.size, 0);
  function toggle(tag: string, index: number, on: boolean) {
    if (plan)
      show({
        ...plan,
        releases: plan.releases.map((r) =>
          r.tag !== tag
            ? r
            : {
                ...r,
                files: r.files.map((a, k) =>
                  index < 0 || index === k ? { ...a, selected: on } : a,
                ),
              },
        ),
      });
  }
  const cols: ColumnDef<Rel>[] = [
    {
      header: t("الإصدار", "Release"),
      cell: ({ row: { original: r } }) => (
        <div className="line">
          <input
            type="checkbox"
            checked={r.files.some((a) => a.selected)}
            onChange={(e) => toggle(r.tag, -1, e.target.checked)}
          />
          <button
            className="flat"
            onClick={() => expand(expanded === r.tag ? "" : r.tag)}
          >
            {r.tag} <ChevronDown size={14} />
          </button>
        </div>
      ),
    },
    {
      header: t("النوع", "Type"),
      cell: ({ row: { original: r } }) => (
        <em>
          {r.tag === "no-published-release"
            ? t("لقطة", "Snapshot")
            : r.pre
              ? t("تجريبي", "Preview")
              : t("مستقر", "Stable")}{" "}
          {r.latest ? "· Latest" : ""}
        </em>
      ),
    },
    {
      header: t("النشر", "Published"),
      cell: (x) => x.row.original.date.slice(0, 10),
    },
    {
      header: t("المحدد", "Selected"),
      cell: (x) =>
        x.row.original.files.filter((a) => a.selected).length +
        " / " +
        x.row.original.files.length,
    },
    {
      header: t("الحجم", "Size"),
      cell: (x) =>
        bytes(
          x.row.original.files
            .filter((a) => a.selected)
            .reduce((n, a) => n + a.size, 0),
        ),
    },
  ];
  const table = useReactTable({
    columns: cols,
    data: plan?.releases || [],
    getCoreRowModel: getCoreRowModel(),
  });
  async function batch(file: File) {
    try {
      const text = await file.text();
      const entries: { repo: string; profile?: string }[] = file.name.endsWith(
        ".json",
      )
        ? JSON.parse(text).map((x: any) =>
            typeof x === "string" ? { repo: x } : x,
          )
        : file.name.endsWith(".csv")
          ? Papa.parse<{ repo: string; profile: string }>(text, {
              header: true,
              skipEmptyLines: true,
            }).data
          : text
              .split(/\r?\n/)
              .filter(Boolean)
              .map((repo) => ({ repo }));
      for (const e of entries) {
        const cfg = profiles[e.profile || ""] || c;
        const p = await invoke<Plan>("analyze", { repo: e.repo, dir: cfg.dir });
        enqueue(select(p, cfg, rows), cfg, ar);
      }
      go(1);
    } catch (e) {
      note(String(e));
    }
  }
  function retry(j: Job, fresh = false) {
    invoke("control", { id: j.id, action: "resume" });
    const job = fresh ? { ...j, id: uid(), batch: uid() } : j;
    if (!queue.some((x) => x.id === job.id)) {
      set((s) => ({ queue: [...s.queue, job] }));
      go(1);
    }
  }
  const library = rows.filter(
    (h) =>
      h.state === "done" &&
      h.job.repo.toLowerCase().includes(filter.toLowerCase()),
  );
  const report = (h: Row) => (
    <article key={h.job.id}>
      <div className="line">
        <strong dir="ltr">
          {h.job.repo} · {h.job.r.tag}
        </strong>
        <em>
          {t(
            (
              { done: "مكتمل", failed: "فشل", active: "قيد التنفيذ" } as Record<
                string,
                string
              >
            )[h.state] || h.state,
            h.state,
          )}
        </em>
        <span className="grow" />
        {h.result && bytes(h.result.bytes)}
        {h.result && (
          <button
            onClick={() =>
              invoke<string>("audit", { id: h.job.id })
                .then((s) =>
                  note(s === "Verified" ? t("تم التحقق", "Verified") : s),
                )
                .catch((e) => note(String(e)))
            }
          >
            <ShieldCheck size={17} />
            {t("تحقق", "Audit")}
          </button>
        )}
        <button onClick={() => retry(h.job, !!h.result)}>
          <RotateCcw size={16} />
          {h.result ? t("نسخة جديدة", "Rebuild") : t("استئناف", "Resume")}
        </button>
      </div>
      <p dir="ltr">{h.result?.path || h.error || h.root}</p>
      <small>{new Date(h.time * 1000).toLocaleString()}</small>
    </article>
  );
  return (
    <div
      className={dark ? "app dark" : "app"}
      style={gradient.style}
      data-gradient={gradient.choice.id}
    >
      <TitleBar
        gradient={gradient}
        dark={dark}
        toggle={() => set({ dark: !dark })}
      />
      <aside>
        <div className="brand" dir="ltr">
          <div className="logo">
            <img src="/archivist.png" width={48} height={48} alt="" draggable={false} />
          </div>
          <div>
            Release
            <br />
            Archivist
          </div>
        </div>
        {nav.map((n, k) => {
          const I = icons[k];
          return (
            <React.Fragment key={k}>
              {(k === 0 || k === 4) && (
                <small>
                  {k === 0
                    ? t("مساحة العمل", "Workspace")
                    : t("التفضيلات", "Preferences")}
                </small>
              )}
              <button
                className={tab === k ? "active" : ""}
                key={n}
                onClick={() => go(k)}
              >
                <I size={18} />
                {n}
                {k === 1 && <em>{queue.length}</em>}
              </button>
            </React.Fragment>
          );
        })}
        <div className="grow" />
        <div className="seal">
          <ShieldCheck size={17} /> SHA-256
        </div>
      </aside>
      <main>
        <motion.div
          key={tab}
          initial={{ opacity: 0, y: 5 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <header>
            <h1>{nav[tab]}</h1>
            <span className="grow" />
            <span className="state">
              <i />
              {busy ? t("جارٍ التنزيل", "Downloading") : t("جاهز", "Ready")}
            </span>
          </header>
          {(msg || hist.error) && (
            <button className="notice" onClick={() => note("")}>
              {msg || String(hist.error)} ×
            </button>
          )}
          {tab === 0 && (
            <>
              <section className="source">
                <div className="line">
                  <label className="grow">
                    <Github size={17} />
                    {t(
                      "رابط المستودع أو صفحة الإصدارات",
                      "Repository or releases URL",
                    )}
                    <input
                      dir="ltr"
                      onKeyDown={(e) => {
                        if (
                          e.key === "Enter" &&
                          repo.trim() &&
                          !analyze.isPending
                        )
                          analyze.mutate();
                      }}
                      value={repo}
                      onChange={(e) => {
                        input(e.target.value);
                        show(undefined);
                      }}
                      placeholder="https://github.com/owner/repository"
                      onPaste={(e) => {
                        const list = e.clipboardData.getData("text");
                        if (list.trim().includes("\n")) {
                          e.preventDefault();
                          if (
                            confirm(
                              t(
                                "إضافة الروابط إلى طابور التنزيل؟",
                                "Queue pasted URLs?",
                              ),
                            )
                          )
                            batch(new File([list], "list.txt"));
                        }
                      }}
                    />
                  </label>
                  <button
                    className="primary"
                    disabled={!repo || analyze.isPending}
                    onClick={() => {
                      show(undefined);
                      analyze.mutate();
                    }}
                  >
                    <Search size={17} />
                    {analyze.isPending
                      ? t("جارٍ التحليل…", "Analyzing…")
                      : t("تحليل", "Analyze")}
                  </button>
                  <Button asChild>
                    <label
                      className="button"
                      role="button"
                      tabIndex={0}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ")
                          e.currentTarget.querySelector("input")?.click();
                      }}
                      title={t(
                        "استيراد وتنزيل قائمة",
                        "Import and download list",
                      )}
                    >
                      <FileUp size={18} />
                      {t("استيراد", "Import")}
                      <input
                        hidden
                        type="file"
                        accept=".txt,.csv,.json"
                        onChange={(e) => {
                          const f = e.target.files?.[0];
                          if (
                            f &&
                            confirm(
                              t("بدء تنزيل القائمة؟", "Start batch download?"),
                            )
                          )
                            batch(f);
                        }}
                      />
                    </label>
                  </Button>
                </div>
                {folder}
              </section>
              <section className="options">
                <h3>
                  <SlidersHorizontal size={17} />
                  {t("خيارات التنزيل", "Download options")}
                </h3>
                {options}
              </section>
              {plan ? (
                <section>
                  <div className="line">
                    <strong dir="ltr">{plan.repo}</strong>
                    <span className="grow" />
                    <button
                      onClick={() =>
                        set({ watched: { ...watched, [plan.repo]: c } })
                      }
                    >
                      {watched[plan.repo] ? "✓ " : ""}
                      {t("متابعة", "Watch")}
                    </button>
                    <button
                      onClick={() => {
                        try {
                          show(select(plan, c, rows));
                        } catch (e) {
                          note(String(e));
                        }
                      }}
                    >
                      <RefreshCw size={15} />
                      {t("تطبيق القواعد", "Apply rules")}
                    </button>
                  </div>
                  <p>
                    {plan.existing.some(
                      (x) =>
                        x.toLowerCase() ===
                        plan.repo.split("/")[1].toLowerCase(),
                    ) &&
                      t(
                        "سيُنشأ مجلد جديد لتفادي التعارض · ",
                        "A unique folder will be created · ",
                      )}
                    {plan.releases.length} {t("إصدار", "releases")} ·{" "}
                    {files.length} {t("ملف", "files")} · {bytes(size)}
                    {files.some((a) => a.source)
                      ? " + " + t("حجم المصدر غير معلوم", "source size unknown")
                      : ""}{" "}
                    · {t("المساحة التقديرية", "estimated space")}{" "}
                    {bytes(
                      size *
                        (c.engine === "none"
                          ? 1
                          : c.engine === "winrar"
                            ? 3
                            : 2),
                    )}{" "}
                    · {t("متاح", "free")} {bytes(plan.free)}
                  </p>
                  <table>
                    <thead>
                      {table.getHeaderGroups().map((g) => (
                        <tr key={g.id}>
                          {g.headers.map((h) => (
                            <th key={h.id}>
                              {String(h.column.columnDef.header)}
                            </th>
                          ))}
                        </tr>
                      ))}
                    </thead>
                    <tbody>
                      {table.getRowModel().rows.map((row) => {
                        const r = row.original;
                        return (
                          <React.Fragment key={r.tag}>
                            <tr>
                              {row.getVisibleCells().map((x) => (
                                <td key={x.id}>
                                  {flexRender(
                                    x.column.columnDef.cell,
                                    x.getContext(),
                                  )}
                                </td>
                              ))}
                            </tr>
                            {expanded === r.tag && (
                              <tr>
                                <td colSpan={5}>
                                  <strong>{nameOf(plan, r, c)}</strong>
                                  <p>{r.body.slice(0, 260)}</p>
                                  {r.files.map((a, k) => (
                                    <label className="check file" key={k}>
                                      <input
                                        type="checkbox"
                                        checked={a.selected}
                                        onChange={(e) =>
                                          toggle(r.tag, k, e.target.checked)
                                        }
                                      />
                                      <span className="grow" dir="ltr">
                                        {a.name}
                                      </span>
                                      <small>
                                        {t(
                                          {
                                            setup: "مثبّت",
                                            portable: "محمول",
                                            source: "مصدر",
                                            archive: "أرشيف",
                                            hash: "بصمة",
                                            sig: "توقيع",
                                            debug: "تصحيح",
                                            update: "تحديث",
                                            unknown: "غير مصنف",
                                          }[classify(a)],
                                          classify(a),
                                        )}{" "}
                                        · {a.size ? bytes(a.size) : "—"}
                                      </small>
                                    </label>
                                  ))}
                                </td>
                              </tr>
                            )}
                          </React.Fragment>
                        );
                      })}
                    </tbody>
                  </table>
                  <footer>
                    <button
                      className="primary"
                      disabled={!files.length || !c.dir}
                      onClick={() => {
                        enqueue(plan, c, ar);
                        go(1);
                      }}
                    >
                      <Download size={17} />
                      {t("بدء التنزيل", "Start download")} · {files.length}
                    </button>
                  </footer>
                </section>
              ) : (
                <article className="empty">
                  <Tray />
                  <div>
                    <strong>{t("معاينة الإصدارات", "Release preview")}</strong>
                    <p>
                      {t(
                        "أدخل الرابط واضغط على تحليل لمراجعة الملفات قبل التنزيل.",
                        "Enter a URL and analyze it to review files before download.",
                      )}
                    </p>
                  </div>
                </article>
              )}
            </>
          )}
          {tab === 1 && (
            <>
              <div className="line">
                <button
                  onClick={() => {
                    if (busy)
                      invoke("control", {
                        id: busy,
                        action: paused ? "resume" : "pause",
                      });
                    pause(!paused);
                  }}
                >
                  {paused ? <Play /> : <Pause />}
                  {paused ? t("استئناف", "Resume") : t("إيقاف مؤقت", "Pause")}
                </button>
              </div>
              {queue.length > 0 && (
                <label className="check">
                  <input
                    type="checkbox"
                    checked={shutdown}
                    onChange={(e) => {
                      power.current =
                        e.target.checked &&
                        confirm(
                          t(
                            "إيقاف تشغيل الحاسوب عند نجاح جميع التنزيلات؟ احفظ عملك أولًا.",
                            "Shut down the PC after the queue succeeds? Save your work first.",
                          ),
                        );
                      setShutdown(power.current);
                    }}
                  />
                  {t(
                    "إيقاف تشغيل الحاسوب بعد نجاح الطابور",
                    "Shut down after successful queue",
                  )}
                </label>
              )}
              {!queue.length && <p>{t("الطابور فارغ", "Queue empty")}</p>}
              {queue.map((j, k) => (
                <article key={j.id}>
                  <div className="line">
                    <strong>{j.name}</strong>
                    <span className="grow" />
                    {k > (busy ? 1 : 0) && (
                      <button
                        onClick={() => {
                          const q = [...queue];
                          q.splice(k, 1);
                          q.splice(busy ? 1 : 0, 0, j);
                          set({ queue: q });
                        }}
                      >
                        <ArrowUp />
                      </button>
                    )}
                    <button
                      onClick={() => {
                        power.current = false;
                        setShutdown(false);
                        if (j.id === busy) {
                          invoke("control", { id: j.id, action: "cancel" });
                          pause(false);
                        } else
                          set({ queue: queue.filter((x) => x.id !== j.id) });
                      }}
                    >
                      <Trash2 size={17} />
                    </button>
                  </div>
                  {j.id === busy && progress.id === busy && (
                    <>
                      <p dir="ltr">
                        {progress.file} · {bytes(progress.done)} ·{" "}
                        {bytes(progress.rate)}/s
                      </p>
                      <progress
                        max={progress.size || 1}
                        value={progress.size ? progress.done : undefined}
                      />
                    </>
                  )}
                </article>
              ))}
              {rows.slice(0, 3).map(report)}
            </>
          )}
          {tab === 2 && (
            <>
              <section>
                <button
                  onClick={async () => {
                    const root = await open({ directory: true });
                    if (root)
                      try {
                        const count = await invoke<number>("reindex", { root });
                        await hist.refetch();
                        note(t("تمت إعادة الفهرسة · ", "Reindexed · ") + count);
                      } catch (e) {
                        note(String(e));
                      }
                  }}
                >
                  <Library size={16} />
                  {t("إعادة فهرسة مجلد مشروع", "Reindex a project folder")}
                </button>
                <div className="line">
                  <strong>{t("المتابعة", "Watchlist")}</strong>
                  <button onClick={check}>
                    <RefreshCw size={15} />
                    {t("فحص الآن", "Check now")}
                  </button>
                </div>
                {Object.keys(watched).map((key) => (
                  <div className="line" key={key}>
                    {key} {updates[key]}
                    <button
                      onClick={() => {
                        input(key);
                        set({ cfg: watched[key] });
                        show(undefined);
                        go(0);
                      }}
                    >
                      <Download size={15} />
                    </button>
                    <button
                      onClick={() => {
                        const w = { ...watched };
                        delete w[key];
                        set({ watched: w });
                      }}
                    >
                      <Trash2 size={14} />
                    </button>
                  </div>
                ))}
              </section>
              <input
                placeholder={t("بحث في المكتبة", "Search library")}
                value={filter}
                onChange={(e) => search(e.target.value)}
              />
              {!library.length && (
                <article className="empty">
                  <Tray />
                  <strong>{t("لا توجد أرشيفات", "No archives yet")}</strong>
                </article>
              )}
              {library.map(report)}
            </>
          )}
          {tab === 3 && (
            <>
              {library.length > 0 && (
                <section dir="ltr">
                  <ResponsiveContainer width="100%" height={155}>
                    <BarChart
                      data={library.slice(0, 15).map((x) => ({
                        tag: x.job.r.tag,
                        MB: Math.round((x.result?.bytes || 0) / 1048576),
                      }))}
                    >
                      <XAxis dataKey="tag" />
                      <Bar dataKey="MB" fill="var(--marker)" radius={5} />
                      <Tooltip />
                    </BarChart>
                  </ResponsiveContainer>
                </section>
              )}
              {rows.length ? (
                rows.map(report)
              ) : (
                <p>{t("لا توجد عمليات بعد", "No operations yet")}</p>
              )}
            </>
          )}
          {tab === 4 && (
            <section>
              {options}
              <div className="line">
                <input
                  placeholder={t("اسم القالب", "Preset name")}
                  value={label}
                  onChange={(e) => title(e.target.value)}
                />
                <button
                  className="primary"
                  disabled={!label.trim()}
                  onClick={() => set({ profiles: { ...profiles, [label]: c } })}
                >
                  {t("حفظ", "Save")}
                </button>
              </div>
              {Object.entries(profiles).map(([name, cfg]) => (
                <div className="line" key={name}>
                  <button
                    onClick={() => {
                      set({ cfg });
                      go(0);
                      show(undefined);
                    }}
                  >
                    {name}
                  </button>
                  <button
                    onClick={() => {
                      const p = { ...profiles };
                      delete p[name];
                      set({ profiles: p });
                    }}
                  >
                    <Trash2 size={15} />
                  </button>
                </div>
              ))}
            </section>
          )}
          {tab === 5 && (
            <section>
              {folder}
              <div className="grid2">
                {field(
                  "speed",
                  t(
                    "حد السرعة بالكيلوبايت/ث · صفر بلا حد",
                    "Speed KB/s · 0 unlimited",
                  ),
                  "number",
                )}
                {field(
                  "parallel",
                  t("تنزيلات متزامنة · 1 إلى 6", "Concurrency · 1 to 6"),
                  "number",
                )}
                {field(
                  "watch",
                  t(
                    "الفحص بالدقائق أثناء التشغيل · صفر لإيقافه",
                    "Minutes while running · 0 off",
                  ),
                  "number",
                )}
                {flag(
                  "auto",
                  t(
                    "التنزيل التلقائي عند إضافة متابعة",
                    "Auto-download for new watches",
                  ),
                )}
              </div>
              <p>
                {t(
                  "تحفظ الإعدادات تلقائيًا. يتطلب الضغط الخارجي تثبيت البرنامج المختار في مجلد البرامج.",
                  "Preferences save automatically. External archivers must be installed in Program Files.",
                )}
              </p>
            </section>
          )}
        </motion.div>
      </main>
    </div>
  );
}
createRoot(document.getElementById("root")!).render(
  <QueryClientProvider client={qc}>
    <App />
  </QueryClientProvider>,
);
