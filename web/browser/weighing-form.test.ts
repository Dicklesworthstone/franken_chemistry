import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright-core";
import { batchPage, batchTools } from "../src/batch";
import { calculate } from "../src/calculate";

test("a new weighing uses only the open recipe, including offline after edits and imports", async () => {
  const dir = mkdtempSync(join(process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir(), "fchem-blank-"));
  const recipes = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data/recipes");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ offline: true, reducedMotion: "reduce", acceptDownloads: true });
    const failures: string[] = [];
    page.on("pageerror", e => failures.push(e.message));
    page.on("request", req => { if (!req.url().startsWith("file:")) failures.push(req.url().slice(0, 120)); });
    const el = (id: string) => page.locator("#" + id);
    const gone = async () => {
      expect(await el("save-blank").isVisible()).toBe(false);
      expect(await el("form-preview").textContent()).toBe("");
    };
    for (const { index, filename } of batchTools) {
      const path = join(dir, filename);
      writeFileSync(path, await batchPage(index), { flag: "wx" });
      const recipe = join(recipes, index ? "illustrative-2k-pu-a.toml" : "illustrative-visco-pcm-b.toml");
      const terminal = calculate(["weighing-form", recipe, ...(index ? ["--pu"] : [])]);
      expect(terminal.status).toBe(0);
      const toml = terminal.json.toml;
      if (typeof toml !== "string") throw Error("Terminal response did not contain blank TOML.");
      await page.goto(pathToFileURL(path).href);
      await el("edit").click();
      const original = await el("record").inputValue();
      const result = await el("raw").textContent();
      expect(result).toBeTruthy();
      await el("prepare").focus();
      await page.keyboard.press("Enter");
      expect(await el("form-preview").textContent()).toBe(toml);
      expect(await el("record").inputValue()).toBe(original);
      expect(await el("raw").textContent()).toBe(result);
      for (const width of [320, 1240]) {
        await page.setViewportSize({ width, height: 800 });
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      }
      const pending = page.waitForEvent("download");
      await el("save-blank").click();
      const file = await pending;
      expect(file.suggestedFilename()).toBe("new-weighing.toml");
      expect(readFileSync(await file.path(), "utf8")).toBe(toml);
      await page.getByRole("button", { name: "Close preview" }).click();
      await gone();
      await el("prepare").click();
      await el("file-record").setInputFiles(await file.path());
      await page.waitForFunction(() => document.querySelector<HTMLTextAreaElement>("#record")?.value.startsWith("# New weighing"));
      await gone();
      await el("run").click();
      expect(await el("answer").innerText()).toContain("FCHEM-");
      expect(await el("copy").isVisible()).toBe(false);

      await el("record").fill("");
      const current = await el("recipe").inputValue();
      const changed = current.replace(index ? "hdi_trimer" : "pmdi", "new-slot");
      expect(changed).not.toBe(current);
      await el("recipe").fill(changed);
      await el("prepare").click();
      expect(await el("form-preview").textContent()).toContain('new-slot = ""');
      expect(await el("record").inputValue()).toBe("");
      await page.locator("[data-case=example]").click();
      await gone();
      await el("edit").click();
      expect(await el("recipe").inputValue()).toBe(changed);
      await el("prepare").click();
      expect(await el("form-preview").textContent()).toContain('new-slot = ""');
      await el("recipe").fill("not a recipe");
      await gone();
      await el("prepare").click();
      expect(await el("form-status").innerText()).toContain("FCHEM-");
      await gone();
      await el("file-recipe").setInputFiles(recipe);
      await page.waitForFunction(() => document.querySelector<HTMLTextAreaElement>("#recipe")?.value.includes("fchem.recipe.v1"));
      await el("prepare").click();
      expect(await el("form-preview").textContent()).toBe(toml);
    }
    expect(failures).toEqual([]);
  } finally {
    await browser.close();
  }
}, 120_000);
