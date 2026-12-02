import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// The page reads `trace.json` next to it (write one with `sluice compare --out web/public/trace.json`)
// and falls back to its bundled sample. No server: `npm run dev`, or open the built `dist/` with `npm run preview`.
export default defineConfig({
  plugins: [react()],
  base: "./",
  build: { assetsInlineLimit: 0 },
  server: { port: 5176 },
});
