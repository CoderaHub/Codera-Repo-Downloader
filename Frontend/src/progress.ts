export type Transfer = {
  done: number;
  size: number;
  estimate?: number;
  rate: number;
};

export function smoothRate(previous: (Transfer & {at: number}) | undefined, next: Transfer, now: number) {
  if (!previous?.rate || !next.rate || now - previous.at > 2500 || next.done < previous.done)
    return next.rate;
  const weight = 1 - Math.exp(-Math.max(1, now - previous.at) / 1800);
  return previous.rate + weight * (next.rate - previous.rate);
}

export function summarize(files: Transfer[]) {
  let done = 0, total = 0, rate = 0, estimated = false, unknown = false;
  for (const file of files) {
    done += file.done;
    rate += file.rate;
    if (file.size && file.size >= file.done) total += file.size;
    else if (file.estimate && file.estimate > file.done) {
      total += file.estimate;
      estimated = true;
    } else {
      // An exceeded forecast is no longer useful. Never keep a transfer at 100%.
      unknown = true;
      total += file.done;
    }
  }
  const remaining = unknown ? null : total - done;
  const percent = unknown || !total ? null : done === total ? 100 :
    Math.min(99.9, Math.round(1000 * done / total) / 10);
  const seconds = remaining === null ? null : !remaining ? 0 :
    rate > 0 ? Math.ceil(remaining / rate) : null;
  return { done, rate, total, estimated, unknown, remaining, percent, seconds };
}

export function duration(seconds: number) {
  return [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60]
    .map(v => String(v).padStart(2, "0")).join(":");
}
