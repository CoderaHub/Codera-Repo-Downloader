import React from "react";

type Options = { cacheMiB:number; parallel:number; lanes:number; eco:boolean; refreshMs:number; reduceMotion:boolean };
const modes = [
  {cacheMiB:4,parallel:1, lanes:2, eco:true, refreshMs:1000, reduceMotion:true},
  {cacheMiB:16,parallel:3, lanes:4, eco:false, refreshMs:350, reduceMotion:false},
  {cacheMiB:32,parallel:6, lanes:6, eco:false, refreshMs:250, reduceMotion:false},
];
export function Performance({l,c,patch,limit,changeLimit}:{
  l:(en:string,ar:string,ru:string)=>string; c:Options; patch:(v:Partial<Options>)=>void;
  limit:number; changeLimit:(n:number)=>void;
}) {
  const selected=modes.findIndex(mode=>Object.entries(mode).every(([key,value])=>c[key as keyof Options]===value));
  return <>
    <h3>{l("Performance","الأداء","Производительность")}</h3>
    <div className="line">
      {[l("Eco","اقتصادي","Экономия"),l("Balanced","متوازن","Баланс"),l("Performance","أداء عالٍ","Максимум")].map((label,i)=>
        <button key={i} aria-pressed={selected===i} className={selected===i?"primary":""} onClick={()=>patch(modes[i])}>{label}</button>)}
      {selected<0 && <em>{l("Custom","مخصص","Свой режим")}</em>}
    </div>
    <p>{l("Adjust any value to customize. Queue limits apply immediately.","عدّل القيم للتخصيص. حد المشاريع يطبّق فورًا.","Измените параметры вручную. Лимит очереди действует сразу.")}</p>
    <div className="line">
      <label>{l("Active projects","المشاريع النشطة","Активные проекты")}
        <select value={limit} onChange={e=>changeLimit(+e.target.value)}>{[1,2,3,4,6,10,99999].map(n=><option key={n} value={n}>{n===99999?l("All","الكل","Все"):n}</option>)}</select>
      </label>
      <label>{l("GitHub cache (MiB)","ذاكرة GitHub (MiB)","Кэш GitHub (MiB)")}
        <select value={c.cacheMiB} onChange={e=>patch({cacheMiB:+e.target.value})}>{[4,8,16,32,64].map(n=><option key={n}>{n}</option>)}</select>
      </label>
      <label>{l("Progress interval","تحديث التقدم","Интервал")}
        <select value={c.refreshMs} onChange={e=>patch({refreshMs:+e.target.value})}>{[250,350,500,1000,1500].map(n=><option key={n} value={n}>{n} ms</option>)}</select>
      </label>
      <label><input type="checkbox" checked={c.reduceMotion} onChange={e=>patch({reduceMotion:e.target.checked})}/>{l("Reduce motion","تقليل الحركة","Меньше анимации")}</label>
      <label><input type="checkbox" checked={c.eco} onChange={e=>patch({eco:e.target.checked})}/>{l("One archive at a time","ضغط أرشيف واحد في المرة","Один архив за раз")}</label>
    </div>
  </>;
}
