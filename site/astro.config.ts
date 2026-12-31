import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";
import { latestVersionFile } from "./src/latest-version.ts";

export default defineConfig({
  site: "https://yasuflatland-lf.github.io",
  base: process.env.SITE_BASE ?? "/",
  integrations: [latestVersionFile(process.env)],
  vite: {
    plugins: [tailwindcss()],
    define: { __SITE_DIR__: JSON.stringify(import.meta.dirname) },
  },
});
