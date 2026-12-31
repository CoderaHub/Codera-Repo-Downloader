const UNITS = ["B", "KiB", "MiB", "GiB", "TiB"] as const;

const intFormatters = new Map<string, Intl.NumberFormat>();
const decFormatters = new Map<string, Intl.NumberFormat>();

function getIntFormatter(lang: string): Intl.NumberFormat {
  const key = lang || "en";
  let fmt = intFormatters.get(key);
  if (!fmt) {
    fmt = new Intl.NumberFormat(key, {
      useGrouping: false,
      maximumFractionDigits: 0,
    });
    intFormatters.set(key, fmt);
  }
  return fmt;
}

function getDecFormatter(lang: string): Intl.NumberFormat {
  const key = lang || "en";
  let fmt = decFormatters.get(key);
  if (!fmt) {
    fmt = new Intl.NumberFormat(key, {
      useGrouping: false,
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    });
    decFormatters.set(key, fmt);
  }
  return fmt;
}

export type FormatBytesOptions = {
  estimated?: boolean;
  atLeast?: boolean;
  unknownLabel?: string;
};

/**
 * Unified binary size formatter (base 1024: B, KiB, MiB, GiB, TiB).
 * Bytes are integers; larger units always show exactly 2 decimal places.
 * Example: 11,431,215,791 -> "10.65 GiB" (en/ar), "10,65 GiB" (ru).
 */
export function formatBytes(
  value: number | null | undefined,
  lang = "en",
  opts?: FormatBytesOptions,
): string {
  if (
    value === null ||
    value === undefined ||
    !Number.isFinite(value) ||
    value < 0
  ) {
    return opts?.unknownLabel ?? "Unknown";
  }
  const prefix = opts?.estimated ? "≈ " : opts?.atLeast ? "≥ " : "";
  if (value === 0) return prefix + "0 B";

  let scaled = value;
  let k = 0;
  while (scaled >= 1024 && k < UNITS.length - 1) {
    scaled /= 1024;
    k++;
  }
  if (k > 0 && k < UNITS.length - 1 && Number(scaled.toFixed(2)) >= 1024) {
    scaled /= 1024;
    k++;
  }

  const formatted =
    k === 0
      ? getIntFormatter(lang).format(Math.round(scaled))
      : getDecFormatter(lang).format(scaled);
  return `${prefix}${formatted} ${UNITS[k]}`;
}

export function formatRate(
  bytesPerSec: number | null | undefined,
  lang = "en",
): string {
  if (
    bytesPerSec === null ||
    bytesPerSec === undefined ||
    !Number.isFinite(bytesPerSec) ||
    bytesPerSec < 0
  ) {
    return "—";
  }
  return formatBytes(bytesPerSec, lang) + "/s";
}

export function formatDurationSeconds(seconds: number): string {
  const safe = Math.max(0, Math.floor(Number.isFinite(seconds) ? seconds : 0));
  return [
    Math.floor(safe / 3600),
    Math.floor(safe / 60) % 60,
    safe % 60,
  ]
    .map((v) => String(v).padStart(2, "0"))
    .join(":");
}

export function formatDurationMs(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return "00:00:00";
  return formatDurationSeconds(Math.round(ms / 1000));
}
