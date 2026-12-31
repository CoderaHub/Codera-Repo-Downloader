export type Platform = "github" | "huggingface";
export type ProjectKind = "repository" | "model" | "dataset" | "space";

export type ProjectIdentity = {
  /** Canonical case-insensitive database/grouping key (preserves platform & kind). */
  key: string;
  /** Original internal repository string (e.g. "hf/models/org/name" or "org/name"). */
  rawRepo: string;
  platform: Platform;
  kind: ProjectKind;
  /** Clean user-facing name with internal "hf/<kind>/" prefix removed. */
  displayName: string;
};

type Translate = (en: string, ar: string, ru: string) => string;

const HF_PREFIX = /^hf\/(models|datasets|spaces)\//i;

export function parseProjectIdentity(
  repo: string,
  hub?: { kind?: string; repo?: string } | null,
): ProjectIdentity {
  const rawRepo = repo || "";
  const key = rawRepo.toLowerCase();
  const match = HF_PREFIX.exec(rawRepo);
  if (hub || match) {
    const rawKind = (hub?.kind || match?.[1] || "models").toLowerCase();
    const kind: ProjectKind =
      rawKind === "datasets"
        ? "dataset"
        : rawKind === "spaces"
          ? "space"
          : "model";
    const displayName = hub?.repo || rawRepo.replace(HF_PREFIX, "");
    return {
      key,
      rawRepo,
      platform: "huggingface",
      kind,
      displayName,
    };
  }
  return {
    key,
    rawRepo,
    platform: "github",
    kind: "repository",
    displayName: rawRepo,
  };
}

export function platformLabel(platform: Platform): string {
  return platform === "huggingface" ? "Hugging Face" : "GitHub";
}

export function kindLabel(kind: ProjectKind, l: Translate): string {
  switch (kind) {
    case "model":
      return l("Model", "نموذج", "Модель");
    case "dataset":
      return l("Dataset", "بيانات", "Датасет");
    case "space":
      return l("Space", "مساحة", "Space");
    default:
      return l("Repository", "مستودع", "Репозиторий");
  }
}

export function platformOptionText(id: ProjectIdentity, l: Translate): string {
  return id.platform === "huggingface"
    ? `Hugging Face (${kindLabel(id.kind, l)}) · ${id.displayName}`
    : `GitHub · ${id.displayName}`;
}

export function identitySearchText(id: ProjectIdentity, l: Translate): string {
  return [
    id.displayName,
    id.rawRepo,
    platformLabel(id.platform),
    kindLabel(id.kind, l),
    id.kind,
  ].join(" ");
}
