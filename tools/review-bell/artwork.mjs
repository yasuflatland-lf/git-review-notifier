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

  // macOS reads only the transparency of a menu bar icon, so the mark must be a hole in the bell.
  let mark = "";
  const cut = [
    [
      / *<g fill="(#[\da-f]{6})">[\s\S]*?<\/g>\n/i,
      (group, color) => {
        mark = group.replaceAll(color, "black");
        return "";
      },
    ],
    [
      / *<rect [^>]*\/>\n/,
      () => `  <mask id="mark" maskUnits="userSpaceOnUse" x="0" y="0" width="128" height="128">
    <path fill="white" d="M0 0H128V128H0Z"/>
${mark}  </mask>
`,
    ],
    [/<path (?=d="M64 21)/, () => '<path mask="url(#mark)" '],
    // Centers the bell and its sound waves, 20 pt wide in a 22 pt image.
    [/viewBox="0 0 128 128"/, () => 'viewBox="2.42 5.07 118.36 118.36"'],
  ];

  const black = source.replace(/(\s(?:fill|stroke)=")white"/g, '$1black"');
  return cut.reduce((svg, [part, replacement]) => {
    if (!part.test(svg)) throw new Error(`review-bell.svg has no part that matches ${part}`);
    return svg.replace(part, replacement);
  }, black);
}
