import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

/**
 * Lightweight dev-only proxy middleware so browser preview (`npm run dev`)
 * can query MangaDex, arXiv, Standard Ebooks, and custom OPDS feeds without CORS issues.
 * In the native Tauri desktop app, Rust (`fl-sources`) handles all HTTP requests directly.
 */
function folioProxyPlugin() {
  return {
    name: "folio-dev-proxy",
    configureServer(server) {
      server.middlewares.use(async (req, res, next) => {
        if (!req.url?.startsWith("/api/proxy")) return next();
        try {
          const parsed = new URL(req.url, "http://127.0.0.1");
          const target = parsed.searchParams.get("url");
          if (!target || !/^https?:\/\//i.test(target)) {
            res.statusCode = 400;
            res.end(JSON.stringify({ error: "Invalid proxy URL" }));
            return;
          }
          const upstream = await fetch(target, {
            redirect: "follow",
            headers: {
              "User-Agent": "Folio/2.0.0 (+https://github.com/tonio-sleep/folio)",
              Accept: req.headers.accept || "*/*",
            },
          });
          const ct = upstream.headers.get("content-type") || "";
          const buf = Buffer.from(await upstream.arrayBuffer());
          if (ct.startsWith("image/") && buf.length < 256) {
            res.statusCode = 404;
            res.end();
            return;
          }
          res.statusCode = upstream.status;
          if (ct) res.setHeader("Content-Type", ct);
          const dlName = parsed.searchParams.get("download");
          if (dlName) {
            res.setHeader(
              "Content-Disposition",
              `attachment; filename="${dlName.replace(/"/g, "")}"`,
            );
          }
          res.end(buf);
        } catch (err) {
          res.statusCode = 502;
          res.setHeader("Content-Type", "application/json");
          res.end(JSON.stringify({ error: String(err) }));
        }
      });
    },
  };
}

export default defineConfig({
  plugins: [svelte(), folioProxyPlugin()],
  clearScreen: false,
  build: {
    outDir: "build",
    emptyOutDir: true,
  },
  server: {
    port: 4173,
    strictPort: true,
    host: "127.0.0.1",
    watch: {
      ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"],
    },
  },
});
