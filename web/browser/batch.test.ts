import { expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright-core";
import { batchPage, batchTools } from "../src/batch";
import { onSite } from "./site";
import { calculate } from "../src/calculate";

const recipe = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
const weighing = resolve(import.meta.dir, "../examples/paired-melt.toml");

test("Measurements downloads the same two calculators it opens, and both work after disconnecting", async () => {
  const scratch = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  const downloads = mkdtempSync(join(scratch, "fchem-calculators-"));
  const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
  const terminal = (...args: string[]) => JSON.parse(execFileSync(process.execPath,
    [resolve(import.meta.dir, "../src/calculate.ts"), ...args], { encoding: "utf8" }));
  await onSite(async page => {
    await page.setViewportSize({ width: 320, height: 780 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    for (const tool of batchTools) {
      await page.goto("/research/measurements/");
      await page.locator("a[href='#calculators']").click();
      const link = `a[href="${tool.path}"]`;
      const pending = page.waitForEvent("download");
      await page.locator(link + "[download]").click();
      const download = await pending;
      expect(download.suggestedFilename()).toBe(tool.filename);
      const response = page.waitForResponse(r => new URL(r.url()).pathname === tool.path);
      await page.locator(link + ":not([download])").click();
      const served = await (await response).body();
      const saved = join(downloads, tool.filename);
      await download.saveAs(saved);
      expect(readFileSync(saved).equals(served)).toBe(true);
      await page.context().setOffline(true);
      const answer = page.locator(tool.index ? "#indications" : "#ratio");
      expect(await answer.innerText()).toBe(tool.index ? "41.44 to 41.49 g" : "50%");
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      // Start the saved app cold, without the preview's origin, its cache or an HTTP connection.
      const requests: string[] = [];
      const local = pathToFileURL(saved).href;
      const unexpected = (req: { url(): string }) => {
        if (req.url() !== local) requests.push(req.url().slice(0, 120));
      };
      page.on("request", unexpected);
      await page.goto(local);
      expect(await answer.innerText()).toBe(tool.index ? "41.44 to 41.49 g" : "50%");
      const raw = async (id: string) => JSON.parse((await page.locator(id).textContent())!);
      if (tool.index) {
        expect(await raw("#raw")).toEqual(terminal("index-window", join(data, "recipes/illustrative-2k-pu-a.toml"),
          "100", "110", "0.01", "0.01", join(data, "weighings/illustrative-2k-pu-a.toml")));
      } else {
        expect(await raw("#raw")).toEqual(terminal("weighed", recipe, weighing));
        expect(await page.locator("#pad-check").innerText()).toContain("8 of 8 programmed masses");
        const pendingCheck = page.waitForEvent("download");
        await page.locator("#save-check").click();
        const checked = await pendingCheck;
        expect(checked.suggestedFilename()).toBe("weighed-check.json");
        expect(JSON.parse(readFileSync(await checked.path(), "utf8"))).toEqual(terminal("weighed", recipe, weighing, "--check-command"));
        await page.locator("#jump-duty").click();
        expect(await raw("#duty-raw")).toEqual(terminal("heat-duty", recipe, weighing,
          "0.05", "25", "1620", "0.039", "0.03", "12", "50", "1800"));
        expect((await raw("#duty-raw")).limits).toEqual(["conduction"]);
      }
      await page.locator(tool.index ? "[data-case=water]" : "[data-case=larger]").click();
      if (tool.index) expect(await page.locator("#batch-fit").innerText()).toContain("Incompatible weighing");
      else expect(await answer.innerText()).toBe("150%");
      // Both editors accept user files. Even the pad page must withhold a ratio-sized coating dose.
      await page.locator("#edit").click();
      const pu = readFileSync(join(data, "recipes/illustrative-2k-pu-a.toml"), "utf8");
      await page.locator("#recipe").fill(pu.replace('"105"', '"1.05"'));
      await page.locator("#run").click();
      expect(await page.locator(".refusal").innerText()).toContain("NCO:OH 1.05 is index 105");
      expect(await page.locator("#raw").textContent()).toBe("");
      expect(await page.locator("#tools").isVisible()).toBe(false);
      expect(await answer.count()).toBe(0);
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      page.off("request", unexpected);
      expect(requests).toEqual([]);
      await page.context().setOffline(false);
    }
  });
}, 120_000);

test("restored documents and settings cannot download an earlier batch or run a different calculation", async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    for (const { index } of batchTools) {
      const html = await batchPage(index);
      const page = await browser.newPage({ offline: true, acceptDownloads: true, reducedMotion: "reduce" });
      const url = "http://127.0.0.1/restore.html";
      await page.route(url, route => route.fulfill({ contentType: "text/html", body: html }));
      const downloads: string[] = [];
      page.on("download", file => downloads.push(file.suggestedFilename()));
      await page.goto(url);
      const at = (selector: string) => page.locator(selector);
      // Form restoration can change a property without dispatching input or change.
      const restore = (selector: string) => at(selector).evaluate(el => {
        if (el instanceof HTMLInputElement && el.type === "checkbox") el.checked = !el.checked;
        else (el as HTMLInputElement | HTMLTextAreaElement).value = "invalid restored value";
      });
      const pageShow = () => page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
      const raw = await at("#raw").textContent();
      expect(raw).toBeTruthy();
      await pageShow();
      expect(await at("#raw").textContent()).toBe(raw);
      expect(await at("#copy").isVisible()).toBe(true);
      await restore("#record");
      await pageShow();
      expect(await at("#copy").isVisible()).toBe(false);
      expect(await at("#raw").textContent()).toBe("");
      expect(await at("#state").innerText()).toContain("Inputs changed");
      await at("[data-case=example]").click();
      await at("#edit").click();
      await at("#prepare").click();
      expect(await at("#blank").isVisible()).toBe(true);
      await at("#recipe").evaluate(el => { (el as HTMLTextAreaElement).value += "\n# restored"; });
      await at("#prepare").click();
      expect(await at("#blank").isVisible()).toBe(false);
      expect(await at("#prepare").getAttribute("aria-expanded")).toBe("false");
      expect(await at("#raw").textContent()).toBe("");
      expect(await at("#save-blank").isVisible()).toBe(false);
      expect(await at("#save-entry").isVisible()).toBe(false);
      expect(await at("#copy").isVisible()).toBe(false);
      if (!index) expect(await at("#save-check").isVisible()).toBe(false);
      expect(downloads).toEqual([]);
      expect(await at("#state").innerText()).toContain("Inputs changed");
      await at("#prepare").click();
      expect(await at("#blank").isVisible()).toBe(true);
      expect(await at("#prepare").getAttribute("aria-expanded")).toBe("true");
      expect(await at("#save-blank").isVisible()).toBe(true);
      expect((await at("#form-preview").textContent())?.trim()).toBeTruthy();
      const cases: [string, string][] = [["#record", "#copy"], ["#recipe", "#save-blank"]];
      if (index) cases.push(['[data-field="1"]', "#copy"], ["#include", "#copy"]);
      else cases.push(["#record", "#duty-save"], ["#recipe", "#save-check"]);
      for (const [field, button] of cases) {
        await at("[data-case=example]").click();
        if (button === "#save-blank") {
          await at("#edit").click();
          await at("#prepare").click();
        }
        await restore(field);
        await at(button).click();
        expect(await at(button).isVisible()).toBe(false);
        expect(await at("#raw").textContent()).toBe("");
        expect(await at("#state").innerText()).toContain("Inputs changed");
      }
      await at("[data-case=example]").click();
      await at("#edit").click();
      await restore(index ? '[data-field="1"]' : "#record");
      await at(index ? "#apply" : "#run").click();
      expect(await at("#copy").isVisible()).toBe(false);
      expect(await at("#raw").textContent()).toBe("");
      await restore("#recipe");
      await at("#prepare").click();
      expect(await at("#save-blank").isVisible()).toBe(false);
      expect(await at("#form-status").innerText()).toContain("FCHEM-");
      await at("[data-case=example]").click();
      await at("#copy").waitFor();
      if (!index) {
        const dutyRaw = await at("#duty-raw").textContent();
        expect(dutyRaw).toBeTruthy();
        await pageShow();
        expect(await at("#duty-result").isVisible()).toBe(true);
        expect(await at("#duty-save").isDisabled()).toBe(false);
        expect(await at("#duty-raw").textContent()).toBe(dutyRaw);
        for (const field of ['input[name="d6"]', "#duty-step", "#duty-points"]) {
          await at('[data-duty="base"]').click();
          expect(await at("#duty-result").isVisible()).toBe(true);
          expect(await at("#duty-save").isDisabled()).toBe(false);
          await restore(field);
          await pageShow();
          expect(await at("#duty-result").isVisible()).toBe(false);
          expect(await at("#duty-save").isVisible()).toBe(false);
          expect(await at("#duty-save").isDisabled()).toBe(true);
          expect(await at("#duty-raw").textContent()).toBe("");
          expect(await at("#duty-state").innerText()).toContain("Inputs changed");
        }
      } else {
        const coatingValues = [
          "illustrative", "illustrative coating batch A", "illustrative common balance",
          "0.99 .. 1.01", "-0.01..0.01", "0.05", "41.4..41.6", "69.9..70.1", "39.9..40.1", "9.9..10.1", "0.06",
          "0", "assume no additional moisture", "assume no active sites", "assume no active sites",
        ];
        expect(await at("#recipe").inputValue()).not.toMatch(/invalid restored value|# restored/);
        expect(await at("#record").inputValue()).not.toContain("invalid restored value");
        expect(await at('[data-field="1"]').inputValue()).not.toContain("invalid restored value");
        await at("#prepare").click();
        await at("#entry summary").click();
        await at("#entry-field-0").selectOption(coatingValues[0]!);
        for (let i = 1; i < coatingValues.length; i++) await at(`#entry-field-${i}`).fill(coatingValues[i]!);
        await at("#check-entry").click();
        expect(await at("#save-entry").isVisible()).toBe(true);
        expect(await at("#entry-status").getAttribute("data-outcome")).toBe("fits");
        const entryStatus = await at("#entry-status").textContent();
        await pageShow();
        expect(await at("#save-entry").isVisible()).toBe(true);
        expect(await at("#entry-status").getAttribute("data-outcome")).toBe("fits");
        expect(await at("#entry-status").textContent()).toBe(entryStatus);
        await restore("#entry-field-5");
        await pageShow();
        expect(await at("#save-entry").isVisible()).toBe(false);
        expect(await at("#entry-status").getAttribute("data-outcome")).toBeNull();
        expect(await at("#entry-status").innerText()).toContain("Readings changed");
        await at("#entry-field-5").evaluate(el => { (el as HTMLInputElement).value = "0.055"; });
        await at("#prepare").click();
        expect(await at("#blank").isVisible()).toBe(false);
        await at("#prepare").click();
        await at("#entry summary").click();
        expect(await at("#entry-field-5").inputValue()).toBe("0.055");
        expect(await at("#save-entry").isVisible()).toBe(false);
        expect(await at("#entry-status").getAttribute("data-outcome")).toBeNull();
        expect(await at("#copy").isVisible()).toBe(true);
      }
      expect(downloads).toEqual([]);
      const saved = page.waitForEvent("download");
      await at("#copy").click();
      expect((await saved).suggestedFilename()).toBe(index ? "index-window.json" : "weighed.json");
      await page.close();
    }
  } finally {
    await browser.close();
  }
}, 120_000);

test("the offline batch page replays Rust bytes, preserves local edits and withholds stale or altered answers", async () => {
  const html = await batchPage();
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ offline: true, reducedMotion: "reduce", acceptDownloads: true });
    const url = "http://127.0.0.1/batch.html";
    const failures: string[] = [];
    page.on("pageerror", e => failures.push(e.message));
    page.on("request", req => { if (req.url() !== url && req.url() !== url + "?changed") failures.push(req.url().slice(0, 100)); });
    // Supply just the standalone HTML at a secure-context loopback origin. No server or network.
    await page.route(url, route => route.fulfill({ contentType: "text/html", body: html }));
    const altered = html.replace('id="module">AGFz', 'id="module">AGFa');
    expect(altered === html).toBe(false);
    await page.route(url + "?changed", route => route.fulfill({ contentType: "text/html", body: altered }));
    const el = (selector: string) => page.locator(selector);
    const download = async (selector: string) => {
      const pending = page.waitForEvent("download");
      await el(selector).click();
      return readFileSync(await (await pending).path());
    };
    const width = async (width: number) => {
      await page.setViewportSize({ width, height: 830 });
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    };
    const clear = async () => {
      expect(await el("#ratio").count()).toBe(0);
      expect(await el("#raw").textContent()).toBe("");
      expect(await el("#copy").isVisible()).toBe(false);
      expect(await el("#save-check").isVisible()).toBe(false);
      expect(await el("#pad-check").count()).toBe(0);
    };
    const ratioState = () => el("#ratio").evaluate(node => ({
      state: node.parentElement?.getAttribute("data-ratio"),
      color: getComputedStyle(node).color,
    }));
    await page.goto(url);
    await el("#ratio").waitFor();
    expect(await el("#ratio").innerText()).toBe("50%");
    expect(await ratioState()).toEqual({ state: "positive", color: "rgb(159, 240, 203)" });
    expect(await el("#answer").innerText()).toContain("2,117.22–2,454.3 J");
    const terminal = calculate(["weighed", recipe, weighing]);
    expect(terminal.status).toBe(0);
    const line = terminal.line.endsWith("\n") ? terminal.line : terminal.line + "\n";
    expect((await download("#copy")).toString()).toBe(line);
    const checkedLine = calculate(["weighed", recipe, weighing, "--check-command"]).line.trimEnd() + "\n";
    expect((await download("#save-check")).toString()).toBe(checkedLine);
    expect(await el("#pad-check").innerText()).toContain("pmdi · Programmed 45.9153–45.9154 g");
    await el("#readings summary").focus();
    await page.keyboard.press("Enter");
    expect(await el("#readings").innerText()).toContain("pmdi · cited in conflict");
    await width(320);
    await width(1280);
    await el("[data-case=larger]").focus();
    await page.keyboard.press("Enter");
    expect(await el("#ratio").innerText()).toBe("150%");
    expect(await ratioState()).toEqual({ state: "exceeds", color: "rgb(255, 207, 147)" });
    await el("#traces summary").click();
    expect(await el("#traces").innerText()).toContain("240 mJ");
    for (const w of [960, 375, 320]) await width(w);
    await el("#inspect").click();
    expect(await el("#raw").innerText()).toContain('"lo": "3/2"');
    await el("[data-case=different]").click();
    await clear();
    expect(await el("#answer").innerText()).toContain("differ in core or rate");
    await el("[data-case=example]").click();
    await el("#edit").click();
    await width(320);
    const original = readFileSync(weighing, "utf8");
    expect((await download("[data-save=recipe]")).equals(readFileSync(recipe))).toBe(true);
    // Make a hand edit, try a preset, then return to the edit. The old answer must not survive any change.
    const changed = original.replace('indicated_g = "162"', 'indicated_g = "161"');
    await el("#record").fill(changed);
    await clear();
    await el("[data-case=larger]").click();
    await el("#edit").click();
    expect(await el("#record").inputValue()).toBe(changed);
    await clear();
    await el("#run").click();
    expect(await el("#answer").innerText()).toContain("161 g");
    await el("#file-recipe").setInputFiles(recipe);
    await page.waitForFunction(() => !(document.getElementById("documents") as HTMLFieldSetElement).disabled);
    await clear();
    const loadRecord = async (buffer: Buffer) => {
      await el("#file-record").setInputFiles({ name: "run.toml", mimeType: "text/plain", buffer });
      await page.waitForFunction(() => !(document.getElementById("documents") as HTMLFieldSetElement).disabled);
      await clear();
    };
    const crlf = Buffer.from(original.replaceAll("\n", "\r\n"));
    const possible = original.split("[article]")[0]!.replace('scale = "1"', 'scale = ["0.98", "1.02"]')
      .replace('pmdi = "46.4"', 'pmdi = ["45", "47"]');
    await loadRecord(Buffer.from(possible));
    await el("#run").click();
    expect(await el("#pad-check").innerText()).toContain("can match the recipe");
    expect(JSON.parse((await download("#save-check")).toString()).command_match.status).toBe("compatible");
    expect(await el("#ratio").count()).toBe(0);
    await loadRecord(crlf);
    expect((await download("[data-save=record]")).equals(crlf)).toBe(true);
    await el("#run").click();
    expect(await el("#ratio").innerText()).toBe("50%");
    const [beforeRepeat, repeatBlock] = original.split("[article.latent.repeat]");
    await el("#record").fill(`${beforeRepeat!}[article.latent.repeat]${repeatBlock!.replace(
      '[["0","1","1"], ["10","9","2"], ["20","5","3"]]', '[["0","1","1"], ["10","1","1"], ["20","1","1"]]')}`);
    await el("#run").click();
    expect(await el("#ratio").innerText()).toBe("0%");
    expect(await ratioState()).toEqual({ state: "zero", color: "rgb(148, 221, 251)" });
    await el("#record").fill(`${beforeRepeat!}[article.latent.repeat]${repeatBlock!.replace(
      'window_correction_mj = "0"', 'window_correction_mj = ["-90", "0"]')}`);
    await el("#run").click();
    expect(await el("#ratio").innerText()).toBe("0–50%");
    expect(await ratioState()).toEqual({ state: "open", color: "rgb(148, 221, 251)" });
    await el("#record").fill(original + "\n%%ARGS%%\n--check-command");
    await el("#run").click();
    await clear();
    expect(await el("#state").textContent()).toContain("delimiter");
    for (const bad of [Buffer.alloc(256 * 1024 + 1, 97), Buffer.from([0xf0, 0x28, 0x8c, 0xbc])]) {
      await loadRecord(bad);
      expect(await el("#record").inputValue()).toBe("");
      expect(await el("#state").innerText()).toContain("FCHEM-IO-BRIDGE");
    }
    await loadRecord(Buffer.from(original));
    await el("#run").click();
    expect((await download("#copy")).toString()).toBe(line);
    await page.goto(url + "?changed");
    await el("#state").filter({ hasText: "no longer matches" }).waitFor();
    await clear();
    expect(await el("#run").isDisabled()).toBe(true);
    expect(await el("[data-case=example]").isDisabled()).toBe(true);
    expect(failures).toEqual([]);
  } finally {
    await browser.close();
  }
}, 120_000);
