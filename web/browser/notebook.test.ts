import { expect, test } from "bun:test";
import { join, resolve } from "node:path";
import { chromium } from "playwright-core";
import { checkNotebook } from "../src/check-notebook";

test("the published notebook discloses forecast order and recomputes all 41 blends", async () => {
  const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : resolve(import.meta.dir, "../out");
  if (!(await Bun.file(join(out, "notebook/index.html")).exists())) throw Error("Build the notebook before running the browser test");
  const files = new Set(new Bun.Glob("**/*").scanSync({ cwd: out, onlyFiles: true }));
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    fetch(request) {
      const path = new URL(request.url).pathname.slice(1);
      const name = path.endsWith("/") ? path + "index.html" : path;
      return files.has(name) ? new Response(Bun.file(join(out, name))) : new Response("Not found", { status: 404 });
    },
  });
  try {
    const browser = await chromium.launch({ channel: "chrome", headless: true });
    try {
      const page = await browser.newPage({ baseURL: server.url.origin });
      const errors: string[] = [];
      page.on("pageerror", (e) => errors.push(e.message));
      await checkNotebook(page);
      expect(errors).toEqual([]);
    } finally {
      await browser.close();
    }
  } finally {
    server.stop(true);
  }
}, 90_000);
