/** True when the query is empty after trimming. */
export function isBlankQuery(query: string): boolean {
  return query.trim() === "";
}
