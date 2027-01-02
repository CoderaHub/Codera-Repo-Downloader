export const NAV_LAYOUT_VERSION = 6;
export const DEFAULT_NAV_ORDER: number[][] = [
  [0, 1, 2, 3, 18, 17],
  [6, 7, 9],
  [12, 16],
  [4, 5],
];
export const DEFAULT_NAV_CLOSED: number[] = [0, 1, 2, 3];
export const LEGACY_V2_CLOSED: number[] = [1, 2, 3];
export const LEGACY_V3_ORDER: number[][] = [
  [0, 1, 2, 3],
  [6, 7, 9],
  [12],
  [4, 5],
];
export const LEGACY_NAV_ORDER: number[][] = [
  [0, 1, 2, 3],
  [6, 9],
  [12],
  [5],
];

const VALID_KEYS = new Set(DEFAULT_NAV_ORDER.flat());
const VALID_SECTIONS = new Set([0, 1, 2, 3]);

export type NavLayout = {
  version: number;
  order: number[][];
  hidden: number[];
  closed: number[];
};

export function defaultNavLayout(): NavLayout {
  return {
    version: NAV_LAYOUT_VERSION,
    order: DEFAULT_NAV_ORDER.map((group) => [...group]),
    hidden: [],
    closed: [...DEFAULT_NAV_CLOSED],
  };
}

function sameExactArray(a: number[], b: number[]): boolean {
  return a.length === b.length && a.every((v, i) => v === b[i]);
}

function sameMemberSet(group: unknown, expected: number[]): group is number[] {
  if (!Array.isArray(group) || group.length !== expected.length) return false;
  const seen = new Set<number>();
  for (const item of group) {
    if (typeof item !== "number" || !Number.isInteger(item)) return false;
    if (seen.has(item)) return false;
    seen.add(item);
  }
  return expected.every((k) => seen.has(k));
}

function sanitizeHidden(value: unknown): number[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<number>();
  const out: number[] = [];
  for (const item of value) {
    if (
      typeof item === "number" &&
      Number.isInteger(item) &&
      VALID_KEYS.has(item) &&
      item !== 5 &&
      !seen.has(item)
    ) {
      seen.add(item);
      out.push(item);
    }
  }
  return out;
}

function sanitizeClosed(value: unknown, fallback: number[]): number[] {
  if (!Array.isArray(value)) return [...fallback];
  const seen = new Set<number>();
  const out: number[] = [];
  for (const item of value) {
    if (
      typeof item === "number" &&
      Number.isInteger(item) &&
      VALID_SECTIONS.has(item) &&
      !seen.has(item)
    ) {
      seen.add(item);
      out.push(item);
    }
  }
  return out;
}

export function isDefaultNavLayout(layout: NavLayout): boolean {
  return (
    layout.hidden.length === 0 &&
    sameExactArray(
      [...layout.closed].sort((a, b) => a - b),
      [...DEFAULT_NAV_CLOSED].sort((a, b) => a - b),
    ) &&
    layout.order.length === DEFAULT_NAV_ORDER.length &&
    DEFAULT_NAV_ORDER.every((g, idx) => sameExactArray(layout.order[idx], g))
  );
}

/**
 * Loads, migrates (once from the 8-item v1 layout), and repairs only corrupted
 * fields without clearing unrelated localStorage entries.
 */
export function loadNavLayout(raw: string | null | undefined): NavLayout {
  if (!raw) return defaultNavLayout();
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return defaultNavLayout();
  }
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    return defaultNavLayout();
  }
  const obj = parsed as Record<string, unknown>;
  const hidden = sanitizeHidden(obj.hidden);
  const rawOrder = obj.order;

  // Case A: Legacy 8-item layout [[0,1,2,3],[6,9],[12],[5]]
  if (
    Array.isArray(rawOrder) &&
    rawOrder.length === LEGACY_NAV_ORDER.length &&
    LEGACY_NAV_ORDER.every((g, idx) => sameMemberSet(rawOrder[idx], g))
  ) {
    const legacyGroups = rawOrder as number[][];
    const closed = sanitizeClosed(obj.closed, []);
    const untouchedLegacyDefault =
      legacyGroups.every((g, idx) => sameExactArray(g, LEGACY_NAV_ORDER[idx])) &&
      hidden.length === 0 &&
      closed.length === 0;
    if (untouchedLegacyDefault) {
      return defaultNavLayout();
    }
    const githubGroup = [...legacyGroups[1]];
    const repoIdx = githubGroup.indexOf(6);
    if (repoIdx >= 0) githubGroup.splice(repoIdx + 1, 0, 7);
    else githubGroup.unshift(7);
    const prefsGroup = [4, 5];
    return {
      version: NAV_LAYOUT_VERSION,
      order: [
        [...legacyGroups[0],18,17],
        githubGroup,
        [12, 16],
        prefsGroup,
      ],
      hidden,
      closed,
    };
  }

  // Case B: v2 / v3 / v4 layout — validate each group independently and upgrade [12] -> [12, 16].
  const closed = sanitizeClosed(obj.closed, DEFAULT_NAV_CLOSED);
  const rawVersion = typeof obj.version === "number" ? obj.version : 2;
  if (Array.isArray(rawOrder) && rawOrder.length === DEFAULT_NAV_ORDER.length) {
    const order = DEFAULT_NAV_ORDER.map((expected, idx) => {
      if (sameMemberSet(rawOrder[idx], expected)) return [...rawOrder[idx]];
      if (idx===0 && sameMemberSet(rawOrder[idx],[0,1,2,3])) return [...rawOrder[idx],18,17];
      if (idx===0 && sameMemberSet(rawOrder[idx],[0,1,2,3,17])) return rawOrder[idx].flatMap((n:number)=>n===17?[18,17]:[n]);
      if (idx === 2 && sameMemberSet(rawOrder[idx], [12])) return [12, 16];
      return [...expected];
    });
    // Upgrade untouched v2 default (closed [1,2,3]) once to all-collapsed default ([0,1,2,3]).
    // Preserve customized v2/v3/v4 closed, hidden, and item orders (while keeping 16 under HF).
    const untouchedV2Default =
      rawVersion < 3 &&
      hidden.length === 0 &&
      order.every((g, idx) => sameExactArray(g, DEFAULT_NAV_ORDER[idx])) &&
      sameExactArray(
        [...closed].sort((a, b) => a - b),
        [...LEGACY_V2_CLOSED].sort((a, b) => a - b),
      );
    if (untouchedV2Default) {
      return defaultNavLayout();
    }
    return { version: NAV_LAYOUT_VERSION, order, hidden, closed };
  }

  // Case C: Unrecognized/corrupt order — repair order, preserve valid hidden/closed.
  return {
    version: NAV_LAYOUT_VERSION,
    order: DEFAULT_NAV_ORDER.map((group) => [...group]),
    hidden,
    closed,
  };
}

/**
 * Highlights only the actual visible sidebar shortcut for `tab` instead of
 * highlighting both a parent and its restored child shortcut.
 */
export function resolveActiveNavKey(
  tab: number,
  layout: NavLayout,
  subgroups: number[][],
): number {
  const hiddenSet = new Set(layout.hidden);
  const visible = new Set<number>();
  for (const group of layout.order) {
    for (const key of group) {
      if (!hiddenSet.has(key)) visible.add(key);
    }
  }
  if (visible.has(tab)) return tab;
  const subgroup = subgroups.find((g) => g.includes(tab));
  return subgroup?.[0] ?? tab;
}
