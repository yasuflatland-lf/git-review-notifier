export const repo = "https://github.com/yasuflatland-lf/git-review-notifier";

export function sitePath(path: string): string {
  const base = `${import.meta.env.BASE_URL}/`.replace(/\/{2,}/g, "/");
  const absolute = `/${path}`.replace(/\/{2,}/g, "/");
  if (absolute === base.slice(0, -1)) return base;
  return absolute.startsWith(base) ? absolute : base + absolute.slice(1);
}
