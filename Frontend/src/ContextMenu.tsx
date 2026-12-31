import { useLayoutEffect, useRef, useState, type MouseEvent } from "react";
import { createPortal } from "react-dom";
import { Clipboard, Copy, Scissors, TextSelect, type LucideIcon } from "lucide-react";
import "./context.css";

type Label = (en: string, ar: string, ru: string) => string;
export type Action = [LucideIcon, string, () => void, boolean?];
type Position = { x: number; y: number; target: HTMLElement; dialog: HTMLDialogElement | null };

export function editActions(field: HTMLInputElement | HTMLTextAreaElement | null, l: Label, notify: (message: string) => void): Action[] {
  if (!field) return [
    [Scissors, l("Cut","قص","Вырезать"), () => {}, true],
    [Copy, l("Copy","نسخ","Копировать"), () => {}, true],
    [Clipboard, l("Paste","لصق","Вставить"), () => {}, true],
    [TextSelect, l("Select all","تحديد الكل","Выделить всё"), () => {}, true],
  ];
  const start = field.selectionStart ?? 0, end = field.selectionEnd ?? start;
  const select = () => { field.focus(); field.setSelectionRange(start, end); };
  const secret = field.type === "password";
  return [
    [Scissors, l("Cut","قص","Вырезать"), () => { select(); document.execCommand("cut"); }, secret || field.readOnly || start === end],
    [Copy, l("Copy","نسخ","Копировать"), () => { select(); document.execCommand("copy"); }, secret || start === end],
    [Clipboard, l("Paste","لصق","Вставить"), async () => {
      try {
        const value = await navigator.clipboard.readText();
        if (field.isConnected && value) { select(); document.execCommand("insertText", false, value); }
      } catch { notify(l("Use Ctrl+V to paste","استخدم Ctrl+V للصق","Вставьте с помощью Ctrl+V")); }
    }, field.readOnly],
    [TextSelect, l("Select all","تحديد الكل","Выделить всё"), () => { field.focus(); field.select(); }],
  ];
}

export function useContextMenu(l: Label, dismiss: () => void) {
  const [pos, setPos] = useState<Position>();
  const ref = useRef<HTMLDivElement>(null);
  function close(restore = false) {
    if (restore) pos?.target.focus({ preventScroll: true });
    setPos(undefined);
  }
  function open(e: MouseEvent) {
    e.preventDefault();
    dismiss();
    const target = e.target as HTMLElement;
    if (!target.closest("aside,.tabs,[data-project],input,textarea")) {
      setPos(undefined);
      return;
    }
    const box = target.getBoundingClientRect();
    const keyboard = !e.clientX && !e.clientY;
    setPos({ x: keyboard ? box.left : e.clientX, y: keyboard ? box.bottom : e.clientY,
      target: target.closest<HTMLElement>("button,input,textarea,[tabindex]") ?? target,
      dialog: target.closest("dialog") });
  }
  useLayoutEffect(() => {
    const el = ref.current;
    if (!pos || !el) return;
    const place = () => {
      const rect = el.getBoundingClientRect();
      const rtl = getComputedStyle(el).direction === "rtl";
      el.style.left = Math.max(6, Math.min(pos.x - (rtl ? rect.width : 0), innerWidth - rect.width - 6)) + "px";
      el.style.top = Math.max(6, Math.min(pos.y, innerHeight - rect.height - 6)) + "px";
    };
    place();
    const observer = new ResizeObserver(place);
    observer.observe(el);
    el.querySelector<HTMLButtonElement>("button:enabled")?.focus({ preventScroll: true });
    const outside = (e: Event) => {
      if (!el.contains(e.target as Node)) setPos(undefined);
    };
    const hide = () => setPos(undefined);
    // Ignore delayed scroll events from unrelated panes or automatic focus.
    const scroll = (e: Event) => {
      if (e.target instanceof Element && e.target.contains(pos.target)) hide();
    };
    window.addEventListener("pointerdown", outside, true);
    window.addEventListener("scroll", scroll, true);
    window.addEventListener("resize", hide);
    window.addEventListener("blur", hide);
    pos.dialog?.addEventListener("close", hide);
    return () => {
      observer.disconnect();
      window.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("scroll", scroll, true);
      window.removeEventListener("resize", hide);
      window.removeEventListener("blur", hide);
      pos.dialog?.removeEventListener("close", hide);
    };
  }, [pos]);

  function render(actions: Action[], heading: string, notify: (message: string) => void) {
    if (!pos) return null;
    const field = pos.target;
    if ((field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement)
        && field.selectionStart !== null && !field.disabled) {
      heading = l("Edit", "تحرير", "Правка");
      actions = editActions(field, l, notify);
    }
    if (!actions.length) return null;
    const menu = <div className="context-actions" role="menu" aria-label={heading} ref={ref}
      onContextMenu={e => { e.preventDefault(); e.stopPropagation(); }}
      onKeyDown={e => {
        const items = Array.from(e.currentTarget.querySelectorAll<HTMLButtonElement>("button:enabled"));
        const index = items.indexOf(document.activeElement as HTMLButtonElement);
        if (["Escape","Tab","Home","End","ArrowUp","ArrowDown"].includes(e.key)) {
          e.preventDefault(); e.stopPropagation();
          if (e.key === "Escape" || e.key === "Tab") return close(true);
          const next = e.key === "Home" ? 0 : e.key === "End" ? items.length - 1 :
            (index + (e.key === "ArrowUp" ? -1 : 1) + items.length) % items.length;
          items[next]?.focus();
        }
      }}>
      <div className="context-heading">{heading}</div>
      {actions.map(([Icon, label, run, disabled]) =>
        <button type="button" role="menuitem" disabled={disabled} key={label}
          onClick={() => { close(true); run(); }}><Icon size={17}/>{label}</button>)}
    </div>;
    return pos.dialog ? createPortal(menu, pos.dialog) : menu;
  }
  return { open, render, target: pos?.target };
}
