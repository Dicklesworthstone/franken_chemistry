import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright-core";
import { batchPage } from "../src/batch";
import { calculate } from "../src/calculate";

for (const pu of [false, true]) {
  test(`enter and save a separate ${pu ? "coating" : "pad"} weighing without a connection`, async () => {
    const scratch = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
    const dir = mkdtempSync(join(scratch, "fchem-entry-"));
    const file = join(dir, "local.html");
    writeFileSync(file, await batchPage(pu), { flag: "wx" });
    const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
    const recipe = join(data, "recipes", pu ? "illustrative-2k-pu-a.toml" : "illustrative-visco-pcm-b.toml");
    const reference = readFileSync(pu ? join(data, "weighings/illustrative-2k-pu-a.toml")
      : resolve(import.meta.dir, "../examples/paired-melt.toml"), "utf8").split("[article]")[0]!;
    const browser = await chromium.launch({ channel: "chrome", headless: true });
    try {
      const page = await browser.newPage({ offline: true, reducedMotion: "reduce", acceptDownloads: true,
        viewport: { width: 320, height: 820 } });
      const failures: string[] = [];
      page.on("pageerror", e => failures.push(e.message));
      page.on("request", r => { if (!r.url().startsWith("file:")) failures.push(r.url().slice(0, 130)); });
      await page.goto(pathToFileURL(file).href);
      const at = (id: string) => page.locator("#" + id);
      const open = async () => {
        await at("prepare").click();
        await at("entry").locator("summary").press("Enter");
      };
      await at("edit").click();
      const original = await at("record").inputValue();
      const answer = await at("raw").textContent();
      expect(answer).toBeTruthy();
      await open();
      const fields = at("entry-fields");
      const check = at("check-entry"), save = at("save-entry"), status = at("entry-status");
      const origin = fields.getByLabel("Origin", { exact: true });
      const water = fields.getByLabel("water", { exact: true });
      expect(await water.inputValue()).toBe("");
      await check.press("Enter");
      expect(await status.innerText()).toContain("Choose the origin");
      expect(await origin.evaluate(el => el === document.activeElement)).toBe(true);
      expect(await save.isVisible()).toBe(false);

      // Populate by the public labels, without assuming recipe order or parsing the generated blank.
      type Reading = string | string[];
      const feed = Bun.TOML.parse(reference) as {
        source: string; calibration_source: string; programmed_total_g: string;
        scale: Reading; offset_g: Reading; indicated_g: Record<string, Reading>;
        pu: { residual_water_g: Reading; residual_water_source: string; inactive: Record<string, string> };
      };
      const values = {
        "Weighing source": feed.source, "Calibration source": feed.calibration_source,
        "Scale factor": feed.scale, "Offset · g": feed.offset_g,
        ...(!pu ? { "Programmed mass · g": feed.programmed_total_g } :
          { "Water already in feeds · g": feed.pu.residual_water_g, "Water source or assumption": feed.pu.residual_water_source }),
      };
      await origin.selectOption("illustrative");
      for (const [label, name] of Object.entries(values)) {
        await fields.getByLabel(label, { exact: true }).fill(Array.isArray(name) ? name.join(" .. ") : name);
      }
      const readings = fields.getByRole("group", { name: "Separate net readings · g" });
      for (const [name, value] of Object.entries(feed.indicated_g))
        await readings.getByLabel(name, { exact: true }).fill(Array.isArray(value) ? value.join(" .. ") : value);
      if (pu) {
        const exclusions = fields.getByRole("group", { name: "Exclusion evidence" });
        for (const [name, value] of Object.entries(feed.pu.inactive))
          await exclusions.getByLabel(name, { exact: true }).fill(value);
      }
      const scale = fields.getByLabel("Scale factor", { exact: true });
      const factor = await scale.inputValue();
      await scale.fill("100");
      await check.press("Enter");
      expect(await status.innerText()).toContain("scale 100 is outside 0.5 to 2. Give it as a multiplier: 100% is 1");
      expect(await scale.inputValue()).toBe("100");
      expect(await save.isVisible()).toBe(false);
      await scale.fill(factor);
      await check.press("Enter");
      expect(await status.getAttribute("data-outcome")).toBe(pu ? "fits" : "conflict");
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      const pending = page.waitForEvent("download");
      await save.click();
      const download = await pending;
      expect(download.suggestedFilename()).toBe("entered-weighing.toml");
      const saved = join(dir, download.suggestedFilename());
      await download.saveAs(saved);
      expect(Bun.TOML.parse(readFileSync(saved, "utf8"))).toEqual(feed);
      const replay = calculate(["weighed", recipe, saved, "--check-command"]);
      expect(replay.status).toBe(0);
      expect(replay.json.command_match).toMatchObject({ status: pu ? "compatible" : "incompatible" });
      expect(replay.json.article).toBeUndefined();
      expect(await at("record").inputValue()).toBe(original);
      expect(await at("raw").textContent()).toBe(answer);
      await water.evaluate(el => { (el as HTMLInputElement).value = "0"; });
      await save.click();
      expect(await save.isVisible()).toBe(false);
      expect(await status.innerText()).toContain("Readings changed");
      await water.fill("2 .. 1");
      expect(await save.isVisible()).toBe(false);
      expect(await status.innerText()).toBe("");
      await check.click();
      expect(await status.innerText()).toContain("FCHEM-");
      expect(await save.isVisible()).toBe(false);
      await water.fill(pu ? "0.061" : "1.8");
      await check.click();
      expect(await status.getAttribute("data-outcome")).toBe("conflict");
      await page.setViewportSize({ width: 1280, height: 860 });
      const old = await at("recipe").inputValue();
      await at("recipe").evaluate(el => { (el as HTMLTextAreaElement).value += "\n# restored by browser"; });
      await save.click();
      expect(await status.innerText()).toContain("recipe changed");
      expect(await at("raw").textContent()).toBe("");
      expect(await at("copy").isVisible()).toBe(false);
      expect(await at("form-preview").textContent()).toBe("");
      expect(await at("save-blank").isVisible()).toBe(false);
      expect(await at("state").innerText()).toContain("Inputs changed");
      if (!pu) {
        expect(await at("save-check").isVisible()).toBe(false);
        expect(await at("duty").isVisible()).toBe(false);
      }
      await check.click();
      expect(await save.isVisible()).toBe(false);
      await at("recipe").fill(old + "\n# other command document");
      await open();
      expect(await water.inputValue()).toBe("");
      expect(await save.isVisible()).toBe(false);
      await at("recipe").fill(old);
      await open();
      expect(await at("save-blank").isVisible()).toBe(true);
      expect(await water.inputValue()).toBe(pu ? "0.061" : "1.8");
      expect(await save.isVisible()).toBe(false);
      await at("file-record").setInputFiles(saved);
      await page.waitForFunction(() => !(document.getElementById("documents") as HTMLFieldSetElement).disabled);
      expect(await at("entry").isVisible()).toBe(false);
      await at("run").click();
      expect(JSON.parse((await at("raw").textContent())!)).toEqual(calculate(pu
        ? ["index-window", recipe, "100", "110", "0.01", "0.01", saved] : ["weighed", recipe, saved]).json);
      expect(failures).toEqual([]);
    } finally {
      await browser.close();
    }
  }, 120_000);
}
