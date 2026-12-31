import { GradientPicker, type GradientState } from "./GradientPicker";
import { useState, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  UserRound, BookOpen,
  Check,
  Languages,
  Info,
  Minus,
  Square,
  Copy,
  X,
  Sun,
  Moon,
} from "lucide-react";
export function TitleBar({
  gradient,
  guide,
  guideOpen, accounts,

  about,
  dark,
  toggle,
}: {
  gradient: GradientState;
  guide: () => void;
  guideOpen: boolean; accounts:()=>void;

  about: () => void;
  dark: boolean;
  toggle: () => void;
}) {
  const { i18n: i } = useTranslation();
  const l = (en: string, ar: string, ru: string) =>
    i.language === "ar" ? ar : i.language === "ru" ? ru : en;
  const [max, setMax] = useState(false);
  const menu = useRef<HTMLDetailsElement>(null);
  const win = getCurrentWindow();
  useEffect(() => {
    const sync = () => win.isMaximized().then(setMax);
    sync();
    const un = win.onResized(() => {
      sync();
    });
    const close = (e: Event) => {
      if (menu.current && !menu.current.contains(e.target as Node))
        menu.current.open = false;
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape" && menu.current) menu.current.open = false;
    };
    document.addEventListener("pointerdown", close);
    document.addEventListener("keydown", esc);
    return () => {
      un.then((f) => f());
      document.removeEventListener("pointerdown", close);
      document.removeEventListener("keydown", esc);
    };
  }, []);
  const languages = { en: "English", ar: "العربية", ru: "Русский" };
  return (
    <div className="titlebar" dir="ltr">
      <div className="caption" data-tauri-drag-region>
        <span className="mark">
          <img
            src="/archivist.png"
            width={36}
            height={36}
            alt=""
            draggable={false}
          />
        </span>
        Codera Repo Downloader{" "}
        <button className="version" onClick={about}>
          v{import.meta.env.VITE_APP_VERSION}
        </button>
      </div>
      <button title={l("Accounts","الحسابات","Аккаунты")} onClick={accounts}><UserRound size={21}/></button>
      <GradientPicker {...gradient} />
      <details ref={menu} className="languages">
        <summary aria-label={l("Language", "اللغة", "Язык")}>
          <Languages size={21} />
        </summary>
        <div>
          {Object.entries(languages).map(([code, name]) => (
            <button
              key={code}
              lang={code}
              onClick={() => {
                i.changeLanguage(code);
                if (menu.current) menu.current.open = false;
              }}
            >
              {name}
              {i.language === code && <Check size={15} />}
            </button>
          ))}
        </div>
      </details>
      <button
        className="theme"
        aria-label={
          dark
            ? l("Light theme", "الثيم الفاتح", "Светлая тема")
            : l("Dark theme", "الثيم الداكن", "Тёмная тема")
        }
        onClick={toggle}
      >
        {dark ? (
          <Sun size={24} strokeWidth={2.3} />
        ) : (
          <Moon size={23} strokeWidth={2.3} />
        )}
      </button>
      <button aria-label={l("User guide", "دليل الاستخدام", "Руководство")}
        aria-pressed={guideOpen} onClick={guide}>
        <BookOpen size={22} strokeWidth={2.65} />
      </button>
      <button
        aria-label={l("Information", "معلومات البرنامج", "О программе")}
        onClick={about}
      >
        <Info size={21} strokeWidth={2.65} />
      </button>
      <button
        aria-label={l("Minimize", "تصغير", "Свернуть")}
        onClick={() => win.minimize()}
      >
        <Minus size={16} />
      </button>
      <button
        aria-label={
          max
            ? l("Restore", "استعادة", "Восстановить")
            : l("Maximize", "تكبير", "Развернуть")
        }
        onClick={() => win.toggleMaximize()}
      >
        {max ? <Copy size={13} /> : <Square size={13} />}
      </button>
      <button
        className="close"
        aria-label={l("Close", "إغلاق", "Закрыть")}
        onClick={() => win.close()}
      >
        <X size={18} />
      </button>
    </div>
  );
}
export function Tray() {
  return (
    <svg className="tray" viewBox="0 0 240 138" fill="none" aria-hidden>
      <defs>
        <linearGradient id="violet">
          <stop stopColor="var(--illustration-top,#5b81ff)" />
          <stop offset="1" stopColor="var(--illustration-end,#b585ff)" />
        </linearGradient>
        <linearGradient id="glass" x2="0.4" y2="1">
          <stop stopColor="var(--illustration-top,#939fff)" />
          <stop offset="1" stopColor="var(--edge,#4b44bc)" />
        </linearGradient>
        <linearGradient id="steel" x2="1" y2="1">
          <stop stopColor="var(--illustration-top,#8599fb)" />
          <stop offset="1" stopColor="var(--shade,#353575)" />
        </linearGradient>
      </defs>
      <g stroke="url(#violet)" opacity=".36" strokeDasharray="3 5">
        <path d="M8 90l110 44 111-44M24 42l95-38 94 38M49 19v88m139-89v89" />
      </g>
      <path
        d="M58 70l61-24 62 24v28l-62 25-61-25z"
        fill="var(--shade,#332e73)"
        stroke="var(--marker,#8d91ef)"
      />
      <path
        d="M58 70l61 25 62-25v28l-62 25-61-25z"
        fill="url(#steel)"
        stroke="var(--illustration-end,#a6acff)"
      />
      <path d="M119 95v28l62-25V70z" fill="var(--edge,#2e2d6e)" />
      <path
        d="M73 89l28 11"
        stroke="var(--illustration-top,#c1cffd)"
        strokeWidth="3"
        strokeLinecap="round"
      />
      <path
        d="M58 70l61 25 62-25-62-24z"
        fill="var(--shade,#161942)"
        stroke="var(--marker,#959ff7)"
      />
      {[0, 1, 2].map((n) => (
        <g key={n} transform={"translate(0 " + -n * 12 + ")"}>
          <path
            d="M67 64l52-21 52 21v5l-52 21-52-21z"
            fill="url(#glass)"
            stroke="var(--illustration-end,#afb3ff)"
          />
          <path
            d="M67 64l52-21 52 21-52 21z"
            fill="url(#violet)"
            stroke="var(--illustration-top,#c2caff)"
          />
        </g>
      ))}
      <path
        d="M119 9v33m-12-10 12 11 12-11"
        stroke="var(--shade,#39399a)"
        strokeWidth="9"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M119 8v32m-12-10 12 11 12-11"
        stroke="#eff4ff"
        strokeWidth="5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M32 61h10m-5-5v10m158-24h13m-6-6v12"
        stroke="var(--marker,#9394fc)"
        strokeWidth="2"
      />
    </svg>
  );
}
