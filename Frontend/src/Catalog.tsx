import React, { useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  ArrowLeft, ArrowRight, Archive, ChevronRight, Copy, FileDown,
  Folder, FolderInput, FolderOpen, FolderSync, History, Link2, RefreshCw, Search, ShieldCheck, Trash2, Undo2, Wrench,
} from "lucide-react";
import type { Job, Row } from "./main";
import "./Catalog.css";
import {Repair} from "./Repair";
import { FolderCog } from "lucide-react";
import {Smart, type Target} from "./Smart";
import { RepoSync } from "./RepoSync";
import { OrganizeModal } from "./OrganizeModal";
import { formatBytes } from "./format";
import { identitySearchText, parseProjectIdentity, type ProjectIdentity } from "./identity";
import { ProjectBadge } from "./ProjectBadge";
import { displayReleaseTag, isSnapshotTag } from "./naming";

type Entry = Row & {
  hiddenLibrary?: boolean;
  hiddenHistory?: boolean;
  libraryBatch?: number;
  historyBatch?: number;
};
type Props = {
  updates?:boolean;
  repairRoot?:string;
  repairProject:(root:string)=>void;
  onHub:(job:Job)=>void;
  onQueueSync?: (spec: {
    root: string;
    repo: string;
    kind: "models" | "datasets" | "spaces";
    branch: string;
    revision: string;
    selectionMode: "all" | "rules" | "manual";
    files: { name: string; size: number; digest: string }[];
  }) => void;
  account?: string;
  mode: "library" | "history";
  rows: Entry[];
  queue: Pick<Job, "id">[];
  renderRow: (row: Row) => React.ReactNode;
  l: (en: string, ar: string, ru: string) => string;
  note: (message: string) => void;
  refresh: () => Promise<unknown>;
};
type Group = {
  key: string;
  name: string;
  identity: ProjectIdentity;
  members: Entry[];
  roots: Set<string>;
  total: number;
};
type Request = { title: string; records: Entry[] };

const pageSize = 20;

function projects(rows: Entry[]) {
  const groups = new Map<string, Group>();
  for (const row of rows) {
    const identity = parseProjectIdentity(row.job.repo, row.job.hub);
    let group = groups.get(identity.key);
    if (!group) {
      group = {
        key: identity.key,
        name: identity.rawRepo,
        identity,
        members: [],
        roots: new Set(),
        total: 0,
      };
      groups.set(identity.key, group);
    }
    group.members.push(row);
    group.roots.add(row.root);
    group.total += row.result?.bytes || 0;
  }
  return groups;
}

function matches(row: Entry, key: string, l: Props["l"]) {
  if (!key) return true;
  const id = parseProjectIdentity(row.job.repo, row.job.hub);
  const tagText = isSnapshotTag(row.job.r.tag)
    ? `${row.job.r.tag} ${displayReleaseTag(row.job.r.tag, l)} source snapshot`
    : row.job.r.tag;
  return [
    identitySearchText(id, l),
    tagText,
    row.result?.path,
    row.root,
    row.error,
  ].some((part) => part?.toLowerCase().includes(key));
}

// History exports include only visible metadata, never job settings, URLs or credentials.
function exportHistory(rows: Entry[]) {
  const records = rows.map(({ job, time, state, result, root, summary }) => ({
    repository: job.repo, tag: job.r.tag, state,
    timestamp: new Date(time * 1000).toISOString(),
    root, path: result?.path, bytes: result?.bytes, files: result?.count,
    ...(summary ? { summary } : {}),
  }));
  const anchor = document.createElement("a");
  anchor.href = URL.createObjectURL(new Blob(
    [JSON.stringify({ schema: 1, records }, null, 2)], { type: "application/json" },
  ));
  anchor.download = "Archivist-history.json";
  anchor.click();
  setTimeout(() => URL.revokeObjectURL(anchor.href), 10000);
}

function UpdateProjects({rows,l,account,refresh,onQueueSync}:Props){
 const [limit,extend]=useState(50);
 const [query,search]=useState(""),[smart,openGit]=useState<Target>(),[hub,openHub]=useState<Entry|null>();
 const groups=useMemo(()=>Array.from(projects(rows.filter(r=>!r.hiddenLibrary&&r.state==="done"&&r.root&&matches(r,query.trim().toLowerCase(),l))).values()),[rows,query,l]);
 const spec=hub?.job.hub;
 return <section className="card update-projects">
 <h3><FolderSync size={21}/>{l("Update Downloaded Projects","تحديث المشاريع المحمّلة","Обновить загруженные проекты")}</h3>
 <p>{l("Choose a saved project or open a folder. Review new releases and missing files before downloading.","اختر مشروعًا محفوظًا أو افتح مجلدًا لمراجعة الإصدارات الجديدة والملفات الناقصة قبل التحميل.","Выберите проект или папку и проверьте новые версии и недостающие файлы.")}</p>
 <div className="line"><button className="primary" onClick={()=>openGit({repo:"",roots:[]})}><FolderOpen/>GitHub</button><button onClick={()=>openHub(null)}><FolderSync/>Hugging Face</button></div>
 <input type="search" placeholder={l("Search projects","البحث في المشاريع","Поиск проектов")} value={query} onChange={e=>search(e.target.value)}/>
 {groups.slice(0,limit).map(g=><div className="line update-row" key={g.key}><bdi className="grow">{g.name}</bdi>
 {g.members[0].job.hub?[...g.roots].map(root=><button key={root} title={root} onClick={()=>openHub(g.members.find(m=>m.root===root))}><RefreshCw/>Hugging Face · {root.split(/[\\/]/).pop()}</button>):<button onClick={()=>openGit({repo:g.name,roots:[...g.roots],initial:g.roots.size===1?g.members[0].root:undefined})}><RefreshCw/>{l("Update","تحديث","Обновить")}</button>}</div>)}
 {groups.length>limit&&<button onClick={()=>extend(limit+50)}>{l("Show More","عرض المزيد","Показать ещё")}</button>}
 {smart&&<Smart target={smart} close={()=>openGit(undefined)} l={l} refresh={refresh}/>}
 {hub!==undefined&&<RepoSync mode="update" initialRoot={hub?.root||""} repo={spec?.repo||""} kind={spec?.kind==="datasets"||spec?.kind==="spaces"?spec.kind:"models"} branch={hub?.job.branch||"main"} account={account||""} l={l} lang={document.documentElement.lang||"en"} onClose={()=>openHub(undefined)} onLinked={()=>{openHub(undefined);void refresh()}} onQueueFiles={s=>onQueueSync?.(s)}/>}
 </section>
}
export function Catalog({repairRoot,repairProject,...props}:Props){
  if(props.updates)return <UpdateProjects {...props} repairProject={repairProject}/>;
  if(repairRoot!==undefined) return <Repair root={repairRoot} l={props.l} busy={!!props.queue.length} account={props.account||""} refresh={props.refresh} onQueueFiles={spec=>props.onQueueSync?.(spec)}/>;
  return <BrowserCatalog {...props} repairProject={repairProject}/>;
}
function BrowserCatalog({repairProject, onHub, onQueueSync, account = "", mode, rows, queue, renderRow, l, note, refresh }: Props) {
  const library = mode === "library";
  const [smart,update]=useState<Target>();
  const [repoSyncModal, setRepoSyncModal] = useState<{
    mode: "verify" | "update" | "repair" | "link";
    root: string;
    repo: string;
    kind: "models" | "datasets" | "spaces";
    branch: string;
    revision?: string;
    rowId?: string;
  } | null>(null);
  const [organizeRoot, setOrganizeRoot] = useState<string | null>(null);
  const [selectedRootIdx, setSelectedRootIdx] = useState(0);
  React.useEffect(()=>{if(library && !sessionStorage.smartOpened)void invoke<Target|null>("smart_launch").then(value=>{if(value){sessionStorage.smartOpened="1";update(value)}})},[library]);
  const [project, setProject] = useState("");
  const [search, setSearch] = useState("");
  const [state, setState] = useState("");
  const [order, setOrder] = useState("new");
  const [selected, setSelected] = useState(new Set<string>());
  const [page, setPage] = useState(0);
  const [busy, setBusy] = useState(false);
  const [request, setRequest] = useState<Request>();
  const [message, setMessage] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);

  const { entries, groups, undo, removed } = useMemo(() => {
    const entries: Entry[] = [];
    let undo = 0, removed = 0;
    for (const row of rows) {
      if (library && row.state !== "done") continue;
      if (library ? row.hiddenLibrary : row.hiddenHistory) {
        const batch = (library ? row.libraryBatch : row.historyBatch) || 0;
        if (batch > undo) {
          undo = batch;
          removed = 0;
        }
        if (batch === undo) removed++;
      } else entries.push(row);
    }
    entries.sort((a, b) => b.time - a.time);
    return { entries, groups: library ? projects(entries) : new Map<string, Group>(), undo, removed };
  }, [rows, library]);
  const current = groups.get(project);
  const overview = library && !current;
  const key = search.trim().toLowerCase();
  const lang = document.documentElement.lang || "en";
  const items = useMemo(() => {
    if (overview) {
      const data = Array.from(groups.values())
        .filter((g) => !key || g.members.some((row) => matches(row, key, l)));
      if (order === "size") data.sort((a, b) => b.total - a.total);
      if (order === "name") data.sort((a, b) => a.identity.displayName.localeCompare(b.identity.displayName) || a.key.localeCompare(b.key));
      return data;
    }
    const data = (current?.members || entries)
      .filter((row) => (!state || row.state === state) && matches(row, key, l));
    if (order === "size") data.sort((a, b) => (b.result?.bytes || 0) - (a.result?.bytes || 0));
    if (order === "name") data.sort((a, b) =>
      parseProjectIdentity(a.job.repo, a.job.hub).displayName.localeCompare(parseProjectIdentity(b.job.repo, b.job.hub).displayName) ||
      a.job.repo.localeCompare(b.job.repo) ||
      a.job.r.tag.localeCompare(b.job.r.tag, undefined, { numeric: true }));
    return data;
  }, [overview, current, entries, groups, key, state, order, lang]);
  const queued = useMemo(() => new Set(queue.map((job) => job.id)), [queue]);
  const available = (r: Entry) => !queued.has(r.job.id);
  const last = Math.max(0, Math.ceil(items.length / pageSize) - 1);
  const index = Math.min(page, last);
  const visible = items.slice(index * pageSize, (index + 1) * pageSize);
  const itemId = (item: Group | Entry) => "members" in item ? item.key : item.job.id;
  const members = (item: Group | Entry) => "members" in item ? item.members : [item];
  const selectable = visible.filter((item) => members(item).every(available)).map(itemId);
  const picked = items.filter((item) => selected.has(itemId(item))).flatMap(members);
  const allChecked = !!selectable.length && selectable.every((id) => selected.has(id));

  const projectsLabel = l("Projects", "المشاريع", "Проекты");
  const recordsLabel = library ? l("Archives", "الأرشيفات", "Архивы") : l("Records", "السجلات", "Записи");
  const foldersLabel = l("Folders", "المجلدات", "Папки");
  const removeLabel = l("Remove selected", "إزالة المحدد", "Убрать выбранные");
  const clearLabel = current ? l("Remove project", "إزالة المشروع", "Убрать проект")
    : library ? l("Clear library", "مسح المكتبة", "Очистить библиотеку")
      : l("Clear history", "مسح السجل", "Очистить историю");
  const searchLabel = l("Search by project, tag or path", "ابحث بالمشروع أو الإصدار أو المسار", "Проект, тег или путь");
  const sortLabel = l("Sort by", "ترتيب حسب", "Сортировать по");
  const pageLabel = l("Select page", "تحديد الصفحة", "Выбрать страницу");

  function reset(next = "") {
    setSearch(next);
    setPage(0);
    setSelected(new Set());
    setMessage("");
  }

  function navigate(next: string) {
    setProject(next);
    setSelectedRootIdx(0);
    setOrder("new");
    reset();
    dialog.current?.closest("main")?.scrollTo({ top: 0 });
  }

  function toggle(ids: string[], add: boolean) {
    const updated = new Set(selected);
    for (const id of ids) {
      if (add) updated.add(id);
      else updated.delete(id);
    }
    setSelected(updated);
  }

  async function run(action: () => Promise<void>) {
    if (busy) return;
    setBusy(true);
    setMessage("");
    try {
      await action();
    } catch (e) {
      note(String(e));
      setMessage(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function reindex() {
    const root = await open({ directory: true });
    if (!root) return;
    try {
      const count = await invoke<number>("reindex", { root });
      reset();
      setMessage(l("Archives added or restored", "الأرشيفات المضافة أو المستعادة", "Добавлено или восстановлено") + " · " + count);
    } finally {
      // The importer can index valid archives before finding a damaged one.
      await refresh();
    }
  }

  function confirmRemoval(title: string, records: Entry[]) {
    if (!records.length || busy) return;
    setRequest({ title, records });
    dialog.current?.showModal();
  }

  async function change(restore: boolean) {
    const records = restore ? [] : (request?.records || [])
      .map(({ job, state, time }) => ({ id: job.id, state, time }));
    const count = await invoke<number>("catalog_change", {
      scope: mode, records, undo: restore ? undo : null,
    });
    reset();
    await refresh();
    if (restore) setMessage(l("Restored", "تمت الاستعادة", "Восстановлено") + " · " + count);
  }

  const all = current?.members || entries;
  const removable = all.filter(available);
  const selectedCount = items.filter((item) => selected.has(itemId(item))).length;
  return (
    <div className="catalog" data-mode={mode} aria-busy={busy}>
      <dialog ref={dialog} aria-labelledby="catalog-title" onClose={() => setRequest(undefined)}>
        <h2 id="catalog-title">{request?.title}</h2>
        <p>{recordsLabel} · {request?.records.length}</p>
        <p>{Array.from(new Set(request?.records.map((r) => {
          const id = parseProjectIdentity(r.job.repo, r.job.hub);
          return id.displayName;
        }))).slice(0, 4).join(" · ")}</p>
        <p>{library
          ? l("Only library entries will be removed. Files and history stay intact. You can undo this action.",
              "ستُزال التسجيلات من المكتبة فقط. ستبقى الملفات والسجل كما هما، ويمكنك التراجع.",
              "Исчезнут только записи библиотеки. Файлы и история сохранятся. Действие можно отменить.")
          : l("Only history entries will be removed. Files and the library stay intact. You can undo this action.",
              "ستُزال العمليات من السجل فقط. ستبقى الملفات والمكتبة كما هما، ويمكنك التراجع.",
              "Исчезнут только записи истории. Файлы и библиотека сохранятся. Действие можно отменить.")}</p>
        {request?.title === clearLabel && <p>{l(
          "Includes all pages and filtered-out entries. Queued downloads are excluded.",
          "يشمل جميع الصفحات حتى السجلات التي أخفاها البحث أو التصفية، ويستثني التنزيلات في الطابور.",
          "Включает все страницы и скрытые фильтрами записи, кроме загрузок в очереди.",
        )}</p>}
        <div className="wrap">
          <button onClick={() => dialog.current?.close()}>{l("Cancel", "إلغاء", "Отмена")}</button>
          <button id="confirm-cleanup" className="danger" disabled={busy}
            onClick={() => { dialog.current?.close(); void run(() => change(false)); }}>
            {l("Confirm removal", "تأكيد الإزالة", "Подтвердить удаление")}
          </button>
        </div>
      </dialog>

      {smart&&<Smart target={smart} l={l} close={()=>update(undefined)} refresh={refresh}/>}
      {repoSyncModal && (
        <RepoSync
          mode={repoSyncModal.mode}
          initialRoot={repoSyncModal.root}
          repo={repoSyncModal.repo}
          kind={repoSyncModal.kind}
          branch={repoSyncModal.branch}
          revision={repoSyncModal.revision}
          rowId={repoSyncModal.rowId}
          account={account}
          l={l}
          lang={lang}
          onClose={() => setRepoSyncModal(null)}
          onQueueFiles={(spec) => {
            onQueueSync?.(spec);
          }}
          onLinked={() => void refresh()}
        />
      )}
      {organizeRoot !== null && (
        <OrganizeModal
          initialRoot={organizeRoot}
          l={l}
          lang={lang}
          onClose={() => setOrganizeRoot(null)}
          onCompleted={() => void refresh()}
        />
      )}
      <section className="catalog-actions">
        {library && !current && (
          <div className="catalog-top">
            <button id="smart-open" onClick={()=>update({repo:"",roots:[]})}>{l("Smart Archive Update","التحديث الذكي للأرشيف","Обновление архива")}</button>
            <button id="link-folder-btn" onClick={() => setRepoSyncModal({ mode: "link", root: "", repo: "", kind: "models", branch: "main" })}>
              <Link2 size={16} />{l("Import / Link Folder", "استيراد أو ربط مجلد", "Привязать папку")}
            </button>
            <button id="organize-repo-btn" onClick={() => setOrganizeRoot("")}>
              <FolderSync size={16} />{l("Organize Existing Repository", "تنظيم مجلد مستودع قائم", "Организовать папку")}
            </button>
          </div>
        )}
        {current && (() => {
          const rootsArr = Array.from(current.roots);
          const safeIdx = Math.min(selectedRootIdx, Math.max(0, rootsArr.length - 1));
          const activeRoot = rootsArr[safeIdx] || "";
          const activeMember = current.members.find((m) => m.root === activeRoot) || current.members[0];
          const isHubProj = !!activeMember?.job.hub;
          return <>
            <div className="catalog-top">
              <button className="catalog-back" onClick={() => navigate("")}>
                <ArrowLeft className="catalog-arrow" size={16} />{projectsLabel}
              </button>
              {activeRoot && <button onClick={()=>repairProject(activeRoot)}><FolderCog size={16}/>{l("Project Repair","إصلاح المشاريع","Восстановление проектов")}</button>}
              <ProjectBadge identity={current.identity} l={l} />
              <em dir="ltr">{formatBytes(current.total, lang)}</em>
            </div>
            {rootsArr.length > 1 && (
              <div className="catalog-top">
                <label className="grow">
                  {l("Select copy / root folder", "اختر النسخة أو مجلد الجذر", "Выберите копию")}
                  <select value={safeIdx} onChange={(e) => setSelectedRootIdx(+e.target.value)}>
                    {rootsArr.map((r, idx) => (
                      <option key={r} value={idx} dir="ltr">{r}</option>
                    ))}
                  </select>
                </label>
              </div>
            )}
            <div className="catalog-top">
              <button onClick={() => {
                if (isHubProj) {
                  setRepoSyncModal({
                    mode: "update",
                    root: activeRoot,
                    repo: activeMember.job.hub!.repo,
                    kind: activeMember.job.hub!.kind,
                    branch: activeMember.job.branch || "main",
                    revision: activeMember.job.hub!.revision,
                    rowId: activeMember.job.id,
                  });
                } else {
                  update({ repo: current.name, roots: [activeRoot] });
                }
              }}>
                <RefreshCw size={15} />{l("Update", "تحديث", "Обновить")}
              </button>
              <button onClick={() => {
                if (isHubProj) {
                  setRepoSyncModal({
                    mode: "verify",
                    root: activeRoot,
                    repo: activeMember.job.hub!.repo,
                    kind: activeMember.job.hub!.kind,
                    branch: activeMember.job.branch || "main",
                    revision: activeMember.job.hub!.revision,
                    rowId: activeMember.job.id,
                  });
                } else {
                  void run(async () => {
                    const s = await invoke<string>("audit", { id: activeMember.job.id });
                    setMessage(s === "Verified" ? l("Verified", "تم التحقق", "Проверено") : s);
                  });
                }
              }}>
                <ShieldCheck size={15} />{l("Verify", "فحص", "Проверить")}
              </button>
              <button onClick={() => {
                if (isHubProj) {
                  setRepoSyncModal({
                    mode: "repair",
                    root: activeRoot,
                    repo: activeMember.job.hub!.repo,
                    kind: activeMember.job.hub!.kind,
                    branch: activeMember.job.branch || "main",
                    revision: activeMember.job.hub!.revision,
                    rowId: activeMember.job.id,
                  });
                } else {
                  update({ repo: current.name, roots: [activeRoot] });
                }
              }}>
                <Wrench size={15} />{l("Repair", "إصلاح", "Восстановить")}
              </button>
              <button onClick={() => setOrganizeRoot(activeRoot)}>
                <FolderSync size={15} />{l("Organize Existing Repository", "تنظيم المجلد", "Организовать")}
              </button>
              <button onClick={() => void run(() => invoke("open_folder", { path: activeRoot }))}>
                <FolderOpen size={15} />{l("Open Folder", "فتح المجلد", "Открыть папку")}
              </button>
            </div>
            <details>
              <summary><Folder size={16}/>{foldersLabel} · {current.roots.size}</summary>
              {rootsArr.map((path) => (
                <div className="catalog-path" key={path}>
                  <span dir="ltr">{path}</span>
                  <button title={l("Copy path", "نسخ المسار", "Копировать путь")}
                    onClick={() => void run(async () => {
                      await navigator.clipboard.writeText(path);
                      setMessage(l("Path copied", "تم نسخ المسار", "Путь скопирован"));
                    })}><Copy size={15} /></button>
                </div>
              ))}
            </details>
          </>;
        })()}
        <div className="catalog-top">
          <b>{overview ? projectsLabel : recordsLabel} · {items.length}</b>
          <span className="catalog-space"/>
          {library && <button id="import-project" disabled={busy} onClick={() => void run(reindex)}>
            <FolderInput size={16}/>{l("Import / reindex", "استيراد أو إعادة فهرسة", "Импорт / обновление")}
          </button>}
          {current && <button id="project-report" className="primary" disabled={busy}
            onClick={() => void run(async () => {
              const dir = await open({ directory: true });
              if (dir) setMessage(await invoke<string>("report", { dir, repo: current.name }));
            })}>
            <FileDown size={16}/>{l("Project report", "تقرير المشروع", "Отчёт по проекту")}
          </button>}
          {!library && <button id="history-report" disabled={!items.length || busy}
            onClick={() => exportHistory(items as Entry[])}>
            <FileDown size={16}/>{l("Export results", "تصدير النتائج", "Экспорт результатов")}
          </button>}
          <button id="catalog-clear" disabled={busy || !removable.length}
            onClick={() => confirmRemoval(clearLabel, removable)}>
            <Trash2 size={16}/>{clearLabel}
          </button>
        </div>

        <div className="catalog-filter">
          <label><Search size={17}/>
            <input type="search" placeholder={searchLabel} aria-label={searchLabel}
              value={search} onChange={(e) => reset(e.target.value)}/>
          </label>
          {!library && <select value={state} aria-label={l("Status", "الحالة", "Статус")}
            onChange={(e) => { setState(e.target.value); reset(search); }}>
            <option value="">{l("All states", "كل الحالات", "Все статусы")}</option>
            <option value="done">{l("Completed", "مكتمل", "Завершено")}</option>
            <option value="failed">{l("Failed", "فشل", "Ошибка")}</option>
            <option value="cancelled">{l("Stopped", "متوقف", "Остановлено")}</option>
            <option value="active">{l("Active", "نشط", "В процессе")}</option>
          </select>}
          <select value={order} aria-label={sortLabel}
            onChange={(e) => { setOrder(e.target.value); setPage(0); }}>
            <option value="new">{l("Most recent", "الأحدث", "Сначала новые")}</option>
            <option value="size">{l("Largest", "الأكبر حجمًا", "Сначала крупные")}</option>
            <option value="name">{l("Name", "الاسم", "Название")}</option>
          </select>
        </div>

        {!!items.length && <div className="catalog-top catalog-select">
          <label className="check">
            <input type="checkbox" aria-label={pageLabel} checked={allChecked} disabled={busy || !selectable.length}
              ref={(input) => { if (input) input.indeterminate = !allChecked && selectable.some((id) => selected.has(id)); }}
              onChange={(e) => toggle(selectable, e.target.checked)}/>
            {pageLabel}
          </label>
          {!!picked.length && <button disabled={busy || !picked.every(available)}
            onClick={() => confirmRemoval(removeLabel, picked)}>
            <Trash2 size={15}/>{removeLabel} · {selectedCount}
          </button>}
          <span className="catalog-space"/>
          {last > 0 && <>
            <button disabled={!index} title={l("Previous page", "الصفحة السابقة", "Назад")}
              onClick={() => setPage(index - 1)}><ArrowLeft className="catalog-arrow" size={16}/></button>
            <small dir="ltr">{index + 1} / {last + 1}</small>
            <button disabled={index === last} title={l("Next page", "الصفحة التالية", "Далее")}
              onClick={() => setPage(index + 1)}><ArrowRight className="catalog-arrow" size={16}/></button>
          </>}
        </div>}
      </section>

      {(!!undo || message || busy) && <div className="catalog-feedback" role="status">
        {busy ? l("Working…", "جارٍ التنفيذ…", "Обработка…") : <>
          {message && <span>{message}</span>}
          {!!undo && <button id="catalog-undo" onClick={() => void run(() => change(true))}>
            <Undo2 size={16}/>{l("Undo removal", "تراجع عن الإزالة", "Вернуть удалённые")} · {removed}
          </button>}
        </>}
      </div>}

      {!items.length && <article className="empty">
        {library ? <Archive/> : <History/>}
        <strong>{entries.length
          ? l("No matches", "لا توجد نتائج", "Нет совпадений")
          : library ? l("No archives yet", "لا توجد أرشيفات بعد", "Архивов пока нет")
            : l("No history yet", "لا توجد عمليات بعد", "История пуста")}</strong>
        {(state || key) && <button onClick={() => { reset(); setState(""); }}>
          {l("Reset filters", "مسح عوامل التصفية", "Сбросить фильтры")}
        </button>}
      </article>}

      {visible.map((item) => {
        const id = itemId(item), records = members(item);
        const name = "members" in item
          ? item.identity.displayName
          : parseProjectIdentity(item.job.repo, item.job.hub).displayName + " " + displayReleaseTag(item.job.r.tag, l);
        const locked = busy || !records.every(available);
        const remove = l("Remove", "إزالة", "Убрать") + " " + name;
        return <div key={id} className={"catalog-row" + (selected.has(id) ? " is-checked" : "")}>
          <input type="checkbox" checked={selected.has(id)} aria-label={name} disabled={locked}
            onChange={(e) => toggle([id], e.target.checked)}/>
          {"members" in item ?
            <button className="catalog-project" onClick={() => navigate(item.key)}>
              <span className="catalog-icon"><Folder size={21}/></span>
              <span className="catalog-title">
                <ProjectBadge identity={item.identity} l={l} />
                <small>{recordsLabel} · {item.members.length}　{foldersLabel} · {item.roots.size}</small>
              </span>
              <span className="catalog-stats" dir="ltr">
                {formatBytes(item.total, lang)}
                <small>{new Date(item.members[0].time * 1000).toLocaleDateString()}</small>
              </span>
              <ChevronRight className="catalog-arrow" size={18}/>
            </button> : renderRow(item)}
          {"members" in item&&<button disabled={locked} className="smart-project" onClick={()=>item.members[0].job.hub?onHub(item.members[0].job):update({repo:item.name,roots:Array.from(item.roots)})}>{l("Update","تحديث","Обновить")}</button>}
          <button className="catalog-remove" disabled={locked} title={remove}
            aria-label={remove} onClick={() => confirmRemoval(remove, records)}>
            <Trash2 size={16}/>
          </button>
        </div>;
      })}
    </div>
  );
}
