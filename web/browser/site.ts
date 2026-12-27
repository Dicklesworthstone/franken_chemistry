import { afterAll, beforeAll, expect } from "bun:test";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";

type Check = (page: Page) => Promise<void>;

/** Serve OUT_DIR (default web/out). Every visit gets its own clean context and error log. */
async function openSite({ webgl = true }: { webgl?: boolean } = {}) {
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
  const browser = await chromium.launch({
    channel: "chrome", headless: true, args: webgl ? [] : ["--disable-webgl"],
  }).catch(error => {
    server.stop(true);
    throw error;
  });
  return {
    async visit(check: Check, javaScriptEnabled = true) {
      const page = await browser.newPage({ baseURL: server.url.origin, javaScriptEnabled });
      const errors: string[] = [];
      page.on("pageerror", e => errors.push(e.message));
      try {
        await check(page);
        expect(errors).toEqual([]);
      } finally {
        await page.close();
      }
    },
    async close() {
      try {
        await browser.close();
      } finally {
        server.stop(true);
      }
    },
  };
}

export async function onSite(check: Check, options?: { webgl?: boolean }) {
  const site = await openSite(options);
  try {
    await site.visit(check);
  } finally {
    await site.close();
  }
}

/** Use within a describe block to share Chrome startup across independent viewport tests. */
export function sharedSite() {
  let site: Awaited<ReturnType<typeof openSite>>;
  beforeAll(async () => { site = await openSite(); }, 30_000);
  // Playwright can spend 30 s waiting for Chrome to exit gracefully before
  // it starts cleanup. Do not race that wait with the page-test deadline.
  afterAll(async () => { await site?.close(); }, 90_000);
  return (check: Check, javaScriptEnabled = true) => site.visit(check, javaScriptEnabled);
}
