import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { defineConfig } from "vite";

import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";

const root = dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  plugins: [
    tanstackRouter({
      target: "react",
      autoCodeSplitting: true,
      routesDirectory: "./src/routes/main",
      generatedRouteTree: "./src/routeTree.gen.ts",
    }),
    react(),
    tailwindcss(),
  ],
  clearScreen: false,
  resolve: {
    alias: { "@": resolve(root, "src") },
  },
  server: {
    host: "127.0.0.1",
    port: 1421,
    strictPort: true,
    watch: {
      usePolling: true,
      interval: 400,
      ignored: ["**/node_modules/**", /[\\/]sed\w{6}$/, /\.tmp$/, /~$/],
    },
  },
  build: {
    outDir: "../../crates/median-app/dist",
    emptyOutDir: true,
    rollupOptions: {
      input: {
        main: resolve(root, "index.html"),
        launcher: resolve(root, "launcher.html"),
      },
    },
  },
});
