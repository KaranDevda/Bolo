import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, fs: { allow: [".."] }, watch: { ignored: ["**/src-tauri/**"] } },
  build: { target: "safari17", rollupOptions: { input: ["index.html", "companion.html"] } },
  test: { include: ["src/**/*.test.ts"] },
});
