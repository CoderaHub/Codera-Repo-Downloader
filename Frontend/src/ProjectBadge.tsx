import { GitBranch } from "lucide-react";
import { kindLabel, platformLabel, type ProjectIdentity } from "./identity";

type Translate = (en: string, ar: string, ru: string) => string;

export function ProjectBadge({
  identity,
  l,
  compact = false,
  showName = true,
}: {
  identity: ProjectIdentity;
  l: Translate;
  compact?: boolean;
  showName?: boolean;
}) {
  const plat = platformLabel(identity.platform);
  const kind = kindLabel(identity.kind, l);
  return (
    <span
      className={compact ? "project-badge compact" : "project-badge"}
      data-platform={identity.platform}
      data-kind={identity.kind}
      title={`${plat} · ${kind} · ${identity.displayName}`}
    >
      <span className="platform-icon" aria-label={plat}>
        {identity.platform === "huggingface" ? (
          <span aria-hidden>🤗</span>
        ) : (
          <GitBranch size={compact ? 13 : 14} aria-hidden />
        )}
      </span>
      <span className="kind-badge">{kind}</span>
      {showName && (
        <bdi dir="ltr" className="project-name">
          {identity.displayName}
        </bdi>
      )}
    </span>
  );
}
