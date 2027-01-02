import React,{useState,useEffect} from "react";
import {invoke} from "@tauri-apps/api/core";
import {open} from "@tauri-apps/plugin-dialog";
import {FolderOpen,ScanSearch,FolderCog,Undo2} from "lucide-react";
import {Smart} from "./Smart";
import {RepoSync} from "./RepoSync";
import {OrganizeModal} from "./OrganizeModal";

type L=(en:string,ar:string,ru:string)=>string;
type Input={root:string;repo:string;hf:boolean;mode:string;template:string};
type Result=Input & {metrics:Progress;kind:string;count:number;key:string;steps:{from:string;to:string;restore?:boolean}[];warnings:string[];duplicates:string[];choices:number[];input:Input};
type RecordItem={root:string;id:string;state:string};
type Props={root:string;l:L;busy:boolean;account:string;refresh:()=>Promise<unknown>;onQueueFiles:React.ComponentProps<typeof RepoSync>["onQueueFiles"]};
const call=<T,>(action:string,input:unknown)=>invoke<T>("repair",{action,input});
type EventRow={at:number;kind:string;tag:string};
function ProjectHistory({p,l}:{p:Result;l:L}){
 const [details,describe]=useState<{repo:string;id:string;version:number;files:number;events:number}>();
 const [events,set]=useState<EventRow[]>(),[error,fail]=useState("");
 function download(csv:boolean){
 const clean=(s:string)=>'"'+(/^[=+@\\s-]/.test(s)?"'":"")+s.replaceAll('"','""')+'"';
 const content=csv?["Time,Action,Tag",...(events||[]).map(r=>[new Date(r.at*1000).toISOString(),r.kind,r.tag].map(clean).join(","))].join("\r\n"):JSON.stringify({repo:p.repo,mode:p.input.mode,count:p.count,metrics:p.metrics,steps:p.steps,warnings:p.warnings,duplicates:p.duplicates,events},null,2);
 const a=document.createElement("a");a.download="Project-Report."+(csv?"csv":"json");a.href=URL.createObjectURL(new Blob([content],{type:csv?"text/csv":"application/json"}));a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000);
 }
 return <><div className="line"><button onClick={()=>{fail("");void call<EventRow[]>("events",p.input).then(set).catch(e=>fail(String(e)))}}>{l("Project History","سجل المشروع","История проекта")}</button>
 <button onClick={()=>void call<NonNullable<typeof details>>("details",p.input).then(describe).catch(e=>fail(String(e)))}>{l("Database Details","تفاصيل قاعدة البيانات","Сведения о базе")}</button>
 {details&&<p><bdi>{details.repo} · SQLite v{details.version} · {details.id}</bdi> · {l("Files","الملفات","Файлы")} {details.files} · {l("Events","الأحداث","События")} {details.events}</p>}
 <button onClick={()=>download(false)}>{l("Export Report","تصدير التقرير","Экспорт отчёта")} · JSON</button>
 {events&&<button onClick={()=>download(true)}>CSV</button>}</div>
 {error&&<p>{error}</p>}{events&&<div style={{maxHeight:240,overflow:"auto"}}>{events.map((e,i)=><p key={i}>{new Date(e.at*1000).toLocaleString()} · {e.kind} · <bdi>{e.tag}</bdi></p>)}</div>}</>
}
type Progress={waiting:boolean;idle:number;priority:boolean;active:boolean;paused:boolean;cancel:boolean;phase:string;file:string;total:number;bytes:number;files:number;done:number;cached:number;speed:number};
const control=(command:string)=>invoke<Progress>("repair_status",{command});
const size=(n:number)=>n>=1073741824?(n/1073741824).toFixed(2)+" GiB":n>=1048576?(n/1048576).toFixed(1)+" MiB":Math.round(n/1024)+" KiB";
function Monitor({l}:{l:L}){
 const [p,set]=useState<Progress>();
 useEffect(()=>{let live=true;
 const poll=async()=>{try{const x=await control("status");if(live)set(x)}catch{}};
 void poll();const timer=setInterval(poll,300);return()=>{live=false;clearInterval(timer)}},[]);
 if(!p?.active)return null;
 const percent=p.total?Math.min(p.done===p.files?100:99.9,p.bytes*100/p.total):0;
 const seconds=Math.ceil((p.total-p.bytes)/p.speed);
 const phases:Record<string,string>={inventory:l("Counting files","حصر الملفات","Подсчёт файлов"),scan:l("Checking files","فحص الملفات","Проверка файлов"),compare:l("Comparing records","مقارنة السجلات","Сравнение"),commit:l("Saving changes","حفظ التغييرات","Сохранение")};
 return <section className="card" role="status">
 <div className="line"><strong>{p.cancel?l("Cancelling…","جارٍ الإلغاء…","Отмена…"):p.paused?l("Paused","متوقف مؤقتًا","Приостановлено"):phases[p.phase]||p.phase}</strong>
 {p.phase==="scan"&&<b>{percent.toFixed(1)}%</b>}</div>
 {p.waiting&&<p role="alert">{l("Waiting for disk or archive processing","في انتظار القراءة أو معالجة الأرشيف","Ожидание чтения или архива")} · {p.idle}s</p>}
 {p.priority&&<small>{l("Downloads have priority","الأولوية للتحميلات","Приоритет загрузок")}</small>}
 <progress style={{width:"100%",accentColor:"var(--accent)"}} max={100} value={p.phase==="scan"&&p.total?percent:undefined}/>
 <p dir="ltr" style={{overflowWrap:"anywhere"}}>{p.file}</p>
 <div className="line">{p.done} / {p.files} · {l("Remaining","المتبقي","Осталось")} {p.files-p.done} ·  {l("Files","ملف","Файлов")} · {size(p.bytes)} / {size(p.total)} · {l("Cached","من الذاكرة المؤقتة","Из кеша")} {p.cached}
 {p.phase==="scan"&&!p.paused&&p.speed>0&&<> · {size(p.speed)}/s · {l("Bytes remaining ETA","الوقت التقريبي للقراءة","Осталось чтения")} ≈ {Math.floor(seconds/60)}:{String(seconds%60).padStart(2,"0")}</>}</div>
 {p.phase!=="commit"&&!p.cancel&&<div className="line"><button onClick={()=>void control(p.paused?"resume":"pause").then(set)}>{p.paused?l("Resume","استئناف","Продолжить"):l("Pause","إيقاف مؤقت","Пауза")}</button><button onClick={()=>void control("cancel").then(set)}>{l("Cancel","إلغاء","Отмена")}</button></div>}</section>
}
export function Repair({root,l,busy,account,refresh,onQueueFiles}:Props){
 const [roots,select]=useState(root?[root]:[]);
 const [typed,enter]=useState("");
 const [mode,choose]=useState("quick"),[repo,setRepo]=useState(""),[hf,setHF]=useState(false);
 const [template,name]=useState(()=>localStorage.repairTemplate||"");
 const [reports,show]=useState<Result[]>([]),[records,history]=useState<RecordItem[]>([]);
 const [working,wait]=useState(false),[message,note]=useState("");
 const [modal,setModal]=useState<{p:Result;action:"smart"|"flatten"|"link"|"update"|"repair"}>();
 const lang=document.documentElement.lang||"en";
 const [hashes,H]=useState(false),[archives,A]=useState(false),[force,F]=useState(false);
 const [workers,W]=useState(1),[eco,E]=useState(false);
 const locked=working||busy;
 const close=()=>setModal(undefined);
 const sync=()=>call<RecordItem[]>("history",{}).then(history);
 useEffect(()=>{void sync().catch(e=>note(String(e)))},[]);
 const run=async(fn:()=>Promise<void>)=>{
    wait(true);note("");
    try{await fn()}catch(e){note(String(e))}
    finally{wait(false);await sync().catch(e=>note(String(e)))}
 };
 const clear=()=>{show([]);note("")};
 useEffect(()=>{if(root&&!working){select([root]);enter("");setRepo("");setHF(false);clear()}},[root]);
 const resumeKey="codera.pendingScan.v1";
 type ScanInput=Input & {hashes:boolean;archives:boolean;force:boolean;workers:number;eco:boolean};
 const inspect=(inputs:ScanInput[])=>run(async()=>{
    clear();const result:Result[]=[];
    localStorage.setItem(resumeKey,JSON.stringify(inputs));
    try{
      for(const input of inputs){
        const p=await call<Result>("scan",input);
        result.push({...p,input,choices:p.steps.flatMap((s,i)=>input.mode==="custom"||s.from?[]:[i])});
        show([...result]);
      }
    }finally{localStorage.removeItem(resumeKey)}
 });
 const path=typed.trim().replace(/^"|"$/g,"").trim();
 const pathKey=(v:string)=>/^(?:[a-z]:|\\\\)/i.test(v)?v.replace(/\//g,"\\").replace(/\\+$/,"").toLowerCase():v;
 const targets=path&&!roots.some(x=>pathKey(x)===pathKey(path))?[...roots,path]:roots;
 const addFolder=()=>{
   if(targets!==roots){select(targets);if(targets.length>1)setRepo("");clear()}
   enter("");
 };
 const scan=()=>{
   if(!targets.length||working)return;
   addFolder();
   return inspect(targets.map(root=>({root,mode,hashes,archives,force,workers,eco,repo:targets.length===1?repo:"",hf,template})));
 };
 const resumed=React.useRef(false);
 useEffect(()=>{
    if(resumed.current||busy||working)return;
    const stored=localStorage.getItem(resumeKey);
    if(!stored)return;
    resumed.current=true;
    try{
      const inputs:ScanInput[]=JSON.parse(stored);
      if(!Array.isArray(inputs)||!inputs.length||inputs.some(x=>typeof x?.root!=="string"||!["quick","deep","custom"].includes(x.mode)))throw Error("Invalid scan");
      const first=inputs[0];select(inputs.map(x=>x.root));choose(first.mode);setRepo(first.repo);setHF(first.hf);
      name(first.template);W(first.workers);E(first.eco);F(first.force);H(first.hashes);A(first.archives);
      void inspect(inputs);
    }catch{localStorage.removeItem(resumeKey)}
 },[busy,working]);
 const apply=()=>run(async()=>{
   const selected=reports.filter(p=>p.choices.length);
   const preview=selected.flatMap(p=>[p.root,...p.choices.map(i=>p.steps[i].to)]);
   if(!window.confirm(l("Apply selected changes?","تنفيذ التعديلات المحددة؟","Применить изменения?")+"\n"+preview.join("\n")))return;
   for(const p of selected){
      await call("apply",{...p.input,key:p.key,choices:p.choices});
      show(old=>old.filter(r=>r.root!==p.root));
   }
   await refresh();note(l("Repair complete. Scan again to verify.","تم الإصلاح. أعد الفحص للتحقق.","Готово. Повторите проверку."));
 });
 const count=reports.reduce((n,p)=>n+p.choices.length,0);
 const tracked=(p:Result)=>run(async()=>{
   const names=await invoke<string[]>("organize_releases",{root:p.root,expected:null});
   if(!names.length){note(l("No registered releases to move","لا توجد إصدارات مسجلة للنقل","Нет релизов для переноса"));return}
   if(window.confirm(l("Move verified releases into Releases?","نقل الإصدارات المسجلة بعد التحقق إلى Releases؟","Перенести проверенные релизы?")+"\n"+names.join("\n"))){
     await invoke("organize_releases",{root:p.root,expected:names});clear();await refresh();
   }
 });
 const done=()=>{close();clear();void refresh()};
 const m=modal?.p;
 return <div className="repair">
 <section>
 <h3><FolderCog/>{l("1. Select projects","١. اختيار المشاريع","1. Выбор проектов")}</h3>
 <div className="line"><button onClick={()=>run(async()=>{
   const paths=await open({directory:true,multiple:true});
   if(paths){enter("");select(Array.isArray(paths)?paths:[paths]);clear();setRepo("");setHF(false)}
 })} disabled={working}><FolderOpen/>{l("Choose folders","اختيار المجلدات","Выбрать папки")}</button>
 {roots.map(p=><bdi key={p} style={{overflowWrap:"anywhere"}}>{p}</bdi>)}</div>
 <fieldset disabled={working}>
 <div className="line"><input dir="ltr" placeholder={l("Or paste a project folder path","أو الصق مسار مجلد المشروع","Или вставьте путь к проекту")} value={typed} onChange={e=>{enter(e.target.value);clear()}}
 onKeyDown={e=>{if(e.key==="Enter"&&!e.nativeEvent.isComposing&&path){e.preventDefault();addFolder()}}}/>
 <button disabled={!path} onClick={addFolder}>{l("Add Folder","إضافة مجلد","Добавить папку")}</button>
 {roots.length>0&&<button onClick={()=>{select([]);enter("");setHF(false);setRepo("");clear()}}>{l("Clear Selection","إلغاء التحديد","Сбросить")}</button>}</div>
 {targets.length===1&&<div className="line"><select aria-label={l("Source","المصدر","Источник")} value={hf?1:0} onChange={e=>{setHF(e.target.value==="1");clear()}}><option value="0">GitHub</option><option value="1">Hugging Face</option></select>
 <input className="grow" dir="ltr" value={repo} placeholder={l("Auto-detect or enter owner/repository","كشف تلقائي أو أدخل owner/repository","Авто или owner/repository")} onChange={e=>{setRepo(e.target.value);clear()}}/></div>}
 <label>{l("Release name template · blank keeps original names","قالب تسمية الإصدارات · اتركه فارغًا للحفاظ على الأسماء","Шаблон названия · пусто для исходных имён")}
 <input dir="ltr" placeholder="{project} {tag}" value={template} onChange={e=>{name(e.target.value);localStorage.repairTemplate=e.target.value;clear()}}/></label>
 <div className="line">{["quick","deep","custom"].map((v,i)=><button key={v} className={mode===v?"primary":""} onClick={()=>{choose(v);clear()}}>{[l("Quick Repair","إصلاح سريع","Быстрое"),l("Deep Repair","إصلاح عميق","Глубокое"),l("Custom Repair","إصلاح مخصص","Выборочное")][i]}</button>)}</div>
 <p>{l("Quick checks structure. Deep adds hashes, archives and duplicates. Custom starts with nothing selected. Manual moves always require selection.","السريع للبنية، والعميق للبصمات والأرشيفات والتكرار، والمخصص يبدأ دون تحديد. نقل الملفات اليدوية يتطلب اختيارها صراحةً.","Быстрое проверяет структуру. Глубокое проверяет хеши, архивы и копии. Выборочное без отметок.")}</p>
 {mode!=="quick"&&<div className="line"><label>{l("Parallel Files","الملفات المتوازية","Параллельные файлы")}<select value={workers} onChange={e=>W(Number(e.target.value))}>{[1,2,3,4].map(n=><option key={n}>{n}</option>)}</select></label><label><input type="checkbox" checked={eco} onChange={()=>E(!eco)}/>{l("Reduce Disk Load","تقليل ضغط القراءة","Снизить нагрузку")}</label></div>}
 {mode==="custom"&&<div className="line"><label><input type="checkbox" checked={hashes||archives} disabled={archives} onChange={()=>{H(!hashes);clear()}}/> SHA-256</label><label><input type="checkbox" checked={archives} onChange={()=>{A(!archives);clear()}}/>{l("Inspect Archives","فحص الأرشيفات","Проверить архивы")}</label></div>}
 {mode!=="quick"&&(mode==="deep"||hashes||archives)&&<label><input type="checkbox" checked={force} onChange={()=>{F(!force);clear()}}/>{l("Force Full Verification","إعادة التحقق الكامل دون استخدام النتائج السابقة","Полная проверка без кеша")}</label>}
 <button className="primary" disabled={!targets.length} onClick={scan}><ScanSearch/>{l("2. Analyze","٢. تحليل","2. Анализ")}</button>
 </fieldset>
 {busy&&<p>{l("You can analyze other folders now. Finish the queue to apply changes or undo repairs.","يمكنك فحص المجلدات الأخرى الآن. انتظر انتهاء الطابور لتطبيق التغييرات أو التراجع عنها.","Можно проверить другие папки. Для применения или отмены изменений дождитесь завершения очереди.")}</p>}
 {working&&<p>{l("You can switch pages during the scan.","يمكنك الانتقال إلى صفحات أخرى أثناء الفحص.","Во время проверки можно сменить страницу.")}</p>}
 {working&&<Monitor l={l}/>}
 <p role="status">{working?l("Working…","جارٍ التنفيذ…","Обработка…"):message}</p>
 </section>
 {reports.map(p=><section key={p.root} style={{overflowWrap:"anywhere"}}>
 <h3>{l("3. Preview","٣. المعاينة","3. Просмотр")} · {p.hf?"Hugging Face":p.repo?"GitHub":"?"} · {p.repo||l("Specify a source","حدّد المصدر","Укажите источник")}</h3>
 <bdi>{p.root}</bdi>
 <p>{l("Files","الملفات","Файлы")} {p.count} · {l("Review","للمراجعة","Проверка")} {p.warnings.length} · {l("Duplicates","التكرار","Копии")} {p.duplicates.length}</p>
 {[...p.warnings,...p.duplicates].slice(0,100).map((w,i)=><p key={i}><bdi>{w}</bdi></p>)}
 {p.steps.map((s,i)=><div key={i} className="line"><label><input type="checkbox" disabled={locked} checked={p.choices.includes(i)} onChange={()=>show(old=>old.map(x=>x!==p?x:{...x,choices:x.choices.includes(i)?x.choices.filter(k=>k!==i):[...x.choices,i]}))}/><bdi>{s.restore?l("Restore Backup","استعادة النسخة الاحتياطية","Восстановить копию"):s.from||l("Create","إنشاء","Создать")} → {s.to}</bdi></label></div>)}
 <fieldset disabled={locked}><div className="line">
 </div><ProjectHistory p={p} l={l}/>
 <button disabled={!p.repo} onClick={()=>run(async()=>{
 if(!window.confirm(l("Build a new inventory from local files? A verified backup can restore a damaged database. The original is preserved.","إنشاء جرد من الملفات المحلية؟ يمكن استعادة قاعدة تالفة من نسخة تحققنا منها. سنحتفظ بالأصل.","Создать индекс файлов? Повреждённая база восстанавливается из проверенной копии. Оригинал сохраняется.")+"\n"+p.root))return;
 const path=await call<string>("rebuild",{...p.input,key:p.key});clear();note(path)
 })}>{l("Rebuild Database","إعادة بناء القاعدة","Пересоздать базу")}</button><div className="line">
 {p.hf?<><button onClick={()=>setModal({p,action:"flatten"})}>{l("Flatten wrappers","تنظيم التداخل","Убрать обёртки")}</button>
 {(["link","update","repair"] as const).map((action,i)=><button key={action} onClick={()=>setModal({p,action})}>{[l("Link","ربط","Связать"),l("Update","تحديث","Обновить"),l("Missing files","الملفات الناقصة","Недостающие файлы")][i]}</button>)}</>:<>
 <button disabled={!p.repo} onClick={()=>run(async()=>{
   if(!window.confirm(l("Register a read-only inventory of this folder?","تسجيل جرد لهذا المجلد دون منح صلاحية حذف ملفاته؟","Сохранить инвентаризацию только для чтения?")+"\n"+p.root))return;
   await call("link",{...p.input,repo:p.repo,hf:false});await refresh();clear();note(l("Linked to library","تم الربط بالمكتبة","Добавлено в библиотеку"))
 })}>{l("Link Manual Project","ربط مشروع يدوي","Связать проект")}</button>
 <button onClick={()=>tracked(p)}>{l("Organize registered releases","تنظيم الإصدارات المسجلة","Перенос релизов")}</button>
 <button onClick={()=>setModal({p,action:"smart"})}>{l("Smart Update · missing files","تحديث ذكي · الملفات الناقصة","Обновить · недостающие файлы")}</button>
 <button onClick={()=>run(async()=>{const n=await invoke<number>("reindex",{root:p.root});await refresh();note(l("Imported","تم الاستيراد","Импортировано")+" · "+n)})}>{l("Import manifests","استيراد بيانات المكتبة","Импорт записей")}</button></>}
 </div></fieldset>
 </section>)}
 {reports.length>0&&<button className="primary" disabled={locked||!count} onClick={apply}>{l("4. Repair selected","٤. إصلاح المحدد","4. Исправить")} · {count}</button>}
 <section><h3>{l("Repair History","سجل الإصلاح","История исправлений")}</h3>
 {!records.length&&<p>{l("No repairs yet","لم تُنفّذ إصلاحات بعد","Нет записей")}</p>}
 {records.map(r=><div className="line" key={r.id}><bdi>{r.root}</bdi><em>{r.state==="undone"?l("Undone","تم التراجع","Отменено"):r.state==="pending"?l("Interrupted","غير مكتمل","Прервано"):r.state==="organized"?l("Organized","تم التنظيم","Упорядочено"):l("Repaired","تم الإصلاح","Исправлено")}</em>{r.state!=="undone"&&<button disabled={locked} onClick={()=>run(async()=>{
 if(window.confirm(l("Undo this repair? Generated files will be removed only if unchanged.","التراجع عن الإصلاح؟ ستُزال الملفات المولدة فقط إذا لم تتغير.","Отменить? Неизменённые созданные файлы будут удалены.")+"\n"+r.root)){
 await call("undo",{...r,repo:"",hf:false,mode,template});clear();await refresh()}
 })}><Undo2/>{l("Undo","تراجع","Отменить")}</button>}</div>)}</section>
 {m&&modal?.action==="smart"&&<Smart target={{repo:m.repo,roots:[m.root],initial:m.root}} l={l} close={close} refresh={refresh}/>}
 {m&&modal?.action==="flatten"&&<OrganizeModal initialRoot={m.root} lang={lang} l={l} onClose={close} onCompleted={done}/>}
 {m&&modal&&modal.action!=="smart"&&modal.action!=="flatten"&&<RepoSync mode={modal.action} initialRoot={m.root} repo={m.repo} kind={m.kind==="datasets"||m.kind==="spaces"?m.kind:"models"} branch="main" account={account} l={l} lang={lang} onClose={close} onLinked={done} onQueueFiles={onQueueFiles}/>}
 </div>
}
