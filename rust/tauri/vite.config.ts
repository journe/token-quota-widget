import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { functionsMixins } from "vite-plugin-functions-mixins";

export default defineConfig({
  plugins: [svelte(), functionsMixins({ deps: ["m3-svelte"] })],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
});