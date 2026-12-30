/**
 * @param {string} source
 * @param {"app" | "mac" | "mac-dot"} variant
 * @returns {string}
 */
export function reviewBellSvg(source, variant) {
  if (variant === "app") return source;
  if (variant !== "mac" && variant !== "mac-dot") {
    throw new Error(`Unknown review bell variant: ${variant}`);
  }

  const inverse = source.replace(
    /(\s(?:fill|stroke)=")(white|#101010)"/g,
    (_, attribute, color) => `${attribute}${color === "white" ? "#000" : "#efefef"}"`,
  );
  if (variant === "mac") return inverse;
  return inverse.replace("</svg>", '  <circle cx="111" cy="16" r="11" fill="#000"/>\n</svg>');
}
