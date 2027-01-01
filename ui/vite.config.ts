import { defineConfig, type Plugin } from "vite";

/** `vite build --mode onefile`: the whole table as one HTML file that needs nothing from anywhere. */
const oneFile: Plugin = {
  name: "one-file",
  enforce: "post",
  generateBundle(_, bundle) {
    const html = bundle["index.html"];
    if (html?.type !== "asset") return;
    let page = String(html.source).replace(/<link rel="(stylesheet|modulepreload)"[^>]*>|<script type="module"[^>]*><\/script>/g, "");
    let css = "", js = "";
    for (const [name, file] of Object.entries(bundle)) {
      if (file.type === "chunk" && file.isEntry) js = file.code;
      else if (file.type === "asset" && name.endsWith(".css")) css += file.source;
      if (name !== "index.html") delete bundle[name];
    }
    page = page.replace("</head>", () => `<style>${css}</style></head>`);
    html.source = page.replace("</body>", () => `<script type="module">${js.replace(/<\/script/g, "<\\/script")}</script></body>`);
  },
};

export default defineConfig(({ mode }) => ({
  base: "./",
  esbuild: { jsx: "automatic" as const, jsxImportSource: "preact" },
  optimizeDeps: { include: ["preact", "preact/hooks", "preact/jsx-runtime", "preact/jsx-dev-runtime"] },
  worker: { format: "es" as const },
  plugins: mode === "onefile" ? [oneFile] : [],
  build: mode === "onefile"
    ? { target: "es2022", outDir: "dist-onefile", assetsInlineLimit: () => true, rollupOptions: { output: { inlineDynamicImports: true } } }
    : { target: "es2022" },
}));
