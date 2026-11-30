import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Some Solana packages expect Node globals in the browser.
// The `define` entries are a common workaround; `buffer` is polyfilled in src/polyfill.ts.
export default defineConfig({
  plugins: [react()],
  define: {
    "process.env": {},
    global: "globalThis",
  },
});
