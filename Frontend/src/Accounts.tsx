import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import {
  Check,
  ExternalLink,
  GitBranch,
  KeyRound,
  RefreshCw,
  ShieldCheck,
  LogOut,
} from "lucide-react";
import "./Accounts.css";

type Translate = (en: string, ar: string, ru: string) => string;
type Session = {
  kind: "oauth" | "pat";
  expiring: boolean;
  expiresAt: number | null;
  refreshExpiresAt: number | null;
  needsLogin: boolean;
  refreshing: boolean;
  retryAt?: number | null;
};
type Identity = {
  oauthName?: string;
  oauthClientId?: string;
  users: string[];
  active: string;
  env: boolean;
  sessions: Record<string, Session>;
};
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

function SessionInfo({ session, now, language, t }: {
  session: Session;
  now: number;
  language: string;
  t: Translate;
}) {
  const { kind, expiring, refreshing, retryAt } = session;
  // Some credential stores use zero for an unknown lifetime.
  const expiresAt = session.expiresAt || null;
  const refreshExpiresAt = session.refreshExpiresAt || null;
  const oauth = kind === "oauth";
  const expired = expiresAt != null && expiresAt <= now;
  const refreshExpired = refreshExpiresAt != null && refreshExpiresAt <= now;
  const retry = retryAt != null && retryAt > now;
  const date = (value: number) =>
    new Date(value * 1000).toLocaleString(language, { dateStyle: "medium", timeStyle: "medium" });
  const remaining = (value: number) => {
    const days = Math.floor((value - now) / 86400);
    const prefix = days > 0
      ? new Intl.NumberFormat(language, { style: "unit", unit: "day", unitDisplay: "short" }).format(days) + " "
      : "";
    return prefix + duration(value - days * 86400, now);
  };
  const status = session.needsLogin
    ? t("Sign-in required", "يلزم تسجيل الدخول مجددًا", "Войдите повторно")
    : refreshing
      ? t("Refreshing session…", "جارٍ تجديد الجلسة…", "Обновление сеанса…")
      : retry
        ? t("Waiting to retry", "بانتظار إعادة المحاولة", "Ожидание повтора")
        : expired
          ? t("Access expired", "انتهت صلاحية الوصول", "Срок доступа истёк")
          : t("Saved", "محفوظ", "Сохранено");
  return (
    <div className="session-info">
      <div className="session-summary">
        {kind && <bdi>{oauth ? "OAuth" : t("Personal token", "رمز شخصي", "Личный токен")}</bdi>}
        <strong role="status" className={session.needsLogin || retry || (expired && !refreshing) ? "session-warning" : ""}>
          {refreshing && <RefreshCw size={14} className="session-spin" />}
          {status}
        </strong>
        {oauth && expiring && !session.needsLogin && !refreshExpired && (
          <span>{t("Automatic renewal", "تجديد تلقائي", "Автопродление")}</span>
        )}
      </div>
      {expiresAt != null ? (
        <div className="session-timing">
          {t("Local expiry", "الانتهاء بالتوقيت المحلي", "Истечение по местному времени")}{" "}
          <bdi>{date(expiresAt)}</bdi>
          {!expired && <> · {t("Time left", "الوقت المتبقي", "Осталось")}{" "}
            <bdi>{remaining(expiresAt)}</bdi></>}
        </div>
      ) : (
        <div>{t("GitHub did not provide an expiry time.", "لم يحدّد GitHub وقت انتهاء الصلاحية.", "GitHub не указал срок действия.")}</div>
      )}
      {oauth && refreshExpiresAt != null && (
        <div>
          {refreshExpired
            ? t("Renewal expired", "انتهت صلاحية التجديد", "Срок продления истёк")
            : t("Renewal available until", "التجديد متاح حتى", "Продление доступно до")}{" "}
          <bdi>{date(refreshExpiresAt)}</bdi>
        </div>
      )}
      {retryAt != null && retry && !session.needsLogin && !refreshing && (
        <div>{t("Automatic retry in", "إعادة المحاولة تلقائيًا خلال", "Автоповтор через")}{" "}
          <bdi>{remaining(retryAt)}</bdi>
        </div>
      )}
      {session.needsLogin && kind && (
        <div className="session-warning">{oauth
          ? t("Authorize this account again to restore access.", "أعد تفويض هذا الحساب لاستعادة الوصول.", "Для восстановления доступа повторите авторизацию.")
          : t("Save a new token for this account.", "احفظ رمزًا جديدًا لهذا الحساب.", "Сохраните новый токен для этого аккаунта.")}</div>
      )}
    </div>
  );
}

export function Accounts() {
  const { i18n } = useTranslation();
  const t = (en: string, ar: string, ru: string) =>
    i18n.language === "ar" ? ar : i18n.language === "ru" ? ru : en;
  const [identity, setIdentity] = useState<Identity>({
    users: [],
    active: "",
    env: false,
    sessions: {},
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
  const oauthDetails = useRef<HTMLDetailsElement>(null);
  const requestCode = useRef<HTMLButtonElement>(null);
  const challenge = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!device?.code) return;
    const frame = requestAnimationFrame(() =>
      challenge.current?.scrollIntoView({ block: "center", behavior: "instant" }),
    );
    return () => cancelAnimationFrame(frame);
  }, [device?.code]);
  const revision = useRef(0);
  const [stale, setStale] = useState(false);
  const lock = useRef(false);
  const generation = useRef(0);
  const signOut = t("Sign out", "تسجيل الخروج", "Выйти");
  const cancel = t("Cancel", "إلغاء", "Отмена");
  async function perform(fn: () => Promise<void>) {
    if (lock.current) return;
    ++revision.current;
    lock.current = true;
    setBusy(true);
    setError("");
    try {
      await fn();
    } catch (e) {
      // Do not surface credentials if a lower-level error embeds a token.
      const message = String(e).replace(/(?:github_pat_|gh[pousr]_)[\w-]+|Bearer\s+\S+/gi, "…");
      setError(message);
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
    setStale(false);
    if (action !== "list") window.dispatchEvent(new Event("archivist-identity"));
    if (action === "remove") setRemove("");
    await limits(false);
    if (action === "select" || action === "add") await limits(true);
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
    // Read local metadata only. Never hold the device flow lock or close an
    // open confirmation when updating a session in the background.
    let reading = false;
    async function syncLocal() {
      if (document.hidden || lock.current || reading) return;
      reading = true;
      const ticket = revision.current;
      try {
        const latest = await invoke<Identity>("account", { action: "list" });
        if (ticket !== revision.current) return;
        setIdentity(latest);
        setStale(false);
        await limits(false);
      } catch {
        if (ticket === revision.current) setStale(true);
      } finally {
        reading = false;
      }
    }
    const localTimer = window.setInterval(syncLocal, 5000);
    document.addEventListener("visibilitychange", syncLocal);
    return () => {
      ++revision.current;
      clearInterval(interval);
      clearInterval(localTimer);
      document.removeEventListener("visibilitychange", syncLocal);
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
          window.dispatchEvent(new Event("archivist-identity"));
          setDevice(null);
          await account();
          await limits(true);
        } else setDevice(state);
      } catch (e) {
        // Keep a valid challenge during network loss. Rust owns the next allowed poll.
        const pending = await invoke<Device | null>("oauth", { action: "status" }).catch(() => null);
        setDevice(pending);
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
            <GitBranch size={21} />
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
        <div className="session-list">
          {[guest, ...identity.users].map((label, index) => {
            const name = index ? label : "";
            const chosen = name === identity.active;
            const session = name ? identity.sessions?.[name] : undefined;
            return (
              <div className="session-row" data-selected={chosen} key={name}>
                <div className="session-actions">
                  <button
                    className="session-selector"
                    aria-pressed={chosen}
                    disabled={busy || chosen || session?.needsLogin}
                    onClick={() => void perform(() => account("select", name))}
                  >
                    {chosen && <Check size={16} />}
                    <bdi>{label}</bdi>
                    {chosen && <span>· {active}</span>}
                  </button>
                  {session?.needsLogin && (
                    <button disabled={busy || !!device} onClick={() => {
                      if (session.kind === "oauth") {
                        if (oauthDetails.current) oauthDetails.current.open = true;
                        requestCode.current?.focus();
                      } else field.current?.focus();
                    }}>
                      <KeyRound size={15} />
                      {t("Sign in again", "إعادة تسجيل الدخول", "Войти снова")}
                    </button>
                  )}
                  {name && (
                    <button
                      className="session-logout"
                      disabled={busy || !!device}
                      aria-label={signOut + " " + name}
                      onClick={() => setRemove(name)}
                    >
                      <LogOut size={15} />
                      {signOut}
                    </button>
                  )}
                </div>
                {session && <SessionInfo session={session} now={time} language={i18n.language} t={t} />}
                {name && remove === name && (
                  <div className="session-confirm" role="group" aria-label={signOut + " " + name}>
                    <strong>
                      {t("Sign out locally from", "تسجيل الخروج محليًا من", "Выйти на этом устройстве из")}{" "}
                      <bdi>{name}</bdi>{i18n.language === "ar" ? "؟" : "?"}
                    </strong>
                    <p>{t(
                      "This removes the saved credentials and stops automatic renewal for this account on this device. Files stay in place. Revoke access separately on GitHub if needed.",
                      "سيحذف التطبيق بيانات الدخول المحفوظة لهذا الحساب ويوقف تجديده التلقائي على هذا الجهاز. ستبقى ملفاتك. إذا أردت إلغاء التفويض على GitHub فألغِه هناك أيضًا.",
                      "Приложение удалит сохранённые данные входа и остановит автопродление на этом устройстве. Файлы сохранятся. При необходимости отзовите доступ отдельно на GitHub.",
                    )}</p>
                    <div className="session-actions">
                      <button disabled={busy} onClick={() => setRemove("")}>{cancel}</button>
                      <button
                        className="danger"
                        disabled={busy || !!device}
                        onClick={() => void perform(() => account("remove", name))}
                      >
                        {t("Sign out locally", "تسجيل الخروج محليًا", "Выйти на этом устройстве")}
                      </button>
                    </div>
                  </div>
                )}
              </div>
            );
          })}
        </div>
        {stale && <p role="status">{t(
          "Local session information is unavailable. Retrying…",
          "تعذّر تحديث حالة الجلسات محليًا. جارٍ إعادة المحاولة…",
          "Не удалось обновить локальные сведения. Повторная попытка…",
        )}</p>}
        {device && <p>{t(
          "Complete or cancel the device sign-in below before signing out.",
          "أكمل تسجيل الدخول برمز الجهاز أدناه أو ألغِه قبل تسجيل الخروج.",
          "Завершите или отмените вход по коду устройства ниже перед выходом.",
        )}</p>}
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
            if (!input || lock.current || device) return;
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
              disabled={busy || !!device}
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
        <details ref={oauthDetails} open={!!device} style={{ marginTop: 20 }}>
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
                {t("Sign in using", "تسجيل الدخول باستخدام", "Вход через")}{" "}
                <strong dir="ltr">{clientId.trim() || identity.oauthName}</strong>
              </p>
              <p className="session-permissions">{t(
                "Review permissions on GitHub before approving. The repo scope grants write access. For read-only access, use a limited personal token. Eligible OAuth sessions renew automatically.",
                "راجع الصلاحيات على GitHub قبل الموافقة. تتضمن صلاحية repo إذن الكتابة. للقراءة فقط استخدم رمزًا شخصيًا محدودًا. تتجدد جلسات OAuth المؤهلة تلقائيًا.",
                "Перед подтверждением проверьте разрешения на GitHub. Область repo разрешает запись. Для чтения используйте ограниченный личный токен. Поддерживаемые сеансы OAuth продлеваются автоматически.",
              )}</p>
              <details className="oauth-override">
                <summary>{t("Advanced · Custom OAuth app", "متقدم · تطبيق OAuth مخصص", "Дополнительно · Другое приложение OAuth")}</summary>
                <p>{t("For forks only. Enter a trusted public client ID, never a secret. Clear to restore the default.",
                "للنسخ المتفرعة فقط. استخدم معرّف العميل العام الموثوق، وتجنّب المفاتيح السرية. أفرغ الحقل للعودة إلى الإعداد الافتراضي.",
                "Для форков. Введите доверенный публичный ID без секрета. Очистите поле, чтобы вернуть исходную настройку.")}</p>
              <label>
                {t(
                  "OAuth client ID",
                  "معرّف عميل OAuth",
                  "Идентификатор клиента OAuth",
                )}
                <input
                  placeholder={identity.oauthClientId}
                  value={clientId}
                  dir="ltr"
                  onChange={(e) => setClientId(e.target.value)}
                  maxLength={100}
                />
              </label>
              </details>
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
                  ref={requestCode}
                  disabled={busy}
                  onClick={() =>
                    void perform(async () => {
                      const next = await invoke<Device>("oauth", {
                        action: "start",
                        clientId: clientId.trim() || null,
                        private: privateScope,
                      });
                      // Never carry the opt-in over to another account.
                      setPrivateScope(false);
                      setDevice(next);
                    })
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
              <div className="device-challenge" ref={challenge} role="group" aria-labelledby="device-title">
                <strong id="device-title">{t("Your device code", "رمز جهازك", "Код вашего устройства")}</strong>
                <code dir="ltr">{device.code}</code>
                <small>{t("Expires in", "ينتهي خلال", "Истекает через")} <bdi dir="ltr">{duration(device.expires, time)}</bdi></small>
              </div>
              <div className="wrap">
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
