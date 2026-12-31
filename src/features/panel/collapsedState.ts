import type { CollapseKeyDto } from "@/ipc/generated/CollapseKeyDto";
import type { SectionDto } from "@/ipc/generated/SectionDto";
import type { SectionKeyDto } from "@/ipc/generated/SectionKeyDto";

function sameSection(a: SectionKeyDto, b: SectionKeyDto): boolean {
  if (a.kind === "category") return b.kind === "category" && a.category === b.category;
  return (
    b.kind === "repository" &&
    a.repository.owner === b.repository.owner &&
    a.repository.name === b.repository.name
  );
}

export function collapsedState(
  sections: readonly SectionDto[],
  key: CollapseKeyDto,
): boolean | undefined {
  let foundSection = false;
  for (const section of sections) {
    if (!sameSection(section.key, key.section)) continue;
    if (key.kind === "section") return section.collapsed;
    foundSection = true;
    for (const entry of section.entries) {
      if (entry.kind === "group" && entry.group.key === key.group) return entry.group.collapsed;
    }
  }
  return foundSection ? false : undefined;
}
