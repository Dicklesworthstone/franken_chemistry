import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright-core";
import { batchPage } from "../src/batch";
import { calculate } from "../src/calculate";
import { exampleDuty } from "../src/heat-duty";

test("the actual pad sets the duty bounds and only a current thermal result can be saved", async () => {
  const html = await batchPage();
  const recipe = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
  const record = resolve(import.meta.dir, "../examples/paired-melt.toml");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ offline: true, reducedMotion: "reduce", acceptDownloads: true });
    const url = "http://127.0.0.1/heat-duty.html";
    const errors: string[] = [];
    page.on("pageerror", e => errors.push(e.message));
    page.on("request", r => { if (r.url() !== url) errors.push(r.url().slice(0, 60)); });
    await page.route(url, route => route.fulfill({ contentType: "text/html", body: html }));
    const at = (s: string) => page.locator(s);
    const title = at("#duty-title");
    const rate = at('[name="d6"]');
    const read = async () => JSON.parse((await at("#duty-raw").textContent())!);
    const compare = async (args: string[]) => {
      const cli = calculate(["heat-duty", recipe, record, ...args]);
      expect(cli.status).toBe(0);
      const saved = page.waitForEvent("download");
      await at("#duty-save").click();
      const result = await saved;
      expect(result.suggestedFilename()).toBe("heat-duty.json");
      expect(readFileSync(await result.path(), "utf8")).toBe(cli.line + "\n");
    };
    const cleared = async () => {
      expect(await title.textContent()).toBe("");
      expect(await at("#duty-raw").textContent()).toBe("");
      expect(await at("#duty-save").isVisible()).toBe(false);
      expect(await at("#duty-save").isDisabled()).toBe(true);
    };
    await page.goto(url);
    await at("#jump-duty").click();
    expect(await title.innerText()).toBe("Duty ruled out");
    expect(await at("#duty-chart strong").allTextContents()).toEqual(["1,800 s", "≤ 2,083.97 s", "≤ 1,365.42 s"]);
    expect((await read()).limits).toEqual(["conduction"]);
    expect((await read()).product_verdict).toBe("Indeterminate");
    await compare(exampleDuty);
    for (const width of [1280, 820, 520, 375, 320]) {
      await page.setViewportSize({ width, height: 940 });
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    }
    const specificHeat = at('[name="d2"]');
    await specificHeat.fill("1.62");
    await cleared();
    await specificHeat.press("Enter");
    const problem = await at("#duty-state").innerText();
    for (const part of ["FCHEM-IO-BRIDGE", "1.62 J/(g·K)", "1620 J/(kg·K)"]) expect(problem).toContain(part);
    expect(await specificHeat.inputValue()).toBe("1.62");
    await cleared();
    await specificHeat.fill("50");
    await at("#duty-submit").click();
    expect((await read()).positive_drive.sensible_upper_J_m2).toBe("1701");
    await compare(exampleDuty.map((v, i) => i === 2 ? "50" : v));
    // Restoring a control need not fire an input event. Save must still check the displayed values.
    await specificHeat.evaluate(el => { (el as HTMLInputElement).value = "1.62"; });
    await at("#duty-save").click();
    await cleared();
    await at("[data-duty=thin]").click();
    expect((await read()).limits).toEqual(["storage", "conduction"]);
    await at("[data-duty=curve]").click();
    expect(await title.innerText()).toBe("Still unresolved");
    expect(await at("#duty-detail").innerText()).toContain("opposite answers");
    expect((await read()).opposing_curves.delayed.verdict).toBe("Excluded");
    await compare(["0.324", "10", "1620", "0.039", "0.03", "12", "6", "1800"]);
    await at("[data-duty=middle]").click();
    expect((await read()).opposing_curves).toBeNull();
    expect(await title.innerText()).toBe("Still unresolved");
    await at("#duty-try").click();
    expect(await title.innerText()).toBe("Sufficient in this model");
    expect(await at("#duty-try").isVisible()).toBe(false);
    expect(Number(await rate.inputValue())).toBeLessThan(35);
    expect((await read()).product_verdict).toBe("Indeterminate");
    expect(await at("#ratio").innerText()).toBe("50%");
    await rate.fill("nan");
    await cleared();
    await rate.press("Enter");
    expect(await at("#duty-state").innerText()).toContain("FCHEM-IO-BRIDGE");
    await cleared();
    await at("[data-duty=base]").click();
    const old = await read();
    await at("[data-case=larger]").click();
    expect(await at("#ratio").innerText()).toBe("150%");
    const other = await read();
    expect(other.duration_upper_s).toBe(old.duration_upper_s);
    expect(other.article.weighing_record_blake3).not.toBe(old.article.weighing_record_blake3);
    await at("[data-case=different]").click();
    await cleared();
    expect(await at("#jump-duty").isVisible()).toBe(false);
    await at("[data-case=example]").click();
    await at("#edit").click();
    const original = readFileSync(record, "utf8");
    await at("#record").fill(original.replace('indicated_g = "162"', 'indicated_g = "161"'));
    await cleared();
    await at("#run").click();
    expect((await read()).article.mass.lo).toBe("161");
    expect((await read()).duration_upper_s).not.toBe(old.duration_upper_s);
    // Splitting 15 g into 10 + 5 yields a legitimate first-slot weighing but no whole-pad heat ceiling.
    const source = readFileSync(recipe, "utf8");
    const slot = source.split("\n").find(l => l.includes('name = "mpcm"'))!;
    await at("#recipe").fill(source.replace(slot, slot.replace('"15"', '"10"') + "\n" +
      slot.replace('"mpcm"', '"more"').replace('"15"', '"5"')));
    const split = "fchem:formulation:876686d68648a15fa37db623b27293b1528523b8b6a3bf56fd6f6d93fea8f4bc";
    await at("#record").fill(original.replace(/fchem:formulation:[0-9a-f]{64}/, split)
      .replace('mpcm = "15"', 'mpcm = "10"\nmore = "5"'));
    await at("#run").click();
    expect(await at("#ratio").innerText()).toBe("50%");
    expect(await at("#copy").isVisible()).toBe(true);
    expect(await at("#duty-state").innerText()).toContain("one PCM capsule slot");
    await cleared();
    await at("[data-case=example]").click();
    expect(await title.innerText()).toBe("Duty ruled out");
    await at("#file-record").setInputFiles({ name: "broken.toml", mimeType: "text/plain", buffer: Buffer.from([0xf0]) });
    await page.waitForFunction(() => !(document.getElementById("documents") as HTMLFieldSetElement).disabled);
    await cleared();
    expect(await at("#duty").isVisible()).toBe(false);
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
  }
}, 120_000);
