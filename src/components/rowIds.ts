import type { ActorLineDto } from "@/ipc/generated/ActorLineDto";
import type { RepositoryNameDto } from "@/ipc/generated/RepositoryNameDto";
import type { RowDto } from "@/ipc/generated/RowDto";

export function repositoryName({ owner, name }: RepositoryNameDto) {
  return `${owner}/${name}`;
}
export function rowId({ pullRequest: { host, repository, number } }: RowDto) {
  return `pr:${host}/${repositoryName(repository)}/${number}`;
}
export function actorId(id: string, line: ActorLineDto) {
  return line.activity.kind === "approved"
    ? `${id}:approval`
    : `${id}:actor:${line.activity.by.login}`;
}
export function statusId(id: string) {
  return `${id}:status`;
}
export function referenceId(id: string) {
  return `${id}:reference`;
}
export function detailIds(row: RowDto) {
  if (!row.summary) return [];
  const id = rowId(row);
  const ids = [referenceId(id), ...row.actorLines.map((line) => actorId(id, line))];
  if (row.statusLine) ids.push(statusId(id));
  return ids;
}
