import { useEffect, useRef, useState } from "react";
import { Check, Palette, RotateCcw, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { literals, shades } from "./colorLibrary";

const presets = [
  [
    "original",
    "Archivist",
    "الأصلي",
    "Исходный",
    "#536cec",
    "#8152df",
    "#6595ff",
    "#b775ff",
  ],
  [
    "teal",
    "Cinema Teal",
    "فيروزي",
    "Бирюза",
    "#0f766e",
    "#115e59",
    "#2dd4bf",
    "#0d9488",
  ],
  [
    "blue",
    "Midnight Blue",
    "أزرق",
    "Синий",
    "#2563eb",
    "#1e40af",
    "#3b82f6",
    "#1d4ed8",
  ],
  [
    "gold",
    "Obsidian Gold",
    "ذهبي",
    "Золото",
    "#9f7529",
    "#745218",
    "#dfb963",
    "#946c22",
  ],
  [
    "purple",
    "Luna Purple",
    "بنفسجي",
    "Фиолетовый",
    "#6d28d9",
    "#4c1d95",
    "#8b5cf6",
    "#5b21b6",
  ],
  [
    "amber",
    "Sunset Amber",
    "كهرماني",
    "Янтарь",
    "#c2410c",
    "#ad390a",
    "#ea580c",
    "#c2410c",
  ],
  [
    "graphite",
    "Graphite Silver",
    "فضي غرافيتي",
    "Графит",
    "#334155",
    "#1e293b",
    "#cbd5e1",
    "#475569",
  ],
  [
    "memora",
    "Memora Teal",
    "فيروزي ميمورا",
    "Бирюза Memora",
    "#135e67",
    "#0e4e56",
    "#67c9ba",
    "#7fd4c7",
  ],
  [
    "cloud",
    "Cloud Blue",
    "أزرق سحابي",
    "Небесный",
    "#2563eb",
    "#1d4ed8",
    "#60a5fa",
    "#93c5fd",
  ],
  [
    "silver",
    "Memora Silver",
    "فضي ميمورا",
    "Серебро",
    "#3f4b5b",
    "#2c3643",
    "#a8b5c7",
    "#c5d0df",
  ],
  [
    "luna",
    "Luna Neo",
    "لونا نيو",
    "Луна",
    "#6246ea",
    "#4f35d0",
    "#a78bfa",
    "#c4b5fd",
  ],
  [
    "sage",
    "Sage Studio",
    "أخضر الميرمية",
    "Шалфей",
    "#2d6a4f",
    "#21513b",
    "#74c69d",
    "#95d5b2",
  ],
  [
    "signal",
    "RustyRAR",
    "برتقالي RustyRAR",
    "Оранжевый",
    "#c2410c",
    "#9a3412",
    "#fb923c",
    "#ea580c",
  ],
];
const catalog = [
  ...literals.map((value) => [value, value]),
  ...Object.entries(shades),
];
const colors = new Map(catalog.map(([key, value]) => [key, value] as const));
const storageKey = "archivist.gradient.v1";
const initial = { id: "original", from: "blue-500", to: "violet-600" };
function read() {
  try {
    const item = JSON.parse(localStorage.getItem(storageKey) || "null");
    if (
      item &&
      (item.id === "custom" || presets.some((p) => p[0] === item.id)) &&
      colors.has(item.from) &&
      colors.has(item.to)
    )
      return {
        id: String(item.id),
        from: String(item.from),
        to: String(item.to),
      };
  } catch {}
  return initial;
}
export function useGradient(dark: boolean) {
  const [choice, choose] = useState(read);
  useEffect(() => {
    try {
      localStorage.setItem(storageKey, JSON.stringify(choice));
    } catch {}
  }, [choice]);
  const row = presets.find((p) => p[0] === choice.id);
  const start = row ? row[dark ? 6 : 4] : colors.get(choice.from)!;
  const end = row ? row[dark ? 7 : 5] : colors.get(choice.to)!;
  const style = { "--start": start, "--end": end } as React.CSSProperties;
  return { choice, choose, style, dark };
}
export type GradientState = ReturnType<typeof useGradient>;

export function GradientPicker({ choice, choose, dark }: GradientState) {
  const { i18n } = useTranslation();
  const lang = i18n.language;
  const l = (en: string, ar: string, ru: string) =>
    lang === "ar" ? ar : lang === "ru" ? ru : en;
  const title = l("Gradient colors", "الألوان المتدرجة", "Цвета градиента");
  const [visible, show] = useState(false);
  const [custom, expand] = useState(false);
  const container = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  function dismiss() {
    show(false);
    trigger.current?.focus();
  }
  useEffect(() => {
    if (!visible) return;
    const outside = (e: PointerEvent) => {
      if (!container.current?.contains(e.target as Node)) show(false);
    };
    const escape = (e: KeyboardEvent) => {
      if (e.key === "Escape") dismiss();
    };
    document.addEventListener("pointerdown", outside);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("pointerdown", outside);
      document.removeEventListener("keydown", escape);
    };
  }, [visible]);
  return (
    <div
      className="gradient-control"
      ref={container}
      onBlur={(e) => {
        if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget))
          show(false);
      }}
    >
      <button
        className="palette-trigger"
        ref={trigger}
        title={title}
        aria-label={title}
        aria-expanded={visible}
        onClick={() => {
          expand(choice.id === "custom");
          show(!visible);
        }}
      >
        <Palette size={18} />
      </button>
      {visible && (
        <div
          className="picker"
          dir={lang === "ar" ? "rtl" : "ltr"}
          role="group"
          aria-label={title}
        >
          <div className="picker-head">
            <strong>{title}</strong>
            <button
              title={l("Reset", "استعادة الأصل", "Сбросить")}
              aria-label={l("Reset", "استعادة الأصل", "Сбросить")}
              onClick={() => {
                choose(initial);
                expand(false);
              }}
            >
              <RotateCcw size={15} />
            </button>
            <button
              aria-label={l("Close", "إغلاق", "Закрыть")}
              onClick={dismiss}
            >
              <X size={16} />
            </button>
          </div>
          <div className="preset-grid">
            {presets.map(([id, en, ar, ru, a, b, c, d]) => (
              <button
                key={id}
                data-id={id}
                aria-pressed={choice.id === id}
                onClick={() => {
                  choose({ ...choice, id });
                  expand(false);
                }}
              >
                <i
                  style={{
                    background:
                      "linear-gradient(120deg," +
                      (dark ? c : a) +
                      "," +
                      (dark ? d : b) +
                      ")",
                  }}
                />
                {l(en, ar, ru)}
                {choice.id === id && <Check size={14} />}
              </button>
            ))}
            <button
              className="custom"
              aria-expanded={custom}
              aria-pressed={choice.id === "custom"}
              onClick={() => expand(!custom)}
            >
              <Palette size={17} />
              {l("Custom", "مخصّص", "Свой цвет")}
            </button>
          </div>
          {custom && (
            <div className="endpoints">
              {(["from", "to"] as const).map((field, i) => (
                <label key={field}>
                  {i
                    ? l("End", "النهاية", "Конец")
                    : l("Start", "البداية", "Начало")}
                  <select
                    dir="ltr"
                    value={choice[field]}
                    onChange={(e) =>
                      choose({
                        ...choice,
                        id: "custom",
                        [field]: e.target.value,
                      })
                    }
                  >
                    {catalog.map(([key, value]) => (
                      <option key={key} value={key} title={value}>
                        {key}
                      </option>
                    ))}
                  </select>
                </label>
              ))}
              <button
                onClick={() => choose({ ...choice, id: "custom" })}
                style={{
                  background:
                    "linear-gradient(110deg," +
                    colors.get(choice.from) +
                    "," +
                    colors.get(choice.to) +
                    ")",
                }}
              >
                <span>{l("Apply gradient", "تطبيق التدرج", "Применить")}</span>
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
