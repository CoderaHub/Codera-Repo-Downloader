import { useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

type Preview = { sha: string; bytes: number; count: number; hf: boolean; folder: string; sample: string[] };

export function Hub({ dir, l }: { dir: string; l: (en:string, ar:string, ru:string)=>string }) {
  const [form, set] = useState({ url:"", revision:"", include:"", exclude:"" });
  const [folder, choose] = useState("");
  const [preview, show] = useState<Preview>();
  const [busy, wait] = useState(false);
  const [cli, useCli] = useState(false);
  const [log, report] = useState("");
  async function run(download:boolean) {
    wait(true);
    report(l("Connecting…","جارٍ الاتصال…","Подключение…"));
    const progress = new Channel<string>();
    progress.onmessage = report;
    try {
      const request = { ...form, download, dir:folder || dir, cli,
        revision: download ? preview?.sha : form.revision };
      const result = await invoke<string>("hub_transfer", { request, progress });
      if (download) report(result);
      else {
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
  return <section className="card" style={{display:"grid",gap:16,padding:20,overflowWrap:"anywhere"}}>
    <strong>{l("Public models, datasets and spaces","النماذج ومجموعات البيانات والتطبيقات العامة","Публичные модели, наборы данных и приложения")}</strong>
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
    <button disabled={busy || !form.url.trim()} onClick={()=>run(false)}>{l("Preview","معاينة","Просмотр")}</button>
    {preview && <>
      <strong>{preview.count} {l("files","ملف","файлов")} · {preview.bytes.toLocaleString()} {l("bytes","بايت","байт")}</strong>
      <details><summary dir="ltr">{preview.folder} · {preview.sample.length}/{preview.count}</summary>
        <pre dir="ltr" style={{maxHeight:180,overflow:"auto"}}>{preview.sample.join("\n")}</pre>
      </details>
      <select disabled={busy} value={cli?"hf":"curl"} onChange={e=>useCli(e.target.value==="hf")}>
        <option value="curl">PowerShell · Windows curl</option>
        <option value="hf" disabled={!preview.hf}>PowerShell · hf {preview.hf?"":l("(not installed)","(غير مثبت)","(не установлен)")}</option>
      </select>
      <button className="primary" disabled={busy || !(folder || dir)} onClick={()=>run(true)}>
        {l("Download or resume","تنزيل أو استكمال","Скачать или продолжить")}
      </button>
    </>}
    <output dir="auto" role="status">{log}</output>
  </section>;
}