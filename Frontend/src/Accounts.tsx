import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import {
  Check,
  ExternalLink,
  Github,
  KeyRound,
  RefreshCw,
  ShieldCheck,
  Trash2,
} from "lucide-react";

type Identity = { users: string[]; active: string; env: boolean };
type Device = { expires: number; code: string; next: number };
type Quota = {
  remaining: number;
  limit: number;
  until: number;
  reset: number;
  observed: number;
  resource: string;
  reason: string;
};
const clock = () => Math.floor(Date.now() / 1000);
function duration(timestamp: number, time: number) {
  const d = Math.max(0, timestamp - time);
  return [Math.floor(d / 3600), Math.floor((d % 3600) / 60), d % 60]
    .map((v) => String(v).padStart(2, "0"))
    .join(":");
}

export function Accounts() {
  const { i18n } = useTranslation();
  const t = (en: string, ar: string, ru: string) =>
    i18n.language === "ar" ? ar : i18n.language === "ru" ? ru : en;
  const [identity, setIdentity] = useState<Identity>({
    users: [],
    active: "",
    env: false,
  });
  const [quota, setQuota] = useState<Quota>();
  const [device, setDevice] = useState<Device | null>(null);
  const [clientId, setClientId] = useState("");
  const [privateScope, setPrivateScope] = useState(false);
  const [remove, setRemove] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [time, setTime] = useState(clock);
  const field = useRef<HTMLInputElement>(null);
  const lock = useRef(false);
  const generation = useRef(0);
  const cancel = t("Cancel", "إلغاء", "Отмена");
  async function perform(fn: () => Promise<void>) {
    if (lock.current) return;
    lock.current = true;
    setBusy(true);
    setError("");
    try {
      await fn();
    } catch (e) {
      setError(String(e));
    } finally {
      lock.current = false;
      setBusy(false);
    }
  }
  async function limits(refresh: boolean) {
    const ref = ++generation.current;
    const q = await invoke<Quota>("limits", { refresh });
    if (generation.current === ref) setQuota(q);
  }
  async function account(action = "list", value?: string) {
    const user = await invoke<Identity>("account", { action, value });
    setIdentity(user);
    setRemove("");
    await limits(false);
    if (action !== "list") await limits(true);
  }
  useEffect(() => {
    void perform(async () => {
      await account();
      const pending = await invoke<Device | null>("oauth", {
        action: "status",
      });
      setDevice(pending);
      await limits(true);
    });
    const interval = window.setInterval(() => setTime(clock()), 1000);
    const quotaTimer = window.setInterval(() => {
      if (!document.hidden && !lock.current)
        void limits(false).catch((e) => setError(String(e)));
    }, 5000);
    return () => {
      clearInterval(interval);
      clearInterval(quotaTimer);
    };
  }, []);
  useEffect(() => {
    if (!device || time < device.next || lock.current) return;
    void perform(async () => {
      try {
        const state = await invoke<Device | { user: string }>("oauth", {
          action: "poll",
        });
        if ("user" in state) {
          setDevice(null);
          await account();
          await limits(true);
        } else setDevice(state);
      } catch (e) {
        setDevice(null);
        throw e;
      }
    });
  }, [device, time]);
  const guest = identity.env
    ? t("Environment token", "رمز البيئة", "Токен из окружения")
    : t("Public access", "الوصول العام", "Публичный доступ");
  const profile = identity.active || guest;
  const active = t("Active", "نشط", "Активно");
  const waiting = !!quota && quota.until > time;
  return (
    <>
      <section aria-label="GitHub">
        <div
          className="line"
          style={{ justifyContent: "space-between", flexWrap: "wrap" }}
        >
          <h2 className="line">
            <Github size={21} />
            {t("GitHub Accounts", "حسابات GitHub", "Аккаунты GitHub")}
          </h2>
          <em>
            <ShieldCheck size={16} />
            {profile}
          </em>
        </div>
        <p>
          {t(
            "The selected account is used for new API requests. Credentials stay in Windows Credential Manager. Adding the same login replaces its token.",
            "الحساب المحدد يُستخدم لطلبات الواجهة البرمجية الجديدة. تحفظ بيانات الدخول في مدير بيانات الاعتماد في Windows. إضافة الحساب نفسه تستبدل رمزه السابق.",
            "Выбранный аккаунт используется для новых запросов API. Токены хранятся в диспетчере учётных данных Windows. Повторный вход заменяет токен аккаунта.",
          )}
        </p>
        <div className="wrap">
          {[guest, ...identity.users].map((label, i) => {
            const name = i ? label : "";
            return (
              <div className="line" key={name}>
                <button
                  disabled={busy || name === identity.active}
                  onClick={() => void perform(() => account("select", name))}
                >
                  {name === identity.active ? (
                    <Check size={16} aria-label={active} />
                  ) : null}
                  {label}
                </button>
                {name && (
                  <button
                    disabled={busy}
                    aria-label={t("Remove ", "إزالة ", "Удалить ") + name}
                    onClick={() => setRemove(name)}
                  >
                    <Trash2 size={16} />
                  </button>
                )}
              </div>
            );
          })}
        </div>
        {remove && (
          <div className="wrap">
            <strong>
              {t(
                "Forget saved credential for",
                "إزالة بيانات الدخول المحفوظة للحساب",
                "Удалить сохранённый токен",
              )}{" "}
              {remove}?
            </strong>
            <button
              disabled={busy}
              onClick={() => void perform(() => account("remove", remove))}
            >
              {t("Remove locally", "إزالة محليًا", "Удалить локально")}
            </button>
            <button onClick={() => setRemove("")}>{cancel}</button>
          </div>
        )}
        <div className="line" style={{ justifyContent: "space-between" }}>
          <strong>
            {t("API requests", "طلبات GitHub API", "Запросы API")}
          </strong>
          <button
            disabled={busy || waiting}
            onClick={() => void perform(() => limits(true))}
          >
            <RefreshCw size={16} />
            {t("Refresh quota", "تحديث الحصة", "Обновить лимит")}
          </button>
        </div>
        {quota && quota.limit > 0 && (
          <>
            <div className="wrap">
              <strong>
                {t("Remaining", "المتبقي", "Осталось")}{" "}
                <bdi>
                  {quota.remaining} / {quota.limit}
                </bdi>
              </strong>
              <small>{quota.resource}</small>
              <small>
                {t("Resets in", "تتجدد خلال", "Сброс через")}{" "}
                <bdi>{duration(quota.reset, time)}</bdi>
              </small>
              <small>
                {t("Checked", "آخر فحص", "Проверено")}{" "}
                {new Date(quota.observed * 1000).toLocaleTimeString(
                  i18n.language,
                )}
              </small>
            </div>
            <progress
              value={quota.remaining}
              max={quota.limit}
              aria-label={t(
                "Remaining requests",
                "الطلبات المتبقية",
                "Остаток запросов",
              )}
            />
          </>
        )}
        {waiting && (
          <p role="status" className="notice">
            {quota.reason === "secondary"
              ? t("Secondary rate limit", "حد طلبات ثانوي", "Вторичный лимит")
              : t("Rate limit reached", "نُفدت حصة الطلبات", "Достигнут лимит")}
            .{" "}
            {t(
              "Automatic retry in",
              "إعادة المحاولة تلقائيًا خلال",
              "Автоповтор через",
            )}{" "}
            <bdi>{duration(quota.until, time)}</bdi>
          </p>
        )}
        {error && (
          <p className="notice" role="alert">
            {error}
          </p>
        )}
      </section>
      <section>
        <h2 className="line">
          <KeyRound size={20} />
          {t("Connect GitHub", "ربط حساب GitHub", "Подключить GitHub")}
        </h2>
        <p>
          {t(
            "For private repositories, use a fine-grained token with read access to Contents for the selected repositories.",
            "للمستودعات الخاصة، استخدم رمز وصول محدود الصلاحيات مع إذن قراءة المحتوى للمستودعات المطلوبة.",
            "Для закрытых репозиториев используйте токен с доступом на чтение Contents только для выбранных репозиториев.",
          )}
        </p>
        <form
          className="line"
          style={{ alignItems: "end" }}
          onSubmit={(e) => {
            e.preventDefault();
            const input = field.current;
            if (!input || lock.current) return;
            const secret = input.value.trim();
            input.value = "";
            if (secret) void perform(() => account("add", secret));
          }}
        >
          <label style={{ flex: 1 }}>
            {t(
              "Personal access token",
              "رمز الوصول الشخصي",
              "Личный токен доступа",
            )}
            <input
              required
              ref={field}
              autoComplete="off"
              spellCheck={false}
              maxLength={2560}
              dir="ltr"
              type="password"
              placeholder="github_pat_…"
            />
          </label>
          <button className="primary" type="submit" disabled={busy || !!device}>
            {t("Verify and save", "تحقق واحفظ", "Проверить и сохранить")}
          </button>
        </form>
        <details open={!!device} style={{ marginTop: 20 }}>
          <summary>
            {t(
              "Sign in with GitHub OAuth",
              "تسجيل الدخول عبر GitHub OAuth",
              "Войти через GitHub OAuth",
            )}
          </summary>
          {!device ? (
            <div>
              <p>
                {t(
                  "Enter a trusted GitHub OAuth app's public client ID with device flow enabled. Never enter a client secret.",
                  "أدخل معرّف العميل العام لتطبيق GitHub OAuth موثوق يدعم تسجيل الدخول برمز الجهاز. لا تدخل مفتاح العميل السري.",
                  "Укажите публичный ID доверенного OAuth-приложения GitHub с поддержкой device flow. Не вводите секрет клиента.",
                )}
              </p>
              <label>
                {t(
                  "OAuth client ID",
                  "معرّف عميل OAuth",
                  "Идентификатор клиента OAuth",
                )}
                <input
                  value={clientId}
                  dir="ltr"
                  onChange={(e) => setClientId(e.target.value)}
                  maxLength={100}
                />
              </label>
              <div className="wrap">
                <label className="check">
                  <input
                    type="checkbox"
                    checked={privateScope}
                    onChange={(e) => setPrivateScope(e.target.checked)}
                  />
                  {t(
                    "Private repositories (repo scope includes write access)",
                    "المستودعات الخاصة (صلاحية repo تشمل الكتابة)",
                    "Закрытые репозитории (право repo включает запись)",
                  )}
                </label>
                <button
                  disabled={busy || !clientId.trim()}
                  onClick={() =>
                    void perform(async () =>
                      setDevice(
                        await invoke<Device>("oauth", {
                          action: "start",
                          clientId: clientId.trim(),
                          private: privateScope,
                        }),
                      ),
                    )
                  }
                >
                  {t("Get device code", "طلب رمز الجهاز", "Получить код")}
                </button>
              </div>
            </div>
          ) : (
            <>
              <p>
                {t(
                  "Enter this code only at github.com/login/device. Wait here for verification.",
                  "اكتب هذا الرمز فقط في github.com/login/device وانتظر هنا حتى يكتمل التحقق.",
                  "Введите код только на github.com/login/device и дождитесь подтверждения.",
                )}
              </p>
              <div className="wrap">
                <code
                  dir="ltr"
                  style={{
                    userSelect: "text",
                    fontSize: 22,
                    color: "var(--accent)",
                  }}
                >
                  {device.code}
                </code>
                <bdi>{duration(device.expires, time)}</bdi>
                <button
                  disabled={busy}
                  onClick={() =>
                    void perform(async () => {
                      await invoke("oauth", { action: "open" });
                    })
                  }
                >
                  <ExternalLink size={16} />
                  github.com/login/device
                </button>
                <button
                  disabled={busy}
                  onClick={() =>
                    void perform(async () => {
                      await invoke("oauth", { action: "cancel" });
                      setDevice(null);
                    })
                  }
                >
                  {cancel}
                </button>
              </div>
            </>
          )}
        </details>
      </section>
    </>
  );
}
