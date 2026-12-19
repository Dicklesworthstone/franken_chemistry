import { expect } from "bun:test";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";

/** Serve the built site in OUT_DIR (default web/out) and run `check` on a fresh Chrome page. Page errors fail it. */
export async function onSite(check: (page: Page) => Promise<void>) {
  const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : resolve(import.meta.dir, "../out");
  if (!(await Bun.file(join(out, "notebook/index.html")).exists())) throw Error("Build the site before running the browser tests");
  const files = new Set(new Bun.Glob("**/*").scanSync({ cwd: out, onlyFiles: true }));
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    fetch(request) {
      const path = new URL(request.url).pathname.slice(1);
      const name = path === "" || path.endsWith("/") ? path + "index.html" : path;
      return files.has(name) ? new Response(Bun.file(join(out, name))) : new Response("Not found", { status: 404 });
    },
  });
  try {
    const browser = await chromium.launch({ channel: "chrome", headless: true });
    try {
      const page = await browser.newPage({ baseURL: server.url.origin });
      const errors: string[] = [];
      page.on("pageerror", (e) => errors.push(e.message));
      await check(page);
      expect(errors).toEqual([]);
    } finally {
      await browser.close();
    }
  } finally {
    server.stop(true);
  }
}
