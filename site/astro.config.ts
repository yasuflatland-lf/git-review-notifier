import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";

export default defineConfig({
  base: process.env.SITE_BASE ?? "/",
  vite: {
    plugins: [tailwindcss()],
    define: { __SITE_DIR__: JSON.stringify(import.meta.dirname) },
  },
});
