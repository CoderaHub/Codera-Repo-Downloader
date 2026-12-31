export const SNAPSHOT_TAG = "no-published-release";

type Translate = (en: string, ar: string, ru: string) => string;

export function isSnapshotTag(tag: string): boolean {
  return tag === SNAPSHOT_TAG;
}

export function displayReleaseTag(tag: string, l?: Translate): string {
  if (tag === SNAPSHOT_TAG) {
    return l ? l("Source", "المصدر", "Исходный код") : "Source";
  }
  return tag;
}

export function sanitizeWindowsName(name: string): string {
  const cleaned = [...name]
    .slice(0, 140)
    .map((ch) =>
      ch.charCodeAt(0) < 32 || '<>:"/\\|?*'.includes(ch) ? "_" : ch,
    )
    .join("");
  const trimmed = cleaned.replace(/^[ .]+|[ .]+$/g, "");
  if (
    !trimmed ||
    /^(con|prn|aux|nul|com\d|lpt\d)(\.|$)/i.test(trimmed)
  ) {
    return "_" + trimmed;
  }
  return trimmed;
}

export type NamingConfig = {
  naming: string;
  aliases?: Record<string, string>;
  template: string;
  custom: string;
};

export function resolveProjectName(repo: string, c: NamingConfig): string {
  const raw = repo.split("/").pop() || "";
  if (c.naming === "custom") {
    return c.aliases?.[repo.toLowerCase()]?.trim() || raw;
  }
  return c.naming === "title"
    ? raw.replace(
        /(^|[-_.\s])(\p{L})/gu,
        (_, sep, ch) => sep + ch.toUpperCase(),
      )
    : raw;
}

export function releaseOutputName(
  repo: string,
  r: { tag: string; date: string; pre: boolean; direct?: boolean },
  c: NamingConfig,
  defaultTemplate: string,
): string {
  const project = resolveProjectName(repo, c);
  const parts = repo.split("/");
  const isSnapshot = isSnapshotTag(r.tag);
  if (isSnapshot) {
    const trimmedTemplate = (c.template || "").trim();
    if (!trimmedTemplate || trimmedTemplate === defaultTemplate) {
      return `${project} - Source`;
    }
  }
  const versionStr = isSnapshot
    ? "Source"
    : r.tag.replace(/^v(?=\d)/i, "");
  const values: Record<string, string> = {
    ProjectName: project,
    Repository: parts[1] ?? project,
    Owner: parts[0] ?? "",
    Version: versionStr,
    Tag: isSnapshot ? "Source" : r.tag,
    PublishDate: (r.date || "").slice(0, 10),
    ReleaseType: isSnapshot
      ? "Snapshot"
      : r.direct
        ? "Direct"
        : r.pre
          ? "Pre-release"
          : "Stable",
    CustomName: c.custom || project,
  };
  return (c.template || defaultTemplate).replace(
    /\{(\w+)\}/g,
    (_, k) => values[k] ?? k,
  );
}
