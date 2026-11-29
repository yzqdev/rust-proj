import { defineConfig } from "vitest/config";
import vue from "@vitejs/plugin-vue";
import wasm from "vite-plugin-wasm";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  plugins: [vue(), wasm(), tailwindcss()],
  server: {
    port: 5173,
  },
  build: {
    target: "es2022",
  },
  test: {
    environment: "node",
    include: ["tests/**/*.test.ts"],
  },
});
