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
  return line.action === "approved" ? `${id}:approval` : `${id}:actor:${line.actors[0].login}`;
}
export function statusId(id: string) {
  return `${id}:status`;
}
