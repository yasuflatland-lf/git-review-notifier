export type TextRange = { start: number; end: number };
export type TextPart = { text: string; start: number; marked: boolean };

export function splitByRanges(text: string, ranges: readonly TextRange[]): TextPart[] {
  const parts: TextPart[] = [];
  let cursor = 0;
  for (const range of ranges) {
    const start = Math.max(cursor, range.start);
    const end = Math.min(text.length, range.end);
    if (end <= start) continue;
    if (cursor < start) {
      parts.push({ text: text.slice(cursor, start), start: cursor, marked: false });
    }
    parts.push({ text: text.slice(start, end), start, marked: true });
    cursor = end;
  }
  if (cursor < text.length) {
    parts.push({ text: text.slice(cursor), start: cursor, marked: false });
  }
  return parts;
}
