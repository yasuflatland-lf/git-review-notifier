export function stableVersion(tag: unknown): string | undefined {
  if (typeof tag !== "string" || !/^v(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}$/.test(tag)) {
    return undefined;
  }
  return tag.slice(1);
}

export function isHigherVersion(a: string, b: string): boolean {
  const left = a.split(".").map(BigInt);
  const right = b.split(".").map(BigInt);
  const index = left.findIndex((part, i) => part !== right[i]);
  return index !== -1 && left[index] > right[index];
}
