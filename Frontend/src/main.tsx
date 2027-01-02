import { summarize, updateRateSample, type RateSample, type Transfer } from "./progress";
import { formatBytes, formatRate, formatDurationMs, formatDurationSeconds } from "./format";
import { parseProjectIdentity, platformOptionText, kindLabel } from "./identity";
import { ProjectBadge } from "./ProjectBadge";
import {
  SNAPSHOT_TAG,
  isSnapshotTag,
  displayReleaseTag,
  resolveProjectName,
  releaseOutputName,
} from "./naming";
import {
  defaultNavLayout,
  isDefaultNavLayout,
  loadNavLayout,
  resolveActiveNavKey,
  type NavLayout,
} from "./navigation";
import { TransferView, type TransferItem } from "./TransferView";
import { ProjectTabs } from "./ProjectTabs";
import { FolderCog, Files, PencilLine, Eye, CircleQuestionMark, LogOut, Info, SunMoon } from "lucide-react";
import { useContextMenu, editActions, type Action } from "./ContextMenu";
import { PanelLeft, ArrowDownAZ, ListX, X } from "lucide-react";
import { Hub, HubAccounts, migrate, isHub, type HubSpec } from "./Hub";
import Repository from "./Repository";
import { Watchlist } from "./Watchlist";
import { Integrity, SettingsFile } from "./LibraryTools";
import { Bell, Database, UserRound, Terminal } from "lucide-react";
export { store, select, enqueue, defaults };
export type { Config, Row, Job, Plan };
const suffix = (engine: string) =>
  engine === "none"
    ? ""
    : ["tar.gz", "tar.xz", "7z"].includes(engine)
      ? "." + engine
      : ".zip";
import { useGradient } from "./GradientPicker";
import { TitleBar, Tray } from "./Chrome";
import { ru } from "./ru";
import {
  GitBranch,
  Menu,
  PanelsTopLeft,
  SlidersHorizontal,
  FolderDown,
  PackageOpen,
  Shield,
  HardDrive,
  House,
} from "lucide-react";
import React, { useState, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { desktopDir } from "@tauri-apps/api/path";
import { open } from "@tauri-apps/plugin-dialog";
import {
  QueryClient,
  QueryClientProvider,
  useMutation,
  useQuery,
} from "@tanstack/react-query";
import {
  useTable,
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
import { ChartNoAxesCombined, BookOpen } from "lucide-react";
import Papa from "papaparse";
import i18n from "i18next";
import { initReactI18next, useTranslation } from "react-i18next";
import "./style.css";
import "./progress.css";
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
  direct?: boolean;
  tag: string;
  date: string;
  pre: boolean;
  latest: boolean;
  body: string;
  files: FileRow[];
};
const Catalog = React.lazy(() => import("./Catalog").then(mod => ({ default: mod.Catalog })));
const Accounts = React.lazy(() => import("./Accounts").then(mod => ({ default: mod.Accounts })));
const Developer = React.lazy(() => import("./Developer").then(mod => ({ default: mod.Developer })));
import { Performance } from "./Performance";
const Statistics = React.lazy(() => import("./Statistics"));
const Guide = React.lazy(() => import("./Guide"));
type SourceInfo = {
  files: number;
  bytes: number;
  estimated: number;
  largest: string;
  largest_bytes: number;
  largest_files: number;
};
type Plan = {
  source_info?: SourceInfo;
  latestOnly?: boolean;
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
  stable: "setup,portable,archive,unknown,source",
  includeStable: true,
  betaOS: "",
  flat: false,
  beta: "source",
  os: "windows",
  arch: "all",
  pattern: "",
  exclude: "",
  template: "{ProjectName} v{Version}",
  custom: "",
  engine: "none",
  previousEngine: "zip",
  eco: false,
  cacheMiB: 16,
  refreshMs: 350,
  reduceMotion: false,
  html: true,
  auditMinutes: 0,
  extensions: "",
  naming: "original",
  aliases: {} as Record<string, string>,
  speed: 0,
  parallel: 3,
  bandwidth: 0,
  lanes: 4,
  docs: true,
  links: true,
  skip: true,
  watch: 0,
  auto: false,
};
type Config = typeof defaults;
type Job = Config & {
  hub?: HubSpec;
  scheduled?: number;
  source_info?: SourceInfo;
  id: string;
  batch: string;
  name: string;
  r: Rel;
  ar: boolean;
  home: string;
  branch: string;
  repo: string;
};
type SummaryData = {
  startedAt: number;
  finishedAt: number;
  totalMs: number;
  transferMs: number;
  processingMs: number;
  pausedMs: number;
  transferredBytes: number;
  avgSpeedBps?: number | null;
  reusedBytes: number;
  importedOnly: boolean;
  outcome: string;
};
type Row = {
  hiddenLibrary?: boolean;
  hiddenHistory?: boolean;
  job: Job;
  state: string;
  time: number;
  root: string;
  folder?: string;
  error?: string;
  summary?: SummaryData;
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
  limit?: number;
  held?: string[];
  halted?: boolean;
  queue: Job[];
  watched: Record<string, Config>;
};
const store = create<Store>()(
  persist<Store>(
    () => ({ cfg: defaults, dark: true, profiles: {}, queue: [], watched: {} }),
    {
      name: "archivist-v1",
      partialize: (s) => ({ ...s, queue: [], held: [] }),
    },
  ),
);
type Sample = RateSample & {
  id: string;
  file: string;
  wait: number;
};
// Restored samples are display hints only. Rust checks the partial file before resuming.
type Checkpoint = Pick<Sample, "estimate" | "id" | "file" | "done" | "size">;
const samples = new Map<string, Sample>();
const progressListeners = new Set<() => void>();
const dirtyJobs = new Set<string>();
const meters = new Map<string,{version:number; notify:Set<()=>void>}>();
let checkpointVersion = 0;
let progressVersion = 0;
let progressTimer = 0;
let refreshMs = 350;
function notifyProgress() {
  progressVersion++;
  const changed = [...dirtyJobs];
  dirtyJobs.clear();
  for (const id of changed) {
    const meter = meters.get(id);
    if (meter) {
      meter.version++;
      for (const fn of meter.notify) fn();
    }
  }
  for (const fn of progressListeners) fn();
}
function subscribeProgress(fn: () => void) {
  progressListeners.add(fn);
  return () => {
    progressListeners.delete(fn);
  };
}
function scheduleProgressTick() {
  if (progressTimer) return;
  progressTimer = window.setTimeout(() => {
    progressTimer = 0;
    notifyProgress();
  }, document.hidden ? 2000 : refreshMs);
}
function useProgressTick() {
  return React.useSyncExternalStore(subscribeProgress, () => progressVersion);
}
function ProgressTabsHost(props: React.ComponentProps<typeof ProjectTabs>) {
  useProgressTick();
  return <ProjectTabs {...props} />;
}
function QueueLiveHost({ jobId, render }: { jobId?:string; render: () => React.ReactNode }) {
  const subscribe = React.useCallback((fn:()=>void)=>{
    if(!jobId) return subscribeProgress(fn);
    const meter = meters.get(jobId) ?? {version:0,notify:new Set<()=>void>()};
    meters.set(jobId,meter);
    meter.notify.add(fn);
    return ()=>{
      meter.notify.delete(fn);
      if(!meter.notify.size) meters.delete(jobId);
    };
  },[jobId]);
  React.useSyncExternalStore(subscribe,()=>jobId ? meters.get(jobId)?.version ?? 0 : progressVersion);
  return <>{render()}</>;
}
const set = store.setState;
const version = (x: string) => x.replace(/^v(?=\d)/i, "");
function projectName(repo: string, c: Config) {
  return resolveProjectName(repo, c);
}
function nameOf(p: Plan, r: Rel, c: Config) {
  return releaseOutputName(p.repo, r, c, defaults.template);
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
function platforms(c: Config, pre: boolean) {
  const value = pre ? (c.betaOS ?? (c.beta === "source" ? "" : c.os)) : c.os;
  return (value || "").split(",").filter(Boolean);
}
function select(p: Plan, c: Config, rows: Row[]) {
  const inc = c.pattern ? new RegExp(c.pattern, "i") : null,
    exc = c.exclude ? new RegExp(c.exclude, "i") : null;
  const extensions = (c.extensions || "")
    .toLowerCase()
    .split(/[,;\s]+/)
    .filter(Boolean)
    .map((x) => "." + x.replace(/^\*?\./, ""));
  const enabled = (r: Rel) => (r.pre ? c.pre : c.includeStable !== false);
  const eligible = p.releases.filter(enabled);
  const stable = eligible.find((r) => !r.pre);
  const recent = new Set(eligible.slice(0, Math.max(0, c.last)));
  const archived = new Map<string, Set<string>>();
  const identity = (f: FileRow) => JSON.stringify([f.name, f.size, f.digest, f.url]);
  if (c.skip) for (const h of rows) {
    if (h.hiddenLibrary || h.state !== "done" || h.job.repo.toLowerCase() !== p.repo.toLowerCase() || h.job.dir !== c.dir) continue;
    const files = archived.get(h.job.r.tag) ?? new Set<string>();
    for (const f of h.job.r.files) if (f.selected) files.add(identity(f));
    archived.set(h.job.r.tag, files);
  }
  return {
    ...p,
    releases: p.releases.map((r) => {
      const v = version(r.tag),
        date = r.date.slice(0, 10);
      const scope =
        c.profile < 2
          ? r === stable
          : [
              true,
              r !== eligible[0],
              r === eligible[0],
              r.latest,
              recent.has(r),
              r === stable,
              false,
            ][c.range];
      const ok =
        scope &&
        enabled(r) &&
        (!c.from || date >= c.from) &&
        (!c.until || date <= c.until) &&
        (!c.min || v.localeCompare(c.min, "en", { numeric: true }) >= 0) &&
        (!c.max || v.localeCompare(c.max, "en", { numeric: true }) <= 0);
      const known = archived.get(r.tag);
      const systems = platforms(c, r.pre);
      return {
        ...r,
        files: r.files.map((a) => {
          const n = a.name,
            kind = classify(a);
          const os = systems.some(
            (system) =>
              system === "all" ||
              (
                {
                  windows:
                    /(?<!dar)win(dows|32|64)?(?:[-_.]|$)|win64|\.(msi|msix|exe)$|win-x/i,
                  linux:
                    /linux|appimage|\.deb|\.rpm|flatpak|ubuntu|debian|fedora|\.snap$|\.pkg\.tar\.zst$/i,
                  mac: /mac|darwin|osx|\.(dmg|pkg)$/i,
                  android: /android|\.apk/i,
                  ios: /ios|\.ipa/i,
                } as Record<string, RegExp>
              )[system]?.test(n),
          );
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
          const done = known?.has(identity(a)) ?? false;
          return {
            ...a,
            selected: r.direct ? !done : (a.source && ok && !done) || !!(
              ok &&
              !done &&
              !exc?.test(n) &&
              (!extensions.length ||
                extensions.some((ext) => n.toLowerCase().endsWith(ext))) &&
              (inc
                ? inc.test(n)
                : match ||
                  (r.tag === "no-published-release" &&
                    (c.profile === 0 || c.profile === 2)))
            ),
          };
        }),
      };
    }),
  };
}
const uid = () => crypto.randomUUID();
function enqueue(p: Plan, c: Config, ar: boolean, scheduled=0, first=false) {
  const batch = uid();
  const jobs = p.releases
    .filter((r) => r.files.some((a) => a.selected))
    .map((r) => ({
      ...c,
      docs: true,
      html: true,
      ...(c.profile===4 ? {engine:"none",flat:false}:{}),
      links: true,
      ar,
      batch, scheduled,
      id: uid(),
      repo: p.repo,
      source_info: p.source_info,
      home: p.home,
      branch: p.branch,
      r,
      name: nameOf(p, r, c),
      project_name: projectName(p.repo, c),
    }));
  set((s) => ({ queue: first?[...jobs,...s.queue]:[...s.queue, ...jobs] }));
  return batch;
}
function Button({
  asChild = false,
  ...props
}: React.ButtonHTMLAttributes<HTMLButtonElement> & { asChild?: boolean }) {
  const C = asChild ? Slot : "button";
  return <C {...props} />;
}
const qc = new QueryClient();
// WebView refresh can replace the UI while the native transfer is still alive.
// Attach to that operation without running a second writer for the same job.
async function startTransfer(job: Job) {
  try {
    await invoke("run_job", { job, sourceEstimate: job.source_info?.estimated });
    return;
  } catch (error) {
    if (String(error) !== "Busy") throw error;
  }
  const id = job.id;
  const member = () => store.getState().queue.some((j) => j.id === id);
  if (!member()) return;
  const status = () => invoke<Pick<Row,"state"|"error"> | null>("job_status",{id});
  const saved = await status();
  if (!saved) throw Error("Missing active download");
  if (saved.state === "done") return;
  if (saved.state !== "active") throw Error(saved.error || saved.state);
  if (
    !store.getState().halted &&
    !(store.getState().held || []).includes(job.batch)
  )
    await invoke("control", { id, action: "resume" });
  while (member()) {
    await new Promise((resolve) => setTimeout(resolve, 1200));
    const row = await status();
    if (!row || row.state === "done") return;
    if (row.state !== "active") throw Error(row.error || row.state);
  }
}
function useIconHints() {
  useEffect(() => {
    const hint = document.createElement("div");
    hint.className = "icon-hint";
    hint.setAttribute("role", "tooltip");
    let current: HTMLElement | null = null;
    let timer = 0;
    let original = "";
    const hide = () => {
      clearTimeout(timer);
      hint.remove();
      if (current && original && !current.hasAttribute("title")) current.title = original;
      current = null;
      original = "";
    };
    const enter = (event: Event) => {
      const el = event.target instanceof Element
        ? event.target.closest<HTMLElement>("button,summary,[role=button],label.button") : null;
      if (el === current) return;
      hide();
      if (!el || !el.querySelector("svg,img")) return;
      const text = el.title || el.getAttribute("aria-label") || el.innerText.trim();
      if (!text || (el.innerText.trim() === text && !el.title && !el.closest(".folded aside"))) return;
      original = el.title;
      current = el;
      if (original) el.removeAttribute("title");
      timer = window.setTimeout(() => {
        if (!el.isConnected || !(el.matches(":hover") || el.matches(":focus-visible"))) return hide();
        const host = el.closest("dialog,.app");
        if (!host) return hide();
        hint.textContent = text;
        host.appendChild(hint);
        const r = el.getBoundingClientRect();
        const { offsetWidth: w, offsetHeight: h } = hint;
        hint.style.left = Math.max(6, Math.min(innerWidth - w - 6, r.left + (r.width - w) / 2)) + "px";
        hint.style.top = (r.bottom + h + 12 <= innerHeight ? r.bottom + 7 : Math.max(5, r.top - h - 7)) + "px";
      }, 280);
    };
    const leave = (e: Event) => {
      if (!(e instanceof MouseEvent && e.relatedTarget instanceof Node && current?.contains(e.relatedTarget))) hide();
    };
    const events: [string, EventListener][] = [
      ["pointerover", enter], ["focusin", enter], ["pointerout", leave],
      ["focusout", hide], ["pointerdown", hide], ["keydown", hide], ["scroll", hide],
    ];
    events.forEach(([name, fn]) => document.addEventListener(name, fn, true));
    window.addEventListener("blur", hide);
    return () => {
      hide();
      events.forEach(([name, fn]) => document.removeEventListener(name, fn, true));
      window.removeEventListener("blur", hide);
    };
  }, []);
}

function App() {
  useIconHints();
  const { i18n: i } = useTranslation(),
    ar = i.language === "ar",
    t = (a: string, b: string) =>
      ar ? a : i.language === "ru" ? (ru[b] ?? b) : b;
  const {
    cfg,
    dark,
    profiles,
    queue,
    watched,
    limit = 1,
    held = [],
    halted: paused = false,
  } = store();
  const pause = (halted: boolean) => set({ halted });
  const c = React.useMemo(
    () => ({ ...defaults, ...cfg, betaOS: platforms(cfg, true).join(",") }),
    [cfg],
  );
  const l = (en: string, arabic: string, russian: string) =>
    ar ? arabic : i.language === "ru" ? russian : en;
  const gradient = useGradient(dark);
  const patch = (v: Partial<Config>) => {
    if(v.profile===4){v.engine="none";v.flat=false;v.html=true}
    if (v.lanes !== undefined) v.lanes = Math.min(6, Math.max(1, v.lanes));
    if (v.parallel !== undefined)
      v.parallel = Math.min(24, Math.max(0, Math.trunc(v.parallel)));
    set((s) => ({ cfg: { ...s.cfg, ...v } }));
    if (plan?.latestOnly && v.profile !== undefined && v.profile >= 2) {
      show(undefined);
      note(l("Analyze again to load all releases.", "أعد التحليل لجلب كل الإصدارات.", "Повторите анализ для загрузки всех релизов."));
      return;
    }
    if (
      plan &&
      Object.keys(v).some(
        (key) =>
          ![
            "aliases",
            "naming",
            "previousEngine",
            "eco",
            "html",
            "auditMinutes",
            "flat",
            "engine",
            "speed",
            "bandwidth",
            "docs",
            "links",
            "parallel",
            "lanes",
            "watch",
            "auto",
            "template",
            "custom",
          ].includes(key),
      )
    ) {
      try {
        show(select(plan, { ...c, ...v }, rows));
      } catch (e) {
        note(String(e));
        show(undefined);
      }
    }
  };
  const [tab, go] = useState(-1),
    [repo, input] = useState(""),
    [plan, show] = useState<Plan>(),
    [msg, note] = useState(""),
    [active, running] = useState<string[]>([]),
    [focus, selectBatch] = useState(""),
    [fold, collapse] = useState(() => localStorage.getItem("fold") !== "0"),
    [menu, openMenu] = useState(false),
    [expanded, expand] = useState(""),
    [label, title] = useState(""),
    [visibleRows, showMore] = useState(25),
    [finalizing, pack] = useState<Record<string, boolean>>({}),
    [target, choose] = useState<{ job: Job; path: string; group?: Job[] } | null>(null);
  const optionsDialog=useRef<HTMLDialogElement>(null);
  const info = useRef<HTMLDialogElement>(null),
    removal = useRef<HTMLDialogElement>(null);
  const [paths, setWorkspace] = useState<Record<string, string>>({});
  const pendingDelete = useRef(new Set<string>());
  const busy = active.length > 0,
    packing = busy && active.every((id) => finalizing[id]);
  const batches = [...new Set(queue.map((j) => j.batch))];
  const [clock,tick]=useState(Date.now);
  const next=queue.reduce((min,j)=>j.scheduled&&j.scheduled>clock?Math.min(min,j.scheduled):min,Infinity);
  useEffect(()=>{
    if(Number.isFinite(next)){
      const id=setTimeout(()=>tick(Date.now()),Math.min(60000,Math.max(1,next-Date.now())));
      return()=>clearTimeout(id);
    }
  },[next,clock]);
  const firstJobs=new Map<string,Job>();
  for(const job of queue)if(!firstJobs.has(job.batch))firstJobs.set(job.batch,job);
  const allowed = batches.filter(id => {
    const first=firstJobs.get(id)!;
    return !held.includes(id)&&!(first.hub&&!first.r.files.length)&&(first.scheduled||0)<=clock;
  }).slice(0,limit);
  const frozen = (j: Job) => paused || !allowed.includes(j.batch);
  const mainPanel = useRef<HTMLElement>(null);
  useEffect(() => {
    mainPanel.current?.scrollTo(0, 0);
  }, [tab, focus]);
  function hold(batch: string) {
    const legacy=queue.find(j=>j.batch===batch&&j.hub&&!j.r.files.length);
    if(legacy){updateHub(legacy);return}
    set({
      held: held.includes(batch)
        ? held.filter((id) => id !== batch)
        : [...held, batch],
    });
  }
  useEffect(() => {
    void invoke("smart_launch").then(target => { if (target) go(2) });
  }, []);
  const menuTrigger = useRef<HTMLButtonElement>(null);
  const [section, setSection] = useState(-1);
  const [editor, setEditor] = useState<HTMLInputElement | HTMLTextAreaElement | null>(null);
  useEffect(() => {
    if (!menu) setEditor(null);
  }, [menu]);
  function navigate(k: number) {
    openMenu(false);
    selectBatch("");
    go(k);
  }
  function add() {
    review(undefined);source(0);when(0);schedule("");
    input("");
    show(undefined);
    note("");
    navigate(0);
  }
  useEffect(() => {
    if (!menu) return;
    const close = () => openMenu(false);
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") { close(); menuTrigger.current?.focus(); }
    };
    document.addEventListener("click", close);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("click", close);
      document.removeEventListener("keydown", key);
    };
  }, [menu]);
  const lang = i.language;
  const bytes = (n: number) => formatBytes(n, lang);
  useEffect(() => {
    void invoke("set_bandwidth",{kib:c.bandwidth||0}).catch(e=>note(String(e)));
  },[c.bandwidth]);
  useEffect(()=>{
    void invoke("metadata_budget",{mib:c.cacheMiB || 16}).catch(e=>console.warn(String(e)));
  },[c.cacheMiB]);
  useEffect(() => {
    refreshMs = Math.max(200, Math.min(1500, Number(c.refreshMs) || 350));
    if (!busy) return;
    const wake = () => {
      if (document.hidden) return;
      for (const id of meters.keys()) dirtyJobs.add(id);
      scheduleProgressTick();
    };
    document.addEventListener("visibilitychange", wake);
    const id = window.setInterval(wake, 2000);
    return () => {
      clearInterval(id);
      document.removeEventListener("visibilitychange", wake);
    };
  }, [busy, c.refreshMs]);
  const removeLabel = l("Remove", "إزالة", "Удалить");
  function ask(job: Job, path: string, group?: Job[]) {
    if (pendingDelete.current.size) return;
    choose({ job, path, group });
    removal.current?.showModal();
  }
  const [removing, setRemoving] = useState(false);
  const transfersInFlight = useRef(new Map<string, Promise<void>>());
  async function discard(files: boolean) {
    if (!target || pendingDelete.current.size) return;
    const jobs = target.group || [target.job];
    const removed = new Set<string>();
    let retained = false;
    const failures: string[] = [];
    setRemoving(true);
    power.current = false;
    setShutdown(false);
    for (const { id } of jobs) pendingDelete.current.add(id);
    try {
      // Mark the entire selection before cancelling. A queued sibling must not
      // start as soon as the active writer releases its batch slot.
      for (const { id } of jobs) {
        if (transfersInFlight.current.has(id))
          await invoke("control", { id, action: "cancel" });
      }
      await Promise.all(jobs.map(j => transfersInFlight.current.get(j.id)));
      for (const { id, name } of jobs) {
        try {
          const kept = await invoke<boolean>("remove_record", { id, files });
          retained ||= kept;
          removed.add(id);
        } catch (error) {
          failures.push(name + " · " + String(error));
        }
      }
    } catch (error) {
      failures.push(String(error));
    } finally {
      await hist.refetch();
      for (const { id } of jobs) pendingDelete.current.delete(id);
      set((s) => {
        const queue = s.queue.filter(j => !removed.has(j.id));
        const held = new Set(s.held || []);
        if (failures.length) held.add(target.job.batch);
        if (!queue.some(j => j.batch === target.job.batch)) held.delete(target.job.batch);
        return { queue, held: [...held] };
      });
      if (!failures.length && focus === target.job.batch &&
          !store.getState().queue.some(j => j.batch === focus)) selectBatch("");
      removal.current?.close();
      setRemoving(false);
    }
    note(failures.length ? l("Removal incomplete", "لم تكتمل الإزالة", "Удаление не завершено") + " · " + failures.join(" / ")
      : !files ? l("Removed from the list. Files kept.", "تمت الإزالة من القائمة واحتُفظ بالملفات.", "Запись удалена. Файлы сохранены.")
      : retained ? l("Download removed. Unverified or edited files were kept.", "تمت الإزالة مع الاحتفاظ بالملفات المعدّلة أو غير المثبتة الملكية.", "Загрузка удалена. Изменённые или непроверенные файлы сохранены.")
      : l("Removed the download and its files.", "تمت إزالة التنزيل وملفاته.", "Загрузка и её файлы удалены."));
  }
  function transfers(j: { id: string; batch: string; repo: string; source_info?: { estimated: number }; r: { files: { name: string; size: number; selected: boolean; source: boolean }[] } }, hint = 0): TransferItem[] {
    const isStopped = frozen(j as Job), isPacking = !!finalizing[j.id];
    const nowMono = performance.now();
    return j.r.files.filter(a => a.selected).map(a => {
      const p = samples.get(j.id + ":" + a.name);
      const stale = !p || nowMono - p.at >= 2500;
      const size = p?.size || a.size || (isPacking ? p?.done : 0) || 0;
      const activeDl = !isStopped && !isPacking && !stale && p?.state === "downloading";
      return {
        name: a.name,
        size,
        estimate: a.source ? p?.estimate || j.source_info?.estimated || hint : 0,
        done: isPacking ? size : p?.done || 0,
        rate: activeDl ? p.rate : 0,
        etaRate: activeDl ? p.etaRate : 0,
        state: isPacking ? "done" : p?.state === "downloading" && !isStopped && stale
          ? "waiting" : p?.state || "queued",
        wait: p && p.wait > 0 ? Math.max(0, p.wait - Math.floor((nowMono - p.at) / 1000)) : 0,
      };
    });
  }
  const unknownSize = l("Size not provided", "الحجم غير معلن", "Размер не указан");
  function largestGroup(summary: SourceInfo) {
    const percent = summary.bytes > 0 ? (100 * summary.largest_bytes / summary.bytes).toFixed(1) : null;
    return <span>
      <bdi dir="ltr">{summary.largest === "/" ? "/" : summary.largest + "/"}</bdi> ·{" "}
      {summary.largest_files} {l("files", "ملفًا", "файлов")} ·{" "}
      <bdi dir="ltr">{bytes(summary.largest_bytes)}{percent !== null && " (" + percent + "%)"}</bdi>
    </span>;
  }
  const estimatedSize = l("Estimated ZIP size · actual size may vary", "حجم ZIP تقديري وقد يختلف الحجم الفعلي", "Оценка размера ZIP · итог может отличаться");
  const approx = (n: ReturnType<typeof summarize>) => n.estimated ? "≈ " : "";
  function percentText(n: ReturnType<typeof summarize>) {
    return n.percent === null ? l("Streaming", "نقل مستمر", "Поток") :
      approx(n) + n.percent.toFixed(1) + "%";
  }
  function bar(n: ReturnType<typeof summarize>, label: string) {
    return <progress aria-label={label} max={100} value={n.percent ?? undefined}
      aria-valuetext={percentText(n)} className={n.estimated ? "forecast" : ""} />;
  }
  function sizeText(n: ReturnType<typeof summarize>) {
    if (n.unknown) return n.total && !n.estimated ? "≥ " + bytes(n.total) : unknownSize;
    return approx(n) + bytes(n.total);
  }
  function eta(n: ReturnType<typeof summarize>, stopped: boolean) {
    if (n.checking && n.remaining === 0) return l("Verifying", "جارٍ التحقق", "Проверка");
    if (n.remaining === 0) return "00:00:00";
    if (stopped) return l("Paused", "متوقف مؤقتًا", "Пауза");
    if (n.unknown) return l("Unknown size","الحجم غير معروف","Размер неизвестен");
    return n.seconds === null ? l("Waiting for data","بانتظار البيانات","Ожидание данных") :
      "≈ " + formatDurationSeconds(n.seconds);
  }
  const sampleHintForBatch = (pending: readonly { id: string; r: { files: { name: string; selected: boolean; source: boolean }[] } }[]) => {
    let hint = 0;
    for (const job of pending) for (const a of job.r.files) {
      if (!a.source || !a.selected) continue;
      const sample = samples.get(job.id + ":" + a.name);
      const found = sample?.size || sample?.estimate;
      if (found) hint = found;
    }
    return hint;
  };
  function overview() {
    const pending = queue.filter(j => focus?j.batch === focus:matches(j));
    if (!pending.length) return null;
    const ids = new Set(pending.map(j => j.id)), groups = new Set(pending.map(j => j.batch));
    const completed = rows.filter(h => h.state === "done" && groups.has(h.job.batch) && !ids.has(h.job.id));
    if (pending.length + completed.length < 2) return null;
    const hints = new Map<string, number>();
    for (const batch of groups) {
      const hint = sampleHintForBatch(pending.filter(j => j.batch === batch));
      if (hint) hints.set(batch, hint);
    }
    const parts: Transfer[] = pending.flatMap(j => transfers(j, hints.get(j.batch)));
    for (const h of completed) {
      const size = h.result?.bytes || 0;
      parts.push({ size, done: size, rate: 0, state: "done" });
    }
    const n = summarize(parts);
    const blocked = paused || pending.some(j => held.includes(j.batch));
    const label = focus ? l("Project downloads","تنزيلات المشروع","Загрузки проекта") :
      l("Active and queued projects","المشاريع النشطة والمنتظرة","Активные и ожидающие проекты");
    return <section className="metrics queue-summary">
      <div className="line"><strong>{label}</strong><bdi>{percentText(n)}</bdi>
        <span className="grow"/><bdi dir="ltr">{bytes(n.done)} / {sizeText(n)}</bdi>
      </div>
      {bar(n,label)}
      <div className="line"><span>{l("Download time left","وقت التنزيل المتبقي","Осталось до загрузки")} <bdi>{eta(n,blocked)}</bdi></span>
        <span className="grow"/><bdi dir="ltr">{formatRate(n.rate, lang)}</bdi></div>
      {n.estimated && <small>{estimatedSize}</small>}
    </section>;
  }
  function meter(j: Job) {
    const isStopped = frozen(j), isPacking = !!finalizing[j.id];
    const list = transfers(j);
    return (
      <TransferView
        jobId={j.id}
        jobName={j.name}
        engine={j.engine}
        items={list}
        paused={isStopped}
        packing={isPacking}
        lang={lang}
        l={l}
        t={t}
        unknownSize={unknownSize}
        estimatedSize={estimatedSize}
        sourceDetail={
          j.source_info ? (
            <span>
              {l("Full snapshot", "لقطة كاملة", "Полный снимок")} · {j.source_info.files} {l("files", "ملفًا", "файлов")} ·{" "}
              {largestGroup(j.source_info)}
            </span>
          ) : undefined
        }
      />
    );
  }
  const hist = useQuery({
    queryKey: ["history"],
    queryFn: async ({signal}) => {
      const rows: Row[] = [];
      let before: string|null = null;
      do {
        signal.throwIfAborted();
        const page: {rows: Row[]; next:string|null} = await invoke("history_page",{before});
        rows.push(...page.rows);
        before=page.next;
      } while(before!==null);
      return rows;
    },
  });
  const lock = useRef(new Set<string>()),
    suspended = useRef(new Set<string>()),
    power = useRef(false);
  const [mode,source]=useState(0),[scope,platform]=useState(0),[previous,review]=useState<Job>();
  const [account,setAccount]=useState(localStorage.hubAccount||"");
  const [timing,when]=useState(0),[date,schedule]=useState("");
  const [explorer,explore]=useState("");
  const scheduled=timing===2?new Date(date).getTime():0;
  const hfMode=mode===2||(!mode&&isHub(repo));
  const matches=(job:Job)=>scope===0||(scope===2)===!!job.hub;
  function updateHub(j:Job){
    when(0);schedule("");
    review(j);source(2);input(!j.r.files.length?j.home+"/tree/"+encodeURIComponent(j.hub!.revision):j.home);show(undefined);patch({dir:j.dir});navigate(0);
  }
  function queueHub(job:Job){
    if(timing===2&&!(scheduled>Date.now())){note(l("Choose a future time","اختر وقتًا لاحقًا","Укажите будущее время"));return false}
    set(s=>{
      const replaced=previous?.hub&&!previous.r.files.length&&tab===0?previous.id:"";
      const rest=s.queue.filter(j=>j.id!==replaced);
      return {queue:timing===1?[{...job,scheduled},...rest]:[...rest,{...job,scheduled}],held:s.held?.filter(b=>b!==replaced)};
    });
    platform(0);showProject(job.batch);when(0);schedule("");review(undefined);return true;
  }
  function changeAccount(n:string){setAccount(n);localStorage.hubAccount=n}
  useEffect(()=>{if(account)invoke<string[]>("hub_api",{action:"accounts",request:{}})
    .then(users=>{if(!users.includes(account)&&localStorage.hubAccount===account)changeAccount("")}).catch(e=>note(String(e)))},[]);
  const [shutdown, setShutdown] = useState(false);
  useEffect(() => {
    if (hist.isSuccess || hist.error)
      invoke<boolean>("smoke_mode").then(async (mode) => {
        if (!mode) return;
        const ok =
          hist.isSuccess &&
          document.querySelectorAll("aside button").length >= 4 &&
          !!document.querySelector(".landing button");
        await invoke("smoke_done", { ok });
      });
  }, [hist.isSuccess, hist.error]);
  const rows = hist.data || [];
  const projectJobs = focus ? [...new Map([
    ...rows.filter(h => !h.hiddenHistory && h.job.batch === focus).reverse().map(h => h.job),
    ...queue.filter(j => j.batch === focus),
  ].map(j => [j.id, j] as const)).values()] : [];


  const [logPage,setLogPage]=useState(0);
  useEffect(()=>setLogPage(0),[tab,scope]);
  const historyRows = React.useMemo(() => rows.filter((r) => !r.hiddenHistory), [rows]);
  const logRows=React.useMemo(()=>tab===13 ? historyRows.filter(r=>scope===0||(scope===2)===!!r.job.hub) : [],[historyRows,tab,scope]);
  const logPages=Math.max(1,Math.ceil(logRows.length/100));
  const pageIndex=Math.min(logPage,logPages-1);
  const completed=React.useMemo(()=>rows.filter(r=>r.state==="done"&&r.job.hub).map(r=>r.job),[hist.data]);
  const libraryRows = React.useMemo(() => rows.filter((r) => !r.hiddenLibrary), [rows]);
  useEffect(() => {
    const resetPreview = () => {
      ++previewRevision.current;
      analyze.reset();
      show(undefined);
      note("");
    };
    window.addEventListener("archivist-identity", resetPreview);
    const failure = (e: Event) => note((e as CustomEvent).detail);
    window.addEventListener("journal-error", failure);
    return () => {
      window.removeEventListener("archivist-identity", resetPreview);
      window.removeEventListener("journal-error", failure);
    };
  }, []);
  const orphaned = rows.filter(
    (row) => row.state === "active" && !queue.some((j) => j.id === row.job.id),
  );

  const previewRevision = useRef(0);
  const analyze = useMutation({
    mutationFn: async (_revision: number) => {
      const input = repo.trim(), dir = c.dir, latestOnly = c.profile < 2;
      const p = await invoke<Plan>("analyze", { repo: input, dir, latestOnly });
      return { p, input, dir, latestOnly };
    },
    onSuccess: ({ p, input, dir, latestOnly }, revision) => {
      if (revision !== previewRevision.current) return;
      if (repo.trim() !== input || c.dir !== dir || (latestOnly && c.profile >= 2)) return;
      p.latestOnly = latestOnly;
      try {
        showMore(25);
        show(select(p, c, rows));
      } catch (e) {
        note(String(e));
        return;
      }
      note("");
    },
    onError: (e, revision) => {
      if (revision !== previewRevision.current) return;
      const quota = /^quota-until:(\d+)$/.exec(String(e));
      if (!quota) return note(String(e));
      const reset = new Date(Number(quota[1]) * 1000).toLocaleString(i.language);
      note(l(
        `GitHub request limit reached. Retry after ${reset}, switch accounts or paste a public release file URL.`,
        `بلغت حد طلبات GitHub. أعد المحاولة بعد ${reset} أو بدّل الحساب أو الصق رابط ملف إصدار عام.`,
        `Лимит запросов GitHub исчерпан. Повторите после ${reset}, смените аккаунт или вставьте ссылку на публичный файл релиза.`,
      ));
    },
  });
  useEffect(() => {
    document.documentElement.dir = ar ? "rtl" : "ltr";
    document.documentElement.lang = i.language;
    localStorage.archivistLanguage = i.language;
  }, [i.language]);
  useEffect(() => {
    if (!c.dir) desktopDir().then((dir) => patch({ dir }));
    const updateSample = (p:Sample) => {
      const key = p.id + ":" + p.file, at = performance.now(), prev = samples.get(key);
      const updated = updateRateSample(prev, p, at);
      dirtyJobs.add(p.id);
      checkpointVersion++;
      samples.set(key, {
        ...updated,
        id: p.id,
        file: p.file,
        wait: p.wait || 0,
      });
      scheduleProgressTick();
    };
    const un=listen<Sample>("progress",e=>updateSample(e.payload));
    const batch=listen<Sample[]>("progress-batch",e=>e.payload.forEach(updateSample));
    const work = listen<{ id: string; folder: string }>("workspace", (e) =>
      setWorkspace((old) => ({ ...old, [e.payload.id]: e.payload.folder })),
    );
    const phase = listen<{ id: string }>("phase", (e) =>
      pack((old) => ({ ...old, [e.payload.id]: true })),
    );
    return () => {
      work.then((f) => f());
      phase.then((f) => f());
      un.then((f) => f());
      batch.then((f)=>f());
      if (progressTimer) {
        clearTimeout(progressTimer);
        progressTimer = 0;
      }
    };
  }, []);
  useEffect(() => {
    if (!hist.isSuccess) return;
    for (const job of queue) {
      const id = job.id;
      if (pendingDelete.current.has(id)) continue;
      if (lock.current.has(id)) {
        if (
          !finalizing[id] &&
          frozen(job) !== suspended.current.has(id)
        ) {
          const stop = frozen(job);
          if (stop) suspended.current.add(id);
          else suspended.current.delete(id);
          invoke("control", { id, action: stop ? "pause" : "resume" }).catch(
            (e) => note(String(e)),
          );
        }
        continue;
      }
      if ((job.hub&&!job.r.files.length) || frozen(job) || queue.find((q) => q.batch === job.batch) !== job)
        continue;
      lock.current.add(id);
      running((old) => [...old, id]);
      const done = rows.some((h) => h.job.id === job.id && h.state === "done");
      const worker = (done ? Promise.resolve() : startTransfer(job))
        .catch((e) => {
          power.current = false;
          setShutdown(false);
          if (!pendingDelete.current.has(job.id))
            note(
              String(e).includes("Cancelled")
                ? l(
                    "Stopped · resume from History",
                    "توقف التنزيل، ويمكن استئنافه من السجل",
                    "Остановлено · продолжите из истории",
                  )
                : String(e),
            );
        })
        .finally(async () => {
          await hist.refetch();
          transfersInFlight.current.delete(id);
          suspended.current.delete(id);
          if (!pendingDelete.current.has(id)) set((s) => ({
            queue: s.queue.filter((q) => q.id !== id),
            held: s.queue.some((q) => q.batch === job.batch && q.id !== id)
              ? s.held
              : s.held?.filter((b) => b !== job.batch),
          }));
          lock.current.delete(id);
          running((old) => old.filter((v) => v !== id));
          pack((old) => ({ ...old, [id]: false }));
          for (const [key, value] of samples)
            if (value.id === id) samples.delete(key);
          if (power.current && !store.getState().queue.length) {
            power.current = false;
            setShutdown(false);
            invoke("shutdown_after_queue").catch((e) => note(String(e)));
          }
        });
      transfersInFlight.current.set(id, worker);
    }
  }, [queue, limit, held, hist.isSuccess, paused, clock]);
  const nav = [
    t("تنزيل جديد", "New Download"),
    t("قائمة الانتظار", "Queue"),
    t("المكتبة", "Library"),
    t("السجل", "History"),
    t("القوالب", "Presets"),
    t("الإعدادات", "Settings"),
    l("Repositories", "المستودعات", "Репозитории"),
    l("GitHub Watchlist", "متابعة GitHub", "Наблюдение GitHub"),
    l("Accounts", "الحسابات", "Аккаунты"),
    l("Developer Tools", "أدوات المطور", "Инструменты"),
    l("Statistics", "الإحصائيات", "Статистика"),
    l("User Guide", "دليل الاستخدام", "Руководство"),
    l("Hub Explorer","مستكشف المنصة","Обзор Hub"),
    l("Logs","سجل الأحداث","Журнал"),
    l("Reports","التقارير","Отчёты"),
    l("Navigation","التنقل","Навигация"),
    l("Hugging Face Watchlist", "متابعة Hugging Face", "Наблюдение Hugging Face"),
    l("Project Repair","إصلاح المشاريع","Восстановление проектов"),
    l("Project Update","تحديث المشاريع","Обновление проектов"),
  ];
  const toggleSidebarLabel = l("Toggle Sidebar", "طي أو توسيع الشريط", "Свернуть или развернуть панель");
  const icons = [
    FolderDown,
    Layers,
    Library,
    History,
    Archive,
    Settings,
    Database,
    Bell,
    UserRound,
    Terminal,
    ChartNoAxesCombined,
    BookOpen,
    Globe, Terminal, ChartNoAxesCombined, Menu, Bell, FolderCog, RefreshCw,
  ];
  // Tab visibility never mutates the scheduler or persisted download jobs.
  const [repairRoot,setRepairRoot]=useState("");
  const [keepRepair,keep]=useState(()=>!!localStorage.getItem("codera.pendingScan.v1"));
  useEffect(()=>{if(tab===17)keep(true)},[tab]);
  const [hiddenTabs, hideTabs] = useState<string[]>([]);
  const [alphabetic, sortSidebar] = useState(localStorage.sidebarOrder === "alpha");
  const activity=l("Activity","النشاط","Активность");
  const shortWatch=l("Watchlist","المتابعة","Наблюдение");
  const labelFor=(k:number)=>k===3?activity:(k===7||k===16)?shortWatch:nav[k];
  const sidebar = (keys: number[]) => alphabetic
    ? [...keys].sort((a, b) => labelFor(a).localeCompare(labelFor(b), i.language))
    : keys;
  const sections=[t("مساحة العمل","Workspace"),"GitHub","Hugging Face",t("التفضيلات","Preferences")];
  const [layout,arrange]=useState<NavLayout>(()=>loadNavLayout(localStorage.coderaNav));
  useEffect(()=>{localStorage.coderaNav=JSON.stringify(layout)},[layout]);
  const toggleKey=(list:number[],id:number)=>list.includes(id)?list.filter(k=>k!==id):[...list,id];
  const subgroups=[[3,10,13,14],[5,8,4,15]];
  const subnav=subgroups.find(g=>g.includes(tab));
  const activeNavKey=resolveActiveNavKey(tab,layout,subgroups);
  const restoreDefaultNav=()=>{
    arrange(defaultNavLayout());
    localStorage.fold = "1";
    collapse(true);
    sortSidebar(false);
    localStorage.sidebarOrder="default";
  };
  const sectionButton=(idx:number)=><button className="platform-heading" title={fold?sections[idx]:undefined} aria-label={sections[idx]} aria-expanded={!layout.closed.includes(idx)}
    onClick={()=>arrange(prev=>({...prev,closed:toggleKey(prev.closed,idx)}))}>
    {idx===0&&<PanelsTopLeft size={15} aria-hidden/>}{idx===1&&<GitBranch size={15} aria-hidden/>}{idx===2&&<span className="section-emoji" aria-hidden>🤗</span>}{idx===3&&<SlidersHorizontal size={15} aria-hidden/>}
    <span className="section-label">{sections[idx]}</span><span className="section-toggle" aria-hidden>{layout.closed.includes(idx)?"＋":"−"}</span></button>;
  const choice=(items:string[],selected:number,change:(n:number)=>void)=><div className="platforms">
    {items.map((n,k)=><button key={n} aria-pressed={k===selected} onClick={()=>change(k)}>{n}</button>)}</div>;
  const delivery=<div className="wrap controls">
    <select aria-label={nav[1]} value={timing} onChange={e=>when(+e.target.value)}>
      <option value={0}>{l("In queue order","حسب ترتيب الطابور","По очереди")}</option>
      <option value={1}>{l("Prioritize now","تقديم الآن","В начало")}</option>
      <option value={2}>{l("Schedule","جدولة","Запланировать")}</option>
    </select>
    {timing===2&&<><input type="datetime-local" value={date} onChange={e=>schedule(e.target.value)}/>
      <small>{l("Local time · while the app is open","توقيت الجهاز أثناء تشغيل التطبيق","Местное время при открытом приложении")}</small></>}
  </div>;
  const visibleTabs = [...new Set([...batches, ...(focus ? [focus] : [])])]
    .filter(id => !hiddenTabs.includes(id) || id === focus);
  function showProject(id: string) {
    hideTabs(prev => prev.filter(key => key !== id));
    selectBatch(id);
    go(1);
  }
  function closeTabs(ids: string[]) {
    hideTabs(prev => [...new Set([...prev.filter(id => batches.includes(id)), ...ids.filter(id => batches.includes(id))])]);
    if (ids.includes(focus)) navigate(1);
  }
  const context = useContextMenu(l, () => openMenu(false));
  const menuGroups: [Action[0], string, Action[]][] = menu ? [
    [Files, l("File", "ملف", "Файл"), [
      [FileUp, nav[0], () => navigate(0)],
      [Settings, nav[5], () => navigate(5)],
      [LogOut, l("Exit", "خروج", "Выход"), () => void getCurrentWindow().close()],
    ]],
    [PencilLine, l("Edit", "تحرير", "Правка"), editor?.isConnected
      ? editActions(editor, l, note) : editActions(null, l, note)],
    [Eye, l("View", "عرض", "Вид"), [
      [House, l("Home", "الرئيسية", "Главная"), () => navigate(-1)],
      [PanelLeft, toggleSidebarLabel, () => {
        localStorage.fold = fold ? "0" : "1"; collapse(!fold);
      }],
      [SunMoon, dark ? l("Light Theme", "المظهر الفاتح", "Светлая тема")
        : l("Dark Theme", "المظهر الداكن", "Тёмная тема"), () => set({ dark: !dark })],
    ]],
    [CircleQuestionMark, l("Help", "مساعدة", "Справка"), [
      [BookOpen, nav[11], () => navigate(11)],
      [Info, l("Information", "معلومات البرنامج", "О программе"), () => info.current?.showModal()],
    ]],
  ] : [];
  const hit = context.target;
  const project = hit?.closest<HTMLElement>("[data-project]")?.dataset.project;
  const actions: Action[] = [];
  let heading = "";
  if (hit?.closest("aside") || hit?.closest(".tools .fold")) {
    heading = t("مساحة العمل", "Workspace");
    const order = (alpha: boolean) => {
      if (!alpha) restoreDefaultNav();
      else {
        localStorage.sidebarOrder = "alpha";
        sortSidebar(true);
      }
    };
    actions.push(
      [PanelLeft, toggleSidebarLabel, () => {
        localStorage.fold = fold ? "0" : "1"; collapse(!fold);
      }],
      [ArrowDownAZ, l("Sort Alphabetically","ترتيب أبجدي","По алфавиту"), () => order(true), alphabetic],
      [RotateCcw, l("Restore Default Order","استعادة الترتيب الافتراضي","Исходный порядок"), () => order(false), !alphabetic && isDefaultNavLayout(layout)]
    );
  } else if (project && (batches.includes(project) || focus === project)) {
    const jobs = queue.filter(j => j.batch === project);
    const refJob = jobs[0] || rows.find(h => h.job.batch === project)?.job;
    heading = refJob ? platformOptionText(parseProjectIdentity(refJob.repo, refJob.hub), l) : nav[1];
    actions.push([FolderOpen, l("Open project tab","فتح تبويب المشروع","Открыть вкладку проекта"), () => showProject(project)]);
    if (jobs.length) actions.push([
      held.includes(project) ? Play : Pause,
      held.includes(project) ? l("Resume project","استئناف المشروع","Продолжить проект") :
        l("Pause project","إيقاف المشروع مؤقتًا","Приостановить проект"),
      () => hold(project), paused || jobs.some(j => finalizing[j.id])
    ]);
    if (hit?.closest(".tabs")) {
      const others = visibleTabs.filter(id => id !== project);
      actions.push(
        [X, l("Close tab","إغلاق التبويب","Закрыть вкладку"), () => closeTabs([project])],
        [ListX, l("Close other tabs","إغلاق التبويبات الأخرى","Закрыть остальные вкладки"),
          () => { closeTabs(others); showProject(project); }, !others.length]
      );
    }
  } else if (hit?.closest(".tabs")) {
    heading = nav[1];
    actions.push(
      [Plus, nav[0], add],
      [Layers, l("Show all projects","عرض كل المشاريع","Все проекты"), () => navigate(1)],
      [ListX, l("Close project tabs","إغلاق تبويبات المشاريع","Закрыть вкладки проектов"), () => closeTabs(visibleTabs), !visibleTabs.length],
      [RotateCcw, l("Restore hidden tabs","استعادة التبويبات المخفية","Вернуть скрытые вкладки"),
        () => hideTabs([]), !batches.some(id => hiddenTabs.includes(id))]
    );
  }
  const modes = [
    t("آخر مستقر · جميع الملفات", "Latest stable · all assets"),
    t("آخر مستقر · ملفات محددة", "Latest stable · selective"),
    t("كل الإصدارات · جميع الملفات", "All releases · all assets"),
    t("كل الإصدارات · ملفات محددة", "All releases · selective"),
    t("الحد الأدنى · المصدر والتوثيق", "Minimum · Source and Documentation"),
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
          patch({
            [k]: values ? e.target.value : +e.target.value,
            ...(k === "profile"
              ? {
                  includeStable: true,
                  pre: +e.target.value >= 2,
                  range: 0,
                  pattern: "",
                }
              : {}),
          })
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

        {field("from", t("من", "From"), "date")}
        {field("until", t("إلى", "Until"), "date")}
        {field("min", t("أقل إصدار", "Minimum version"))}
        {field("max", t("أعلى إصدار", "Maximum version"))}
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
  const repositoryKey = (
    plan?.repo ||
    repo
      .trim()
      .replace(/^https?:\/\/github\.com\//i, "")
      .split("/")
      .slice(0, 2)
      .join("/")
      .replace(/\.git$/i, "")
  ).toLowerCase();
  const options = (
    <>
      <div className="grid2">
        {pick("profile", t("قالب التنزيل", "Download profile"), modes)}
        {c.engine !== "none" &&
          pick(
            "engine",
            t("محرك الأرشفة", "Archive engine"),
            [
              l(
                "Built-in Zip · fast",
                "ضغط مدمج · سريع",
                "Встроенный Zip · быстро",
              ),
              "WinRAR",
              "7-Zip · Zip",
              "7z · Rust",
              "Tar.gz · Rust",
              "Tar.xz · Rust",
            ],
            ["zip", "winrar", "7zip", "7z", "tar.gz", "tar.xz"],
          )}
      </div>
      <div className="grid2 naming">
        {pick(
          "naming",
          l("Project name", "اسم المشروع", "Имя проекта"),
          [
            l("Original", "الأصلي", "Исходное"),
            "Title Case",
            l("Custom", "مخصص", "Своё"),
          ],
          ["original", "title", "custom"],
        )}
        {c.naming === "custom" && (
          <label>
            {l(
              "Name for this repository",
              "اسم هذا المستودع",
              "Имя репозитория",
            )}
            <input
              dir="ltr"
              disabled={!repositoryKey.includes("/")}
              placeholder="RustyRAR"
              value={c.aliases[repositoryKey] || ""}
              onChange={(e) =>
                patch({
                  aliases: {
                    ...c.aliases,
                    [repositoryKey]: e.target.value.replace(
                      /[<>:"/\\|?*]/g,
                      "_",
                    ),
                  },
                })
              }
            />
          </label>
        )}
      </div>
      {plan && plan.releases.length > 0 && (
        <small className="preview" dir="ltr">
          {projectName(plan.repo, c)} /{" "}
          {nameOf(
            plan,
            plan.releases.find((r) => r.files.some((a) => a.selected)) ||
              plan.releases[0],
            c,
          )}
          {suffix(c.engine)}
        </small>
      )}
      <div className="wrap">
        <label className="check">
          <input
            type="checkbox"
            disabled={c.profile===4} checked={c.profile!==4 && c.engine !== "none"}
            onChange={(e) =>
              patch(
                e.target.checked
                  ? { engine: c.previousEngine || "zip" }
                  : { previousEngine: c.engine, engine: "none" },
              )
            }
          />
          {l("Compress files", "ضغط الملفات", "Сжимать файлы")}
        </label>
        <label className="check">
          <input
            type="checkbox"
            disabled={c.profile===4} checked={c.profile===4 || !c.flat}
            onChange={() => patch({ flat: !c.flat })}
          />
          {l(
            "Separate folder per release",
            "مجلد مستقل لكل إصدار",
            "Отдельная папка для каждого релиза",
          )}
        </label>
        {flag("skip", t("تخطي المحفوظ", "Skip archived"))}
      </div>
      <small>
        {c.flat
          ? c.engine === "none"
            ? l(
                "Files share the Releases folder. Names include the release.",
                "تُحفظ ملفات الإصدارات في مجلد Releases مع اسم الإصدار لمنع التعارض.",
                "Файлы релизов в папке Releases с именем релиза.",
              )
            : l(
                "One archive per release, without an inner folder.",
                "أرشيف لكل إصدار دون مجلد داخلي.",
                "Архив на релиз без вложенной папки.",
              )
          : l(
              "Release notes and a page shortcut are added automatically for published releases.",
              "يُضاف ملف توثيق واختصار لصفحة كل إصدار منشور تلقائيًا.",
              "Описание и ярлык страницы релиза добавляются автоматически.",
            )}
      </small>
      <div className="rule-help">
        {l(
          "Choose any combination for each release type. Source is independent.",
          "اختر ما تريد لكل نوع إصدار. الكود المصدري اختيار مستقل.",
          "Выберите платформы для каждого типа релиза. Исходный код выбирается отдельно.",
        )}
      </div>
      <div className="channels">
        {(["stable", "beta"] as const).map((key) => {
          const pre = key === "beta",
            enabled = pre ? c.pre : c.includeStable !== false;
          const keyOS = pre ? "betaOS" : "os";
          const systems = platforms(c, pre),
            types = c[key].split(",").filter(Boolean);
          const selective = ![0, 2, 4].includes(c.profile);
          const source = true;
          const active = enabled && (!pre || c.profile >= 2);
          const label = pre
            ? t("التجريبية", "Pre-release")
            : t("المستقرة", "Stable");
          const systemList = ["windows", "linux", "mac", "android", "ios"];
          return (
            <fieldset key={key} data-channel={key}>
              <legend>
                <label className="check">
                  <input
                    type="checkbox"
                    checked={active}
                    onChange={() =>
                      patch({
                        [pre ? "pre" : "includeStable"]: !active,
                        ...(c.profile < 2
                          ? { profile: c.profile + 2, range: 0 }
                          : {}),
                      })
                    }
                  />
                  {label}
                </label>
              </legend>
              <div className="wrap">
                {[...systemList, "source"].map((system, index) => {
                  const checked =
                    system === "source"
                      ? source
                      : c.profile !== 4 &&
                        (!selective ||
                          systems.includes(system) ||
                          systems.includes("all"));
                  return (
                    <button
                      type="button"
                      disabled={!active || system==="source"}
                      key={system}
                      aria-pressed={checked}
                      onClick={() => {
                        const base =
                          c.profile === 4
                            ? []
                            : !selective || systems.includes("all")
                              ? systemList
                              : systems;
                        const next =
                          system === "source"
                            ? base
                            : checked
                              ? base.filter((v) => v !== system)
                              : [...base, system];
                        const withSource =
                          system === "source" ? !source : source;
                        const kinds = types.filter((v) => v !== "source");
                        const filters =
                          kinds.length && selective
                            ? kinds
                            : ["setup", "portable", "archive", "unknown"];
                        patch({
                          profile: c.profile < 2 ? 1 : 3,
                          ...(!selective
                            ? {
                                [pre ? "os" : "betaOS"]:
                                  c.profile === 4 ? "" : "all",
                                [pre ? "stable" : "beta"]:
                                  c.profile === 4
                                    ? "source"
                                    : "setup,portable,archive,unknown,hash,sig,debug,update",
                              }
                            : {}),
                          [keyOS]: next.join(","),
                          [key]: [
                            ...filters,
                            ...(withSource ? ["source"] : []),
                          ].join(","),
                          pattern: "",
                        });
                      }}
                    >
                      {checked && <span aria-hidden>✓</span>}
                      {
                        [
                          "Windows",
                          "Linux",
                          "macOS",
                          "Android",
                          "iOS",
                          l("Source", "الكود المصدري", "Исходный код"),
                        ][index]
                      }
                    </button>
                  );
                })}
              </div>
              {active && plan && (
                <small>
                  {l("Selected", "تم اختيار", "Выбрано")} ·{" "}
                  {
                    plan.releases
                      .filter((r) => r.pre === pre)
                      .flatMap((r) => r.files.filter((a) => a.selected)).length
                  }
                </small>
              )}
            </fieldset>
          );
        })}
      </div>
      <div className="wrap">
        <small>{l("Included per release · Source ZIP, Release.crdb, notes, shortcut and offline HTML","مع كل إصدار · المصدر وقاعدة الإصدار والملاحظات والاختصار وصفحة HTML دون اتصال","В каждом выпуске · исходники, Release.crdb, заметки, ярлык и HTML")}</small>
        {c.engine !== "none" &&
          flag(
            "eco",
            l(
              "Low resource compression",
              "ضغط موفّر للموارد",
              "Экономное сжатие",
            ),
          )}
      </div>
      {field(
        "extensions",
        l(
          "Filter extensions · zip, exe, tar.gz",
          "تصفية الامتدادات · zip, exe, tar.gz",
          "Расширения · zip, exe, tar.gz",
        ),
      )}
      {rules}
    </>
  );
  const files = React.useMemo(
    () =>
      plan?.releases.flatMap((r) => r.files.filter((a) => a.selected)) || [],
    [plan],
  );
  const snapshot = plan?.releases.length === 1 && isSnapshotTag(plan.releases[0].tag);
  const sourceInfo = snapshot ? plan?.source_info : undefined;
  function selectionSize(selected: FileRow[]) {
    const known = selected.reduce((total, a) => total + a.size, 0);
    if (!selected.some(a => a.source && !a.size)) return bytes(known);
    if (sourceInfo) return "≈ " + bytes(known + sourceInfo.estimated);
    return (known ? bytes(known) + " + " : "") + unknownSize;
  }
  const size = files.reduce((n, a) => n + (a.size || (a.source ? sourceInfo?.estimated || 0 : 0)), 0);
  const incompleteSize = !sourceInfo && files.some(a => a.source && !a.size);
  const requiredSpace = size * (c.engine === "none" && !c.flat
    ? 1
    : c.engine === "winrar" ? 3 : 2);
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
  const cols: ColumnDef<{}, Rel>[] = [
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
            {displayReleaseTag(r.tag, l)} <ChevronDown size={14} />
          </button>
        </div>
      ),
    },
    {
      header: t("النوع", "Type"),
      cell: ({ row: { original: r } }) => (
        <em>
          {r.direct
            ? l("Direct file", "ملف مباشر", "Прямой файл")
            : r.tag === "no-published-release"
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
        selectionSize(x.row.original.files.filter(a => a.selected)),
    },
  ];
  const displayed = React.useMemo(
    () => plan?.releases.slice(0, visibleRows) || [],
    [plan, visibleRows],
  );
  const table = useTable<{}, Rel>({
    columns: cols,
    data: displayed,
    features: {},
  });
  async function batch(file: File) {
    try {
      if (file.size > 4 * 1024 * 1024) throw Error("4 MiB");
      const text = (await file.text()).replace(/^\uFEFF/, "");
      const entries: { repo: string; profile?: string }[] = file.name
        .toLowerCase()
        .endsWith(".json")
        ? JSON.parse(text).map((x: any) =>
            typeof x === "string" ? { repo: x } : x,
          )
        : file.name.toLowerCase().endsWith(".csv")
          ? Papa.parse<{ repo: string; profile: string }>(text, {
              header: true,
              skipEmptyLines: true,
            }).data
          : text
              .split(/\r?\n/)
              .filter(Boolean)
              .map((repo) => ({ repo }));
      const errors: string[] = [],
        visited = new Set<string>();
      for (const [index, e] of entries.entries()) {
        try {
          const repo = e.repo.trim();
          if (!repo) continue;
          const key = repo + "\n" + (e.profile || "");
          if (visited.has(key)) continue;
          visited.add(key);
          if (e.profile && !Object.hasOwn(profiles, e.profile))
            throw Error("Unknown preset");
          const cfg = e.profile ? { ...defaults, ...profiles[e.profile] } : c;
          const p = await invoke<Plan>("analyze", { repo, dir: cfg.dir, latestOnly: cfg.profile < 2 });
          enqueue(select(p, cfg, rows), cfg, ar);
        } catch (e) {
          errors.push("#" + (index + 1) + " · " + String(e));
        }
      }
      navigate(1);
      note(errors.slice(0, 8).join(" / "));
    } catch (e) {
      note(String(e));
    }
  }
  function retry(j: Job, fresh = false) {
    if(j.hub&&!j.r.files.length){updateHub(j);return}
    if (queue.some((q) => q.id === j.id) && !fresh) return;
    const job = fresh ? { ...j, id: uid(), batch: uid() } : j;
    if (!queue.some((x) => x.id === job.id)) {
      set((s) => ({ queue: [...s.queue, job] }));
      navigate(1);
    }
  }
  const renderSummary = (h: Row) => {
    const s = h.summary;
    if (!s) return null;
    return (
      <div className="summary-grid" data-outcome={s.outcome}>
        <div>
          <small>{l("Started", "بدء التنزيل", "Начало")}</small>
          <b>{new Date(s.startedAt * 1000).toLocaleString(lang)}</b>
        </div>
        <div>
          <small>{l("Finished", "انتهاء التنزيل", "Окончание")}</small>
          <b>{new Date(s.finishedAt * 1000).toLocaleString(lang)}</b>
        </div>
        <div>
          <small>{l("Total duration", "المدة الإجمالية", "Общая длительность")}</small>
          <b dir="ltr">{formatDurationMs(s.totalMs)}</b>
        </div>
        <div>
          <small>{l("Active transfer", "زمن النقل النشط", "Активная передача")}</small>
          <b dir="ltr">{formatDurationMs(s.transferMs)}</b>
        </div>
        <div>
          <small>{l("Average speed", "متوسط السرعة", "Средняя скорость")}</small>
          <b dir="ltr">
            {s.importedOnly
              ? l("Local import / reused", "استيراد أو إعادة استخدام محلية", "Локальный импорт")
              : s.avgSpeedBps != null && s.avgSpeedBps > 0
                ? formatRate(s.avgSpeedBps, lang)
                : "—"}
          </b>
        </div>
      </div>
    );
  };
  const report = (h: Row) => {
    const identity = parseProjectIdentity(h.job.repo, h.job.hub);
    const displayTag = displayReleaseTag(h.job.r.tag, l);
    return (
    <article key={h.job.id}>
      <div className="line">
        <ProjectBadge identity={identity} l={l} />
        <strong dir="ltr">{displayTag}</strong>
        <em>
          {t(
            (
              {
                cancelled: "متوقف",
                done: "مكتمل",
                failed: "فشل",
                active: "قيد التنفيذ",
              } as Record<string, string>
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
        {tab === 1 && <button
          title={removeLabel}
          disabled={queue.some((q) => q.id === h.job.id)}
          onClick={() => ask(h.job, h.result?.path || h.folder || h.root)}
        >
          <Trash2 size={16} />
        </button>}
        <button
          disabled={queue.some((q) => q.id === h.job.id)}
          onClick={() => retry(h.job, !!h.result)}
        >
          <RotateCcw size={16} />
          {h.result ? t("نسخة جديدة", "Rebuild") : t("استئناف", "Resume")}
        </button>
      </div>
      <p dir="ltr">{h.result?.path || h.error || h.root}</p>
      {renderSummary(h)}
      {h.result && (
        <details>
          <summary>
            {h.result.count} {t("ملف", "files")} ·{" "}
            {l("Verification details", "تفاصيل التحقق", "Сведения о проверке")}
          </summary>
          {Object.entries(h.result.hashes).map(([file, digest]) => (
            <p dir="ltr" key={file}>
              <b>{file}</b> · <code>{digest}</code>
            </p>
          ))}
        </details>
      )}
      {!h.summary && <small>{new Date(h.time * 1000).toLocaleString(lang)}</small>}
    </article>
    );
  };
  return (
    <div
      className={(dark ? "app dark" : "app") + (fold ? " folded" : "")}
      style={gradient.style}
      data-gradient={gradient.choice.id}
      onContextMenu={context.open}
    >
      {context.render(actions, heading, note)}
      <dialog className="download-options" ref={optionsDialog} aria-labelledby="download-settings">
        <h2 id="download-settings">{l("Download Settings","إعدادات التحميل","Настройки загрузки")}</h2>
        <label>{l("Files per project · new jobs","الملفات لكل مشروع للمهام الجديدة","Файлов на проект · новые задачи")}
          <select value={c.parallel} onChange={e=>patch({parallel:+e.target.value})}>{Array.from({length:24},(_,i)=><option key={i} value={i+1}>{i+1}</option>)}<option value={0}>{l("All · up to 24 active","الكل · حتى 24 ملفًا نشطًا","Все · до 24 одновременно")}</option></select>
        </label>
        <label>{l("Parallel projects","مشاريع بالتوازي","Проектов параллельно")}<select value={limit} onChange={e=>set({limit:+e.target.value})}>{[1,2,3,4,6,10,99999].map(n=><option key={n} value={n}>{n===99999?l("All","الكل","Все"):n}</option>)}</select></label>
        <label>{l("Shared speed limit (KiB/s) · 0 automatic","حد السرعة المشترك (KiB/s) · صفر تلقائي","Общий лимит (КиБ/с) · 0 авто")}<input type="number" min={0} max={10000000} value={c.bandwidth} onChange={e=>patch({bandwidth:Math.min(10000000,Math.max(0,Math.trunc(+e.target.value)))})}/></label>
        <label>{l("Range connections · new jobs","اتصالات التجزئة للمهام الجديدة","Соединения для частей")}<select value={c.lanes} onChange={e=>patch({lanes:+e.target.value})}>{[1,2,3,4,5,6].map(n=><option key={n}>{n}</option>)}</select></label>
        <p>{l("Set a shared limit for fair bandwidth sharing. External CLI tools are excluded.","اضبط الحد المشترك لتوزيع السرعة بالتناوب بين المشاريع. يستثنى التحميل بأداة خارجية.","Задайте общий лимит для равномерного распределения. Внешние утилиты исключены.")}</p>
        <button className="primary" onClick={()=>optionsDialog.current?.close()}>{l("Done","تم","Готово")}</button>
      </dialog>
      <dialog ref={info} className="about">
        <img loading="lazy" decoding="async" src="/archivist.png" width="112" alt="" />
        <h2>Codera Repo Downloader</h2>
        <p dir="ltr">v{import.meta.env.VITE_APP_VERSION} Build {import.meta.env.VITE_APP_BUILD}</p>
        <p>
          {l(
            "Download GitHub releases and Hugging Face files, verify files and build local archives.",
            "تنزيل إصدارات GitHub وملفات Hugging Face والتحقق من الملفات وأرشفتها محليًا.",
            "Загрузка, проверка и архивация релизов GitHub и файлов Hugging Face.",
          )}
        </p>
        <div className="integrity">
          <ShieldCheck size={19} /> {l("File integrity", "سلامة الملفات", "Целостность файлов")} · SHA-256
        </div>
        <small>Rust · Tauri v2 · React · WebView2</small>
        <form method="dialog">
          <button className="primary">{l("Close", "إغلاق", "Закрыть")}</button>
        </form>
      </dialog>
      <dialog ref={removal} className="remove-dialog" aria-labelledby="remove-title"
        aria-busy={removing} onCancel={e => { if (removing) e.preventDefault(); }}>
        <h2 id="remove-title"><Trash2 size={23} /> {target?.group
          ? l("Remove project", "إزالة المشروع", "Удалить проект")
          : l("Remove download", "إزالة التنزيل", "Удалить загрузку")}</h2>
        <div className="remove-context">
          {target && (
            <strong>
              {target.group ? (
                <ProjectBadge identity={parseProjectIdentity(target.job.repo, target.job.hub)} l={l} />
              ) : (
                <bdi>{target.job.name}</bdi>
              )}
            </strong>
          )}
          {target?.group && <span>{l("Downloads", "التنزيلات", "Загрузки")} · {target.group.length}</span>}
          <bdi>{target && (target.group
            ? rows.find(h => h.job.batch === target.job.batch)?.root
            : rows.find(h => h.job.id === target.job.id)?.result?.path || paths[target.job.id] || target.path)
            || l("No output path recorded yet", "لم يُسجَّل مسار لهذا التنزيل بعد", "Путь загрузки пока неизвестен")}</bdi>
        </div>
        <p>{l(
          "Both choices stop the selected downloads and remove their records. Disk deletion is permanent and includes partial files and temporary archives. Other projects and untracked files are protected.",
          "الخياران يوقفان التنزيلات المحددة ويزيلان سجلاتها. الحذف من القرص نهائي ويشمل الأجزاء غير المكتملة والأرشيفات المؤقتة. تُحفظ المشاريع الأخرى والملفات غير التابعة للتنزيل.",
          "Оба варианта остановят выбранные загрузки и удалят записи. Удаление с диска необратимо и включает части файлов и временные архивы. Другие проекты и посторонние файлы сохраняются.",
        )}</p>
        {removing && <p role="status">{l("Waiting for writes to finish and checking files…", "جارٍ انتظار انتهاء الكتابة وفحص الملفات…", "Ожидание записи и проверка файлов…")}</p>}
        <div className="remove-actions">
          <button disabled={removing} onClick={() => removal.current?.close()}>
            {l("Cancel", "رجوع", "Отмена")}
          </button>
          <button disabled={removing} onClick={() => discard(false)}>
            {l("Remove from list only · keep files", "إزالة من القائمة فقط مع الاحتفاظ بالملفات", "Убрать из списка и сохранить файлы")}
          </button>
          <button disabled={removing} className="danger" onClick={() => discard(true)}>
            <Trash2 size={17} /> {l("Remove and delete files", "إزالة وحذف الملفات من القرص", "Удалить запись и файлы")}
          </button>
        </div>
      </dialog>
      <TitleBar accounts={()=>navigate(8)}
        guide={() => navigate(11)}
        guideOpen={tab === 11}
        about={() => info.current?.showModal()}
        gradient={gradient}
        dark={dark}
        toggle={() => set({ dark: !dark })}
      />
      <div className="toolbar">
        <div className="tools" onClick={(e) => e.stopPropagation()}>
          <button
            className="home-key"
            title={l("Home", "الرئيسية", "Главная")}
            aria-label={l("Home", "الرئيسية", "Главная")}
            onClick={() => navigate(-1)}
          >
            <House size={20} />
          </button>
          <button ref={menuTrigger} aria-expanded={menu}
            onMouseDown={e => { if (e.button === 0) e.preventDefault(); }}
            onClick={() => {
              const field = document.activeElement;
              setEditor((field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement)
                && field.selectionStart !== null && !field.disabled ? field : null);
              setSection(-1);
              openMenu(!menu);
            }}>
            <Menu size={17} />
            {l("Menu", "القائمة", "Меню")}
          </button>
          <button
            className="fold"
            title={toggleSidebarLabel}
            aria-label={toggleSidebarLabel}
            aria-expanded={!fold}
            onClick={() => {
              localStorage.fold = fold ? "0" : "1";
              collapse(!fold);
            }}
          >
            <svg
              width="21"
              height="21"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden
            >
              <rect x="2" y="4" width="20" height="16" rx="3" />
              <path className="rail" d="M9 5V19" />
              <path className="arrow" d="M17 9L14 12L17 15" />
            </svg>
          </button>
          {menu && (
            <div className="popup app-menu" onBlur={e => {
              if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget as Node)) openMenu(false);
            }}>
              {menuGroups.map(([Icon, label, items], index) => (
                <div key={index}>
                  <button aria-expanded={section === index}
                    onClick={() => setSection(section === index ? -1 : index)}>
                    <Icon size={17} />{label}<ChevronDown size={15} />
                  </button>
                  {section === index && <div className="menu-actions">
                    {index === 1 && !editor?.isConnected && <small>{l("Focus a text field to edit.", "اختر حقل نص أولًا للتحرير.", "Выберите текстовое поле.")}</small>}
                    {items.map(([Symbol, title, run, disabled]) => (
                      <button key={title} disabled={disabled} onClick={() => { openMenu(false); run(); }}>
                        <Symbol size={16} />{title}
                      </button>
                    ))}
                  </div>}
                </div>
              ))}
            </div>
          )}
        </div>
        <ProgressTabsHost
          batches={batches}
          visibleTabs={visibleTabs}
          queue={queue}
          rows={rows}
          focus={focus}
          tab={tab}
          paused={paused}
          held={held}
          finalizing={finalizing}
          activeIds={active}
          lang={lang}
          l={l}
          queueLabel={nav[1]}
          newDownloadLabel={nav[0]}
          getTransfers={transfers}
          sampleHintForBatch={sampleHintForBatch}
          onSelectQueue={() => navigate(1)}
          onSelectBatch={(batch) => {
            selectBatch(batch);
            go(1);
          }}
          onAdd={add}
        />
      </div>
      <aside>
        {layout.order.map((keys,idx)=><React.Fragment key={idx}>
          {sectionButton(idx)}
          {!layout.closed.includes(idx)&&sidebar([...keys]).filter(k=>!layout.hidden.includes(k)).map(k=>{
            const Icon=icons[k], label=labelFor(k), tip=fold?nav[k]:label, isActive=activeNavKey===k;
            return <button title={tip} aria-label={tip} aria-current={isActive?"page":undefined} data-nav={k} className={isActive?"active":""}
              key={k} onClick={()=>navigate(k)}><Icon size={18}/>{label}{k===1&&<em>{batches.length}</em>}</button>
          })}
        </React.Fragment>)}
        <div className="grow" />
      </aside>
      <main ref={mainPanel}>{c.reduceMotion && <style>{"*,*::before,*::after{animation-duration:0.01ms!important;animation-iteration-count:1!important;transition-duration:0.01ms!important}"}</style>}<React.Suspense fallback={<p role="status">{l("Loading…","جارٍ الفتح…","Загрузка…")}</p>}>
        <motion.div
          key={tab}
          initial={{ opacity: 0, y: 5 }}
          animate={{ opacity: 1, y: 0 }}
        >
          {tab === -1 ? (
            <div className="landing">
              <img src="/archivist.png" alt="" draggable={false} />
              <h1 dir="ltr">
                Codera Repo Downloader <span>v{import.meta.env.VITE_APP_VERSION}</span>
              </h1>
              <p>
                {l(
                  "Choose GitHub releases or Hugging Face files, verify their files and archive them locally.",
                  "اختر إصدارات GitHub أو ملفات Hugging Face، وتحقّق من ملفاتها واحفظها في أرشيف محلي.",
                  "Выбирайте релизы GitHub и файлы Hugging Face, проверяйте файлы и сохраняйте их в локальном архиве.",
                )}
              </p>
              <button className="primary" onClick={add}>
                <FolderDown size={19} />
                {nav[0]}
              </button>
            </div>
          ) : (
            <header>
              <h1>{nav[tab]}</h1>
              {[0,1,12].includes(tab)&&<button title={l("Download Settings","إعدادات التحميل","Настройки загрузки")} onClick={()=>optionsDialog.current?.showModal()}><Settings size={19}/>{l("Download Settings","إعدادات التحميل","Настройки загрузки")}</button>}
              <span className="grow" />
              <span className="state">
                <i />
                {packing
                  ? l("Finalizing", "جارٍ إنهاء الأرشفة", "Завершение")
                  : !paused && !allowed.length && queue.some(j=>!held.includes(j.batch)&&(j.scheduled||0)>clock)
                    ? l("Scheduled","مجدول","По расписанию")
                  : paused || (queue.length > 0 && !allowed.length)
                    ? l("Paused", "متوقف مؤقتًا", "Пауза")
                    : busy
                      ? t("جارٍ التنزيل", "Downloading")
                      : t("جاهز", "Ready")}
              </span>
            </header>
          )}
          {(msg || (tab !== -1 && hist.error)) && (
            <button className="notice" onClick={() => note("")}>
              {msg || String(hist.error)} ×
            </button>
          )}
          {subnav&&<div className="platforms">{subnav.map(k=><button key={k} aria-pressed={tab===k} onClick={()=>navigate(k)}>{nav[k]}</button>)}</div>}
          {tab===15&&<section>{layout.order.map((keys,idx)=><div key={idx}>
            <h2>{sections[idx]}</h2>
            {keys.map((k,pos)=><div key={k} className="hub-line">
              <label className="check grow"><input type="checkbox" checked={!layout.hidden.includes(k)} disabled={k===5}
                onChange={()=>arrange({...layout,hidden:toggleKey(layout.hidden,k)})}/>{labelFor(k)}</label>
              {[-1,1].map(n=><button key={n} aria-label={n<0?l("Up","لأعلى","Выше"):l("Down","لأسفل","Ниже")} disabled={keys[pos+n]===undefined} onClick={()=>{
                const order=layout.order.map(g=>[...g]);
                order[idx].splice(pos,1);order[idx].splice(pos+n,0,k);arrange({...layout,order});sortSidebar(false);localStorage.sidebarOrder="default"
              }}>{n<0?"↑":"↓"}</button>)}
            </div>)}</div>)}
            <button onClick={restoreDefaultNav}>{l("Restore Defaults","استعادة الافتراضي","Сбросить")}</button>
          </section>}
          {tab===8&&<><HubAccounts l={l} account={account} select={changeAccount}/><h2>GitHub</h2><Accounts/></>}
          {([1,2,3,10,13,14].includes(tab)&&!(tab===1&&focus))&&choice([t("الكل","All"),"GitHub","Hugging Face"],scope,platform)}
          {tab===0&&choice([l("Automatic","تلقائي","Автоматически"),"GitHub","Hugging Face"],mode,k=>{source(k);review(undefined);++previewRevision.current;show(undefined);if(k&&repo&&isHub(repo)!==(k===2))input("")})}
          {(tab===0||tab===12)&&delivery}
          {tab===13&&<section>
            {logPages>1&&<div className="line">
              <button disabled={!pageIndex} onClick={()=>setLogPage(pageIndex-1)}>{l("Previous","السابق","Назад")}</button>
              <span>{pageIndex+1} / {logPages}</span>
              <button disabled={pageIndex+1>=logPages} onClick={()=>setLogPage(pageIndex+1)}>{l("Next","التالي","Далее")}</button>
            </div>}
            {logRows.slice(pageIndex*100,pageIndex*100+100).map(r=><article key={r.job.id}><time>{new Date(r.time*1000).toLocaleString(i.language)}</time> · <ProjectBadge identity={parseProjectIdentity(r.job.repo,r.job.hub)} l={l} compact/> · {r.state}<p>{r.error}</p></article>)}</section>}
          {tab===14&&<section>{[false,true].filter(h=>!scope||h===(scope===2)).map(h=>{
            const group=historyRows.filter(r=>!!r.job.hub===h),done=group.filter(r=>r.state==="done");
            return <article key={String(h)}><h2>{h?"Hugging Face":"GitHub"}</h2>
              <p>{l("Completed","المكتملة","Завершено")} · {done.length}/{group.length} · {bytes(done.reduce((s,r)=>s+(r.result?.bytes||0),0))}</p>
              <button onClick={()=>{platform(h?2:1);navigate(3)}}>{l("View and export","عرض وتصدير","Просмотр и экспорт")}</button></article>
          })}</section>}
          {tab === 9 && <Developer />}
          {tab === 0 && !hfMode && (
            <>
              <section className="source">
                <div className="line">
                  <label className="grow">
                    <GitBranch size={17} />
                    {l(
                      "Repository, releases or public asset URL",
                      "رابط المستودع أو الإصدارات أو ملف إصدار عام",
                      "Ссылка на репозиторий, релизы или публичный файл",
                    )}
                    <input
                      dir="ltr"
                      onKeyDown={(e) => {
                        if (
                          e.key === "Enter" &&
                          repo.trim() &&
                          !analyze.isPending
                        )
                          analyze.mutate(++previewRevision.current);
                      }}
                      value={repo}
                      onChange={(e) => {
                        ++previewRevision.current;input(e.target.value);
                        show(undefined);
                      }}
                      placeholder={mode?"https://github.com/owner/repository":"GitHub / Hugging Face"}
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
                      analyze.mutate(++previewRevision.current);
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
                    {plan.releases[0]?.direct && (
                      <small>{l(
                        "Direct file · size and local hash only",
                        "ملف مباشر · التحقق بالحجم والبصمة المحلية فقط",
                        "Прямой файл · размер и локальная хеш-сумма",
                      )}</small>
                    )}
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
                    {
                      plan.releases.filter((r) =>
                        r.files.some((a) => a.selected),
                      ).length
                    }{" "}
                    / {plan.releases.length} {t("إصدار", "releases")} ·{" "}
                    {files.length} {t("ملف", "files")} · <bdi>{selectionSize(files)}</bdi>{" "}
                    · {t("المساحة التقديرية", "estimated space")}{" "}
                    <bdi>{incompleteSize ? (requiredSpace ? "≥ " + bytes(requiredSpace) : unknownSize) : bytes(requiredSpace)}</bdi>{" "}
                    · {t("متاح", "free")} {bytes(plan.free)}
                  </p>
                  {snapshot && (
                    <section className="source-summary" role="status">
                      <strong>{l("Full repository snapshot", "لقطة كاملة للمستودع", "Полный снимок репозитория")}</strong>
                      <span>{l(
                        "No published releases. Source.zip includes tracked data and models alongside code.",
                        "لا توجد إصدارات منشورة. يشمل Source.zip ملفات المستودع بما فيها البيانات والنماذج مع الكود.",
                        "Релизов нет. В Source.zip входят код, данные и модели из репозитория.",
                      )}</span>
                      {sourceInfo ? <>
                        <div>
                          <span>{l("Tracked files", "ملفات المستودع", "Файлы")} · {sourceInfo.files} · <bdi>{bytes(sourceInfo.bytes)}</bdi></span>
                          {largestGroup(sourceInfo)}
                          <strong>{l("Estimated download", "التنزيل المتوقع", "Оценка загрузки")} · <bdi>≈ {bytes(sourceInfo.estimated)}</bdi></strong>
                        </div>
                        <small>{estimatedSize}</small>
                      </> : <small>{l("Size unavailable. The archive may be large.", "تعذّر تحديد الحجم وقد يكون الأرشيف كبيرًا.", "Размер неизвестен. Архив может быть большим.")}</small>}
                    </section>
                  )}
                  <details className="tree">
                    <summary>
                      {l(
                        "Output preview",
                        "معاينة المجلدات",
                        "Предпросмотр папок",
                      )}{" "}
                      · {projectName(plan.repo, c)}
                    </summary>
                    <pre dir="ltr">
                      {[
                        projectName(plan.repo, c) + "/",
                        "  README.md · SOURCE-CLONE.md · GitHub-Repository.url · Download-Report.md",
                        ...plan.releases
                          .filter((r) => r.files.some((a) => a.selected))
                          .map((r) => {
                            const name = nameOf(plan, r, c),
                              flat = c.flat && c.engine === "none";
                            const docs = [
                              "Manifest.json",
                              "Checksums.sha256",
                              "RELEASE-" + displayReleaseTag(r.tag) + ".md",
                              ...(isSnapshotTag(r.tag)
                                ? []
                                : ["Release-Page.url"]),
                              ...(c.html ? ["Release.html"] : []),
                            ];
                            return (
                              (flat
                                ? ""
                                : "  " +
                                  name +
                                  (suffix(c.engine) || "/") +
                                  "\n") +
                              [
                                ...r.files
                                  .filter((a) => a.selected)
                                  .map((a) => a.name),
                                ...docs,
                              ]
                                .map((f) =>
                                  flat ? "  " + name + " - " + f : "    " + f,
                                )
                                .join("\n")
                            );
                          }),
                      ].join("\n")}
                    </pre>
                  </details>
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
                              {row.getAllCells().map((x) => (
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
                                  <div className="wrap">
                                    <button
                                      onClick={() => toggle(r.tag, -1, true)}
                                    >
                                      {l(
                                        "Select all",
                                        "تحديد الكل",
                                        "Выбрать всё",
                                      )}
                                    </button>
                                    <button
                                      onClick={() => toggle(r.tag, -1, false)}
                                    >
                                      {l(
                                        "Clear",
                                        "إلغاء التحديد",
                                        "Снять выбор",
                                      )}
                                    </button>
                                  </div>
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
                                        · {selectionSize([a])}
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
                  {visibleRows < plan.releases.length && (
                    <button
                      className="more"
                      onClick={() => showMore((n) => n + 25)}
                    >
                      {l(
                        "Show more releases",
                        "عرض المزيد من الإصدارات",
                        "Показать ещё",
                      )}{" "}
                      · {visibleRows}/{plan.releases.length}
                    </button>
                  )}
                  <footer>
                    <button
                      className="primary"
                      disabled={
                        !files.length ||
                        !c.dir ||
                        requiredSpace > plan.free
                      }
                      onClick={() => {
                        if(timing===2&&!(scheduled>Date.now())){note(l("Choose a future time","اختر وقتًا لاحقًا","Укажите будущее время"));return}
                        selectBatch(enqueue(plan, c, ar,scheduled,timing===1));when(0);schedule("");
                        go(1);
                      }}
                    >
                      <Download size={17} />
                      {t("بدء التنزيل", "Start download")} · {files.length}
                    </button>
                  </footer>
                </section>
              ) : null}
            </>
          )}
          {tab === 1 && orphaned.length > 0 && (
            <section>
              <button
                onClick={() =>
                  set((s) => ({
                    ...s,
                    queue: [...s.queue, ...orphaned.map((row) => row.job)],
                  }))
                }
              >
                {l(
                  "Recover interrupted downloads",
                  "استعادة التنزيلات المنقطعة",
                  "Восстановить загрузки",
                )}{" "}
                · {orphaned.length}
              </button>
            </section>
          )}
          {tab === 1 && (
            <>
              <div className="wrap controls">
                <select
                  value={limit}
                  onChange={(e) => set({ limit: +e.target.value })}
                >
                  <option value={1}>
                    {l("Sequential", "بالتتابع", "По очереди")}
                  </option>
                  {[2, 3, 4, 6, 10, 99999].map((n) => (
                    <option key={n} value={n}>
                      {l("Parallel", "بالتوازي", "Параллельно")} ·{" "}
                      {n === 99999 ? t("الكل", "All") : n}
                    </option>
                  ))}
                </select>
                <button onClick={() => pause(!paused)}>
                  {paused ? <Play /> : <Pause />}
                  {paused
                    ? l("Resume all", "استئناف الكل", "Продолжить все")
                    : l("Pause all", "إيقاف الكل مؤقتًا", "Приостановить все")}
                </button>
                <button
                  onClick={() => {
                    pause(false);
                    set({ held: queue.filter(j=>j.hub&&!j.r.files.length).map(j=>j.batch), limit: 99999 });
                  }}
                >
                  {l("Start all", "بدء الكل", "Запустить все")}
                </button>
              </div>
              {focus && (() => {
                const focusJob = queue.find((j) => j.batch === focus) || rows.find((h) => h.job.batch === focus)?.job;
                return focusJob ? (
                  <h2>
                    <ProjectBadge identity={parseProjectIdentity(focusJob.repo, focusJob.hub)} l={l} />
                  </h2>
                ) : null;
              })()}
              {projectJobs.length > 1 && (
                <button disabled={removing} onClick={() => ask(projectJobs[0], projectJobs[0].dir, projectJobs)}>
                  <Trash2 size={16} /> {l("Remove project", "إزالة المشروع", "Удалить проект")}
                </button>
              )}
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
              <QueueLiveHost render={() => overview()} />
              {!queue.length && <p>{t("الطابور فارغ", "Queue empty")}</p>}
              {queue
                .filter((j) => focus?focus===j.batch:matches(j))
                .map((j) => {
                  const id = parseProjectIdentity(j.repo, j.hub);
                  return (
                  <article key={j.id} data-project={j.batch}>
                    <div className="line">
                      <ProjectBadge identity={id} l={l} compact showName={false} /><strong><bdi>{j.name}</bdi></strong>
                      {j.hub&&!j.r.files.length&&<button onClick={()=>updateHub(j)}>{l("Review selection","مراجعة الاختيار","Проверить")}</button>}
                      {(j.scheduled||0)>clock&&<button onClick={()=>set({queue:queue.map(q=>q.batch===j.batch?{...q,scheduled:0}:q)})}>
                        {new Date(j.scheduled!).toLocaleString(i.language)} · {l("Start now","ابدأ الآن","Сейчас")}</button>}
                      <em>
                        {finalizing[j.id]
                          ? l("Finalizing", "إنهاء", "Завершение")
                          : held.includes(j.batch) || paused
                            ? l("Paused", "متوقف", "Пауза")
                            : active.includes(j.id) && !frozen(j)
                              ? t("جارٍ التنزيل", "Downloading")
                              : l("Waiting", "انتظار", "Ожидание")}
                      </em>
                      <span className="grow" />
                      {firstJobs.get(j.batch) === j && (
                        <>
                          <button
                            disabled={finalizing[j.id]}
                            onClick={() => hold(j.batch)}
                          >
                            {held.includes(j.batch) ? <Play /> : <Pause />}
                            {held.includes(j.batch)
                              ? t("استئناف", "Resume")
                              : t("إيقاف مؤقت", "Pause")}
                          </button>
                          <button
                            title={l(
                              "Prioritize project",
                              "تقديم المشروع",
                              "В начало",
                            )}
                            onClick={() =>
                              set({
                                queue: [
                                  ...queue.filter((q) => q.batch === j.batch),
                                  ...queue.filter((q) => q.batch !== j.batch),
                                ],
                                held: held.filter((b) => b !== j.batch),
                              })
                            }
                          >
                            <ArrowUp />
                          </button>
                        </>
                      )}
                      {active.includes(j.id) && (
                        <button
                          disabled={finalizing[j.id]}
                          onClick={() => {
                            power.current = false;
                            setShutdown(false);
                            invoke("control", {
                              id: j.id,
                              action: "cancel",
                            }).catch((e) => note(String(e)));
                          }}
                        >
                          {l("Stop", "إيقاف", "Остановить")}
                        </button>
                      )}
                      <button
                        disabled={removing}
                        title={removeLabel}
                        aria-label={removeLabel + " · " + j.name}
                        onClick={() =>
                          ask(
                            j,
                            rows.find((h) => h.job.id === j.id)?.folder || "",
                          )
                        }
                      >
                        <Trash2 size={17} />
                      </button>
                    </div>
                    {(active.includes(j.id) ||
                      j.r.files.some((file) => samples.has(j.id + ":" + file.name))) &&
                      <QueueLiveHost jobId={j.id} render={() => meter(j)} />}
                  </article>
                  );
                })}
              {rows
                .filter(
                  (h) =>
                    !h.hiddenHistory && (focus?focus===h.job.batch:matches(h.job)) &&
                    !queue.some((q) => q.id === h.job.id),
                )
                .slice(0, focus ? undefined : 3)
                .map(report)}
            </>
          )}
          {(tab === 10 || tab === 11) && (
            <React.Suspense fallback={<p role="status">{l("Loading…", "جارٍ الفتح…", "Загрузка…")}</p>}>
              {tab === 10 ? <Statistics rows={historyRows.filter(r=>matches(r.job))} /> : <Guide navigate={navigate} labels={nav} />}
            </React.Suspense>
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
              <Performance {...{l, limit, patch, c}} changeLimit={limit=>set({limit})}/>
              <h3>
                <Settings size={18} />
                {l(
                  "Download defaults",
                  "إعدادات التنزيل الافتراضية",
                  "Параметры загрузок",
                )}
              </h3>
              <p>
                {l(
                  "New jobs only. Large files with published hashes can use parallel ranges when speed is unlimited. Concurrent files share the connections.",
                  "للمهام الجديدة. يمكن تقسيم الملفات الكبيرة ذات البصمة المنشورة عند عدم تحديد السرعة. تتشارك الملفات المتزامنة الاتصالات.",
                  "Для новых задач. Крупные файлы с хешем можно загружать по частям без ограничения скорости.",
                )}
              </p>
              <SettingsFile l={l} note={note} />
              <label>
                {l("Default Hugging Face folder layout", "سياسة مجلدات Hugging Face الافتراضية", "Структура папок Hugging Face по умолчанию")}
                <select
                  defaultValue={localStorage.hubLayoutMode || "project"}
                  onChange={(e) => {
                    localStorage.hubLayoutMode = e.target.value;
                  }}
                >
                  <option value="project">
                    {l("Project Folder (default)", "مجلد المشروع (افتراضي)", "Папка проекта (по умолчанию)")}
                  </option>
                  <option value="owner_project">
                    {l("Owner / Project", "المالك / المشروع", "Владелец / Проект")}
                  </option>
                  <option value="separate_revisions">
                    {l("Separate Revisions", "فصل المراجعات", "Отдельные ревизии")}
                  </option>
                  <option value="legacy">
                    {l("Legacy Layout", "البنية القديمة", "Старый формат")}
                  </option>
                </select>
              </label>
              {field(
                "auditMinutes",
                l(
                  "Library check every N minutes · 0 off",
                  "فحص المكتبة كل عدد دقائق · صفر للتعطيل",
                  "Проверка каждые N минут · 0 выкл.",
                ),
                "number",
              )}
              {options}
              {folder}
              <div className="grid2">
                {field(
                  "lanes",
                  l(
                    "Range connections budget · 1–6",
                    "ميزانية اتصالات التجزئة · من 1 إلى 6",
                    "Соединения для частей · 1–6",
                  ),
                  "number",
                )}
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
                  t("ملفات متزامنة · 1–24 أو صفر للكل", "Files · 1–24 or 0 for all"),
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
          {[...(tab===2||tab===3||tab===18?[tab]:[]),...(keepRepair||tab===17?[17]:[])].map(page=>(
            <div key={page} hidden={page!==tab} style={{display:page===tab?"contents":"none"}}>
            <Catalog updates={page===18} repairRoot={page===17?repairRoot:undefined} repairProject={root=>{setRepairRoot(root);navigate(17)}} mode={tab === 2 ? "library" : "history"}
              account={account}
              onQueueSync={(spec) => {
                const id = uid();
                const job: Job = {
                  ...c,
                  id,
                  batch: id,
                  repo: `hf/${spec.kind}/${spec.repo}`,
                  home: `https://huggingface.co/${spec.kind === "models" ? "" : spec.kind + "/"}${spec.repo}`,
                  name: spec.repo,
                  branch: spec.branch,
                  engine: "none",
                  ar,
                  hub: {
                    repo: spec.repo,
                    kind: spec.kind,
                    revision: spec.revision,
                    account,
                    cli: false,
                    folder: "",
                    import: false,
                    layoutMode: "project",
                    directTarget: true,
                    selectionMode: spec.selectionMode,
                    resolvedRoot: spec.root,
                  },
                  r: {
                    tag: spec.revision,
                    date: new Date().toISOString(),
                    pre: false,
                    latest: true,
                    body: "",
                    files: spec.files.map((f) => ({
                      name: f.name,
                      size: f.size,
                      digest: f.digest,
                      url: "",
                      source: false,
                      selected: true,
                    })),
                  },
                };
                queueHub(job);
              }}
              onHub={updateHub} rows={page===18?rows:rows.filter(r=>matches(r.job))} queue={queue} renderRow={report}
              l={l} note={note} refresh={() => hist.refetch()} />
            </div>))}

        <div hidden={tab !== 6}>
          <Repository dir={c.dir} />
        </div>
        <Hub completed={completed} config={c} patch={patch} url={tab===12||tab===16?explorer:repo} setUrl={tab===12||tab===16?explore:input}
          visible={tab===12||tab===16||(tab===0&&hfMode)} explore={tab===12} watchView={tab===16} onOpenExplorer={()=>navigate(12)} l={l} account={account} accounts={()=>navigate(8)}
          previous={tab===12||tab===16?undefined:previous} clear={()=>{review(undefined);show(undefined)}}
          validTime={timing!==2||scheduled>0} submit={queueHub} />
        <Watchlist
          visible={tab === 7}
          language={i.language}
          rows={libraryRows.filter(r=>!r.job.hub)}
          ready={hist.isSuccess}
          refresh={() => void hist.refetch()}
          edit={(repo, config) => {
            source(1);review(undefined);input(repo);
            set({ cfg: config });
            show(undefined);
            navigate(0);
          }}
        />
        <div hidden={tab !== 2}>
          <Integrity
            l={l}
            note={note}
            visible={tab === 2}
            rows={libraryRows}
            retry={retry}
            minutes={c.auditMinutes}
          />
        </div>
      </React.Suspense></main>
    </div>
  );
}
async function start() {
  try{await migrate({...defaults,...store.getState().cfg})}catch(e){window.alert("Hugging Face · "+String(e))}
  const raw = await invoke<string>("recover_queue");
  if (raw) {
    const { queue, held, halted, progress } = JSON.parse(raw) as {
      queue: Job[];
      held?: string[];
      halted?: boolean;
      progress?: Checkpoint[];
    };
    set({ queue, held: held || [], halted: !!halted });
    for (const { id, file, done, size, estimate } of progress || []) {
      if (!Number.isSafeInteger(done) || done <= 0 ||
          !Number.isSafeInteger(size) || size < 0 || (size && done > size))
        continue;
      samples.set(id + ":" + file, {
        id, file, done, size, estimate: Number.isSafeInteger(estimate) ? estimate : undefined, state: "restored", rate: 0, etaRate: 0, startedAt: 0, wait: 0, at: 0,
      });
    }
  }
  let tail = Promise.resolve();
  function report(error: unknown) {
    console.error(error);
    window.dispatchEvent(
      new CustomEvent("journal-error", { detail: String(error) }),
    );
  }
  let lastSavedVersion = -1;
  function snapshot(state: Store) {
    const ids = new Set(state.queue.map((job) => job.id));
    const progress: Checkpoint[] = [];
    for (const { id, file, done, size, estimate } of samples.values()) {
      if (done > 0 && ids.has(id)) progress.push({ id, file, done, size, estimate });
    }
    const body = JSON.stringify({
      queue: state.queue,
      held: state.held || [],
      halted: !!state.halted,
      progress,
    });
    // A failed write must not block the next snapshot or count as a saved queue.
    tail = tail.catch(() => {}).then(() => invoke<void>("recover_queue", { body }));
    void tail.catch(error=>{ lastSavedVersion=-1; report(error); });
  }
  window.setInterval(() => {
    const state = store.getState();
    if (!closing && state.queue.length && samples.size && lastSavedVersion !== checkpointVersion) {
      lastSavedVersion = checkpointVersion;
      snapshot(state);
    }
  }, 15000);
  store.subscribe((s, prev) => {
    if (
      s.queue !== prev.queue ||
      s.held !== prev.held ||
      s.halted !== prev.halted
    )
      snapshot(s);
  });
  if (!raw) snapshot(store.getState());

  // Both Alt+F4 and the title-bar button request a normal window close.
  // A reloaded WebView can leave older close listeners in the native window.
  // Finish once, after the latest queue write, without dispatching a second request.
  const win = getCurrentWindow();
  let closing = false;
  async function guardClose() {
    await win.onCloseRequested(async (event) => {
      event.preventDefault();
      if (closing) return;
      closing = true;
      try {
        snapshot(store.getState());
        let pending;
        do {
          pending = tail;
          await pending;
        } while (pending !== tail);
      } catch (error) {
        const warning = i18n.language === "ar"
          ? "تعذّر حفظ الطابور. هل تريد الإغلاق دون حفظ آخر التغييرات؟"
          : i18n.language === "ru"
            ? "Не удалось сохранить очередь. Закрыть без сохранения последних изменений?"
            : "Could not save the queue. Close without saving the latest changes?";
        if (!window.confirm(warning + "\n\n" + String(error))) {
          closing = false;
          return;
        }
      }
      try {
        await win.destroy();
      } catch (error) {
        closing = false;
        report(error);
      }
    });
  }
  await guardClose();
  const host = document.getElementById("root")! as HTMLElement & {coderaRoot?:ReturnType<typeof createRoot>};
  (host.coderaRoot ??= createRoot(host)).render(
    <QueryClientProvider client={qc}>
      <App />
    </QueryClientProvider>,
  );
}
start().catch((e) => {
  document.getElementById("root")!.textContent = String(e);
});
