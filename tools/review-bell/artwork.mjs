/**
 * @param {string} source
 * @param {"app" | "mac"} variant
 * @returns {string}
 */
export function reviewBellSvg(source, variant) {
  if (variant === "app") return source;
  if (variant !== "mac") {
    throw new Error(`Unknown review bell variant: ${variant}`);
  }

  return source.replace(
    /(\s(?:fill|stroke)=")(white|#101010)"/g,
    (_, attribute, color) => `${attribute}${color === "white" ? "#000" : "#efefef"}"`,
  );
}
