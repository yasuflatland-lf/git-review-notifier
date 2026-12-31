import { readdirSync, readFileSync } from "node:fs";
import { dirname, extname, join, resolve, sep } from "node:path";
import { Scanner } from "@tailwindcss/oxide";
import { __unstable__loadDesignSystem as loadDesignSystem } from "tailwindcss";

export const compiler = await loadDesignSystem(readFileSync("src/tokens/theme.css", "utf8"), {
  loadStylesheet: async (id, base) => {
    const path =
      id === "tailwindcss" ? resolve("node_modules/tailwindcss/index.css") : resolve(base, id);
    return { path, base: dirname(path), content: readFileSync(path, "utf8") };
  },
});

type Variant = NonNullable<ReturnType<typeof compiler.parseVariant>>;
function arbitraryVariant(variant: Variant): boolean {
  if (variant.kind === "arbitrary") return variant.selector.startsWith("@");
  if (variant.kind === "static") return false;
  if (variant.modifier?.kind === "arbitrary") return true;
  if (variant.kind === "compound") return arbitraryVariant(variant.variant);
  return (
    variant.value?.kind === "arbitrary" &&
    ["min", "max", "@", "@min", "@max", "supports"].includes(variant.root)
  );
}

function arbitrary(candidate: string) {
  if (!compiler.candidatesToCss([candidate])[0]) return false;
  return compiler
    .parseCandidate(candidate)
    .some(
      (part) =>
        part.kind === "arbitrary" ||
        (part.kind === "functional" &&
          (part.value?.kind === "arbitrary" || part.modifier?.kind === "arbitrary")) ||
        part.variants.some(arbitraryVariant),
    );
}

const scanner = new Scanner({});
/** Distinct Tailwind scanner candidates from source files, excluding tests and generated IPC. */
export function sourceCandidates(extensions: readonly string[]): string[] {
  const generated = join("src", "ipc", "generated") + sep;
  const candidates = new Set<string>();
  for (const entry of readdirSync("src", { recursive: true, withFileTypes: true })) {
    if (!entry.isFile() || /\.test\.tsx?$/.test(entry.name)) continue;
    const extension = extname(entry.name).slice(1);
    if (!extensions.includes(extension)) continue;
    const path = join(entry.parentPath, entry.name);
    if (path.startsWith(generated)) continue;
    const content = readFileSync(path, "utf8");
    for (const { candidate } of scanner.getCandidatesWithPositions({ content, extension })) {
      candidates.add(candidate);
    }
  }
  return [...candidates];
}

export function arbitraryValueLines(source: string, extension = "tsx") {
  return source.split("\n").flatMap((line, index) => {
    const content = line.replace(/;(?=\s|$)/g, " ");
    const candidates = scanner.getCandidatesWithPositions({ content, extension });
    return candidates.some(({ candidate }) => arbitrary(candidate)) ? [index + 1] : [];
  });
}

if (import.meta.main) {
  for (const entry of readdirSync("src", { recursive: true, withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const path = join(entry.parentPath, entry.name);
    for (const line of arbitraryValueLines(readFileSync(path, "utf8"), extname(path).slice(1))) {
      console.error(`${path}:${line} Use a theme token instead of an arbitrary Tailwind value.`);
      process.exitCode = 1;
    }
  }
}
