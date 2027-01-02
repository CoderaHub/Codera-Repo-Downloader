import { formatDurationSeconds } from "./format.ts";

/**
 * Unified transfer rate smoothing and ETA estimation parameters.
 *
 * - FAST_TAU_MS (1500 ms): keeps the displayed instantaneous speed responsive
 *   to genuine bandwidth shifts within ~2–3 seconds.
 * - ETA_TAU_MS (8000 ms): slow time-weighted EWMA dedicated to ETA stability.
 *   Compared to a single 1800 ms filter, an 8 s window reduces ±60% short-term
 *   ETA jitter significantly while adapting to sustained regime shifts within
 *   ~10–15 seconds without freezing.
 * - MIN_DT_MS (50 ms): guards against spike inflation from clustered IPC events.
 * - STALE_GAP_MS (2500 ms): gap threshold beyond which continuity is broken and
 *   the sample window resets so pauses/stalls never count as slow transfer speed.
 */
export const FAST_TAU_MS = 1500;
export const ETA_TAU_MS = 8000;
export const MIN_DT_MS = 50;
export const STALE_GAP_MS = 2500;

export type Transfer = {
  done: number;
  size: number;
  estimate?: number;
  rate: number;
  etaRate?: number;
  state?: string;
};

export type RateSample = {
  done: number;
  size: number;
  estimate?: number;
  rate: number;
  etaRate: number;
  state: string;
  at: number;
  startedAt: number;
};

export function updateRateSample(
  previous: RateSample | undefined,
  next: {
    done: number;
    size: number;
    estimate?: number;
    rate: number;
    state: string;
  },
  nowMono: number,
): RateSample {
  const safeDone = Math.max(0, Number.isFinite(next.done) ? next.done : 0);
  const safeSize = Math.max(0, Number.isFinite(next.size) ? next.size : 0);
  const safeNextRate = Math.max(0, Number.isFinite(next.rate) ? next.rate : 0);

  if (next.state !== "downloading") {
    return {
      done: safeDone,
      size: safeSize,
      estimate: next.estimate || previous?.estimate,
      rate: 0,
      etaRate: 0,
      state: next.state,
      at: nowMono,
      startedAt: nowMono,
    };
  }

  const broken =
    !previous ||
    previous.state !== "downloading" ||
    nowMono <= previous.at ||
    nowMono - previous.at > STALE_GAP_MS ||
    safeDone < previous.done;

  if (broken) {
    return {
      done: safeDone,
      size: safeSize,
      estimate: next.estimate || previous?.estimate,
      rate: safeNextRate,
      etaRate: safeNextRate,
      state: next.state,
      at: nowMono,
      startedAt: nowMono,
    };
  }

  const dt = Math.max(MIN_DT_MS, nowMono - previous.at);
  const deltaBytes = safeDone - previous.done;
  const measured = deltaBytes > 0 ? (deltaBytes * 1000) / dt : 0;

  const fastWeight = 1 - Math.exp(-dt / FAST_TAU_MS);
  const rate =
    previous.rate > 0
      ? previous.rate + fastWeight * (measured - previous.rate)
      : measured;

  const streak = Math.max(dt, nowMono - previous.startedAt);
  const etaTau = Math.min(ETA_TAU_MS, Math.max(FAST_TAU_MS, streak * 1.25));
  const etaWeight = 1 - Math.exp(-dt / etaTau);
  const etaRate =
    previous.etaRate > 0
      ? previous.etaRate + etaWeight * (measured - previous.etaRate)
      : measured;

  return {
    done: safeDone,
    size: safeSize,
    estimate: next.estimate || previous?.estimate,
    rate: Number.isFinite(rate) && rate > 0 ? rate : 0,
    etaRate: Number.isFinite(etaRate) && etaRate > 0 ? etaRate : 0,
    state: next.state,
    at: nowMono,
    startedAt: previous.startedAt,
  };
}

/**
 * Legacy helper kept compatible for direct rate-sample smoothing comparisons.
 */
export function smoothRate(
  previous: (Transfer & { at: number }) | undefined,
  next: Transfer,
  now: number,
): number {
  if (
    !previous?.rate ||
    !next.rate ||
    now - previous.at > STALE_GAP_MS ||
    next.done < previous.done
  ) {
    return next.rate;
  }
  const weight = 1 - Math.exp(-Math.max(1, now - previous.at) / 1800);
  return previous.rate + weight * (next.rate - previous.rate);
}

export function summarize(files: Transfer[]) {
  let done = 0;
  let total = 0;
  let rate = 0;
  let etaRate = 0;
  let estimated = false;
  let unknown = false;
  let checking = false;

  for (const file of files) {
    const fileDone = Math.max(0, Number.isFinite(file.done) ? file.done : 0);
    const fileSize = Math.max(0, Number.isFinite(file.size) ? file.size : 0);
    done += fileDone;

    if (file.state === "checking") checking = true;

    const isActive = !file.state || file.state === "downloading";
    if (isActive) {
      const r = Number.isFinite(file.rate) && file.rate > 0 ? file.rate : 0;
      const er =
        file.etaRate !== undefined
          ? Number.isFinite(file.etaRate) && file.etaRate > 0
            ? file.etaRate
            : 0
          : r;
      rate += r;
      etaRate += er;
    }

    if (fileSize > 0 && fileSize >= fileDone) {
      total += fileSize;
    } else if (file.estimate && file.estimate > fileDone) {
      total += file.estimate;
      estimated = true;
    } else if (fileSize === 0 && fileDone === 0 && file.state === "done") {
      // Legitimate verified zero-byte file.
      total += 0;
    } else {
      // Unknown or exceeded forecast — never report a false 100%.
      unknown = true;
      total += fileDone;
    }
  }

  const remaining = unknown ? null : Math.max(0, total - done);
  const percent =
    unknown || total <= 0
      ? files.length > 0 && files.every((f) => f.state === "done") && !unknown
        ? 100
        : null
      : done >= total
        ? 100
        : Math.min(99.9, Math.round((1000 * done) / total) / 10);

  let seconds: number | null = null;
  if (remaining !== null) {
    if (remaining === 0) {
      seconds = 0;
    } else if (etaRate > 0 && Number.isFinite(remaining / etaRate)) {
      seconds = Math.ceil(remaining / etaRate);
    }
  }

  return {
    done,
    rate,
    etaRate,
    total,
    estimated,
    unknown,
    checking,
    remaining,
    percent,
    seconds,
  };
}

export function duration(seconds: number): string {
  return formatDurationSeconds(seconds);
}
