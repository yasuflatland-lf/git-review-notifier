import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  clearScreen: false,
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },
  optimizeDeps: {
    entries: ["index.html"],
  },
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["docs", ".claude", ".superpowers", "dist", "coverage", "src-tauri"].map((dir) =>
        fileURLToPath(new URL(dir, import.meta.url)),
      ),
    },
  },
  test: {
    environment: "jsdom",
    include: ["src/**/*.test.{ts,tsx}", "scripts/**/*.test.ts"],
    setupFiles: ["./src/test-setup.ts"],
    coverage: {
      provider: "v8",
      exclude: [
        "src/ipc/generated/**",
        "src/ipc/fixtures/**",
        "src/ipc/mockClient.ts",
        "src/components/listFixtures.ts",
        "src/components/listArbitraries.ts",
        "src/test-setup.ts",
        "src/webview-globals.ts",
      ],
      include: ["src/**/*.{ts,tsx}"],
      reporter: ["text", "lcov"],
      reportsDirectory: "coverage",
    },
  },
});
