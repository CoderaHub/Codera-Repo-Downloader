import { useEffect, useRef, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

type Preview = { sha: string; bytes: number; count: number; hf: boolean; folder: string; sample: string[] };

type Status = "queued"|"active"|"paused"|"cancelled"|"failed"|"done";
type Job = {
  id:string; url:string; revision:string; include:string; exclude:string;
  dir:string; cli:boolean; total:number; status:Status; time:number; result?:string;
};
const storage = "archivist.hub.v1";
function restore():Job[] {
  try {
    return JSON.parse(localStorage.getItem(storage) || "[]").map((j:Job)=>
      ["active","queued"].includes(j.status) ? {...j,status:"paused"} : j);
  } catch { return []; }
}
const size = (n:number) => n < 1024 ? n+" B" : n < 1048576 ? (n/1024).toFixed(1)+" KiB" : (n/1048576).toFixed(2)+" MiB";
type Props = { dir:string; tab:number; held:boolean; onPending:(n:number)=>void; l:(en:string,ar:string,ru:string)=>string };
export function Hub({ dir, l, tab, held, onPending }:Props) {
  const [jobs,setJobs]=useState(restore);
  const [token,auth]=useState("");
  const [meter,measure]=useState({bytes:0,speed:0,file:""});
  const stop=useRef<Status|null>(null);
  const lock=useRef(false);
  const [stopping,setStopping]=useState(false);
  const [storageError,setStorageError]=useState(false);
  const pending=jobs.filter(j=>["queued","active","paused"].includes(j.status));
  useEffect(()=>{
    onPending(pending.length);
    try { localStorage.setItem(storage,JSON.stringify(jobs)); setStorageError(false); }
    catch { setStorageError(true); }
  },[jobs]);
  function update(id:string, status:Status, result?:string) {
    setJobs(list=>list.map(j=>j.id===id ? {...j,status,result,time:Date.now()} : j));
  }
  async function interrupt(id:string, status:Status) {
    stop.current=status;
    setStopping(true);
    try { await invoke("hub_transfer",{request:{id,stop:true},progress:new Channel<string>()}); }
    catch(e) { stop.current=null; setStopping(false);report(String(e)); }
  }
  const [form, set] = useState({ url:"", revision:"", include:"", exclude:"" });
  const [folder, choose] = useState("");
  const [preview, show] = useState<Preview>();
  const [busy, wait] = useState(false);
  const [cli, useCli] = useState(false);
  const [log, report] = useState("");
  useEffect(()=>{
    const job=jobs.find(j=>j.status==="queued");
    if (!job || held || lock.current || busy) return;
    lock.current=true;
    stop.current=null;
    update(job.id,"active");
    measure({bytes:0,speed:0,file:""});
    const progress=new Channel<string>();
    let last=-1, time=performance.now();
    progress.onmessage=line=>{
      if(line==="!stop"){stop.current=null;setStopping(false);return;}
      if(!line.startsWith("@")) {measure(m=>({...m,file:line}));return;}
      const bytes=Math.min(job.total,Number(line.slice(1)));
      const now=performance.now();
      const speed=last<0 || now-time<150 ? 0 : Math.max(0,1000*(bytes-last)/(now-time));
      last=bytes;time=now;
      measure(m=>({...m,bytes,speed}));
    };
    invoke<string>("hub_transfer",{request:{...job,download:true,token:token.trim()},progress})
      .then(result=>update(job.id,"done",result.replace(/^OK /,"")))
      .catch(err=>String(err)==="Stopped" ? update(job.id,stop.current || "paused") : update(job.id,"failed",String(err)))
      .finally(()=>{lock.current=false;setStopping(false);});
  },[jobs,held,busy]);
  function enqueue(){
    if(!preview)return;
    const job:Job={...form,id:crypto.randomUUID(),revision:preview.sha,dir:folder||dir,cli,total:preview.bytes,status:"queued",time:Date.now()};
    setJobs(old=>[...old,job]);
    show(undefined);
    report(l("Added to queue","أُضيف إلى قائمة الانتظار","Добавлено в очередь"));
  }
  const states:Record<Status,string>={
    active:l("Downloading","جارٍ التنزيل","Загрузка"), queued:l("Queued","بانتظار التنزيل","В очереди"),
    paused:l("Paused","متوقف مؤقتًا","Приостановлено"), cancelled:l("Cancelled","ملغى","Отменено"),
    failed:l("Failed","تعذّر التنزيل","Ошибка"),done:l("Verified","تم التحقق","Проверено")
  };
  const visible=tab===2 ? jobs.filter(j=>j.status==="done").reverse() :
    tab===3 ? jobs.filter(j=>!pending.includes(j)).reverse() : pending;
  const records=visible.length>0 && <section className="card" style={{display:"grid",gap:12,padding:16,marginBlock:12,minWidth:0}}>
    <strong>Hugging Face · {visible.length}</strong>
    {visible.map(j=><article key={j.id} style={{display:"grid",gap:8,overflowWrap:"anywhere",borderTop:"1px solid currentColor",paddingTop:12}}>
      <bdi>{j.url.replace("https://huggingface.co/","")} · {j.revision.slice(0,8)} · {size(j.total)} · {j.cli?"hf":"curl"}</bdi>
      <small>{states[j.status]} · {new Date(j.time).toLocaleString()} · <bdi>{j.include || "*"} {j.exclude && "− "+j.exclude}</bdi></small>
      {j.status==="active" && <>
        <progress style={{width:"100%"}} value={meter.bytes} max={j.total||1}/>
        <bdi>{meter.file} · {size(meter.bytes)} / {size(j.total)} · {size(meter.speed)}/s · {meter.speed ? Math.ceil((j.total-meter.bytes)/meter.speed)+" s" : "—"}</bdi>
      </>}
      {j.result && <bdi>{j.result}</bdi>}
      <div style={{display:"flex",gap:8,flexWrap:"wrap"}}>
        {j.status==="active" && <button disabled={stopping} onClick={()=>interrupt(j.id,"paused")}>{l("Pause","إيقاف مؤقت","Пауза")}</button>}
        {j.status==="queued" && <button onClick={()=>update(j.id,"paused")}>{l("Hold","تعليق","Пауза")}</button>}
        {pending.includes(j) && <button disabled={stopping} onClick={()=>j.status==="active"?interrupt(j.id,"cancelled"):update(j.id,"cancelled")}>{l("Cancel","إلغاء","Отменить")}</button>}
        {["paused","failed","cancelled"].includes(j.status) && <button onClick={()=>update(j.id,"queued")}>{l("Resume","استكمال","Продолжить")}</button>}
        {j.status==="done" && <button onClick={()=>navigator.clipboard.writeText(j.result||"")}>{l("Copy path","نسخ المسار","Копировать путь")}</button>}
        {!pending.includes(j) && <button onClick={()=>setJobs(old=>old.filter(x=>x.id!==j.id))}>{l("Forget record only","حذف السجل فقط","Удалить только запись")}</button>}
      </div>
    </article>)}
  </section>;
  if (![1,2,3,12].includes(tab)) return null;
  const warning=storageError && <p role="alert">{l("History could not be saved","تعذّر حفظ السجل","Не удалось сохранить историю")}</p>;
  if(tab!==12)return <>{warning}{records}</>;
  async function run() {
    wait(true);
    report(l("Connecting…","جارٍ الاتصال…","Подключение…"));
    const progress = new Channel<string>();
    progress.onmessage = report;
    try {
      const request={...form,id:crypto.randomUUID(),token:token.trim(),download:false};
      const result=await invoke<string>("hub_transfer",{request,progress});
      {
        const info:Preview = JSON.parse(result);
        show(info);
        if (!info.hf) useCli(false);
        report("");
      }
    } catch (error) { report(String(error)); }
    finally { wait(false); }
  }
  const field = (key:keyof typeof form, label:string, hint:string) =>
    <label style={{display:"grid",gap:6}}>{label}
      <input dir="ltr" disabled={busy} placeholder={hint} value={form[key]}
        onChange={e=>{set({...form,[key]:e.target.value});show(undefined);report("");}} />
    </label>;
  return <>{warning}<section className="card" style={{display:"grid",gap:16,padding:20,overflowWrap:"anywhere"}}>
    <strong>{l("Models, datasets and spaces","النماذج ومجموعات البيانات والتطبيقات ","Модели, наборы данных и приложения")}</strong>
    <label style={{display:"grid",gap:6}}>{l("Read token · session only","رمز قراءة اختياري للجلسة فقط","Токен чтения на сеанс")}
      <input type="password" dir="ltr" autoComplete="off" value={token} onChange={e=>{auth(e.target.value);show(undefined);}} placeholder="hf_…" />
    </label>
    {field("url",l("Repository URL","رابط المستودع","Ссылка"),"https://huggingface.co/TelegramMessenger/TinyASR")}
    <div style={{display:"grid",gridTemplateColumns:"repeat(auto-fit,minmax(150px,1fr))",gap:12}}>
      {field("revision",l("Revision","المراجعة","Ревизия"),"main")}
      {field("include",l("Include","تضمين","Включить"),"models/*")}
      {field("exclude",l("Exclude","استبعاد","Исключить"),"*.bin")}
    </div>
    <small>{l("Leave filters blank for the entire repository.","اترك المرشحات فارغة لتنزيل المستودع بالكامل.","Без фильтров загружается весь репозиторий.")}</small>
    <button disabled={busy} onClick={async()=>{const path=await open({directory:true});if(typeof path==="string") choose(path);}}>
      {l("Destination","مجلد الحفظ","Папка")} · <bdi>{folder || dir || "…"}</bdi>
    </button>
    <button disabled={busy || !form.url.trim()} onClick={()=>run()}>{l("Preview","معاينة","Просмотр")}</button>
    {preview && <>
      <strong>{preview.count} {l("files","ملف","файлов")} · {preview.bytes.toLocaleString()} {l("bytes","بايت","байт")}</strong>
      <details><summary dir="ltr">{preview.folder} · {preview.sample.length}/{preview.count}</summary>
        <pre dir="ltr" style={{maxHeight:180,overflow:"auto"}}>{preview.sample.join("\n")}</pre>
      </details>
      <select disabled={busy} value={cli?"hf":"curl"} onChange={e=>useCli(e.target.value==="hf")}>
        <option value="curl">PowerShell · Windows curl</option>
        <option value="hf" disabled={!preview.hf}>PowerShell · hf {preview.hf?"":l("(not installed)","(غير مثبت)","(не установлен)")}</option>
      </select>
      <button className="primary" disabled={busy || !(folder || dir)} onClick={enqueue}>
        {l("Add to queue","إضافة إلى قائمة الانتظار","В очередь")}
      </button>
    </>}
    <output dir="auto" role="status">{log}</output>
  </section>{records}</>;
}