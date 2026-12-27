import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { sharedSite } from "./site";

const path = "/research/measurements/#wet-plate";
const reader = join(import.meta.dir, "../../docs/delivery/FW-82/breathe.py");

describe("paired wet-plate example", () => {
  const visit = sharedSite();

  test("the original pair and units survive without JavaScript", () => visit(async page => {
    await page.goto(path);
    const root = page.locator("#wet-plate");
    expect(await root.locator("[data-range]").allTextContents()).toEqual(["10", "30"]);
    expect(await root.locator("[data-result]").allTextContents()).toEqual(["Below limit", "Above limit"]);
    expect(await root.locator("[data-wet-delta]").innerText()).toBe("20");
    expect(await root.locator("[data-direction]").innerText()).toContain("higher");
    expect(await root.locator("table").innerText()).toContain("75%");
    expect(await root.locator("[data-edit-plate]:visible").count()).toBe(0);
    expect(await root.locator("[data-plate-error]").isVisible()).toBeFalse();
  }, false), 45_000);

  test("keyboard and presets move both traces, the cap and the paired change offline", () => visit(async page => {
    await page.setViewportSize({ width: 320, height: 720 });
    await page.goto(path);
    await page.evaluate(() => document.fonts.ready);
    await page.context().setOffline(true);
    const root = page.locator("#wet-plate");
    const press = (name: string) => root.getByRole("button", { name, exact: true }).click();
    const ranges = () => root.locator("[data-range]").allTextContents();
    const difference = () => root.locator("[data-wet-delta]").innerText();
    const note = root.locator("[data-note]");
    const q = root.locator("#wet-reading");
    const limit = root.locator("#wet-limit");
    const wide = root.locator("#wet-uncertain");
    const active = () => root.locator('[data-wet][aria-pressed="true"]').allTextContents();
    expect(await active()).toEqual(["Original"]);
    await q.focus();
    await q.press("ArrowRight");
    expect(await root.locator('[data-value="reading"]').innerText()).toBe("26");
    expect(await active()).toEqual([]);
    await q.press("Home");
    await wide.press("Space");
    await limit.press("End");
    expect(await ranges()).toEqual(["0 to 12.5", "25 to 50"]);
    expect(await root.locator("[data-result]").last().innerText()).toBe("Touches or crosses limit");
    await q.press("End");
    expect(await root.locator("[data-evaporation]").innerText()).toBe("64 to 96");
    expect(await note.innerText()).toContain("too low");
    await limit.press("Home");
    for (const el of await root.locator(".rn-wet-limit").all()) {
      expect(await el.getAttribute("x1")).toBe("0");
      expect(await el.getAttribute("x2")).toBe("0");
    }
    await press("Overlap");
    expect(await active()).toEqual(["Overlap"]);
    expect(await ranges()).toEqual(["0 to 12.5", "4.16 to 18.75"]);
    expect(await root.locator(".rn-wet-line").last().getAttribute("x2")).toBe("187.5");
    expect(await difference()).toBe("4.16 to 6.25");
    expect(await note.innerText()).toContain("overlap");
    await press("Reverse");
    expect(await difference()).toBe("-5.77 to -3.84");
    expect(await root.locator("[data-direction]").innerText()).toContain("lower");
    await press("Tie");
    expect(await difference()).toBe("0");
    expect(await ranges()).toEqual(["0 to 12.5", "0 to 12.5"]);
    await wide.uncheck();
    expect(await ranges()).toEqual(["10", "10"]);
    await root.getByText("Replay these readings").click();
    await root.getByText("How the two readings are linked").click();
    expect(await root.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBeTrue();
    expect(await root.locator(".rn-wet-controls").evaluate(el => el.scrollWidth <= el.clientWidth)).toBeTrue();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBeTrue();
    await press("Original");
    expect(await limit.inputValue()).toBe("20");
    expect(await q.inputValue()).toBe("25");
    expect(await wide.isChecked()).toBeFalse();
    expect(await ranges()).toEqual(["10", "30"]);
  }), 60_000);

  test("save the edited trial offline and replay the same pressure, limits and response", () => visit(async page => {
    await page.goto(path);
    await page.context().setOffline(true);
    const root = page.locator("#wet-plate");
    await root.getByRole("button", { name: "Overlap" }).click();
    await root.locator("#wet-limit").press("ArrowLeft");
    await root.getByText("Replay these readings").click();
    expect(await root.locator("[data-replay]").textContent())
      .toBe("python3 -IB docs/delivery/FW-82/breathe.py foam-plate.json --limits 19 306 500 0.7");
    const [file] = await Promise.all([page.waitForEvent("download"), root.locator("[data-save-plate]").click()]);
    expect(file.suggestedFilename()).toBe("foam-plate.json");
    const raw = await Bun.file(await file.path()).text();
    const doc = JSON.parse(raw);
    expect(doc.plate.wet_drop_Pa).toEqual(["1000", "1000"]);
    expect(doc.plate.wet_gain).toEqual(["0.8", "1.2"]);
    expect(doc.candidate.wet_W_m2).toEqual(["40", "40"]);
    const run = Bun.spawnSync(["python3", "-IB", "-Werror", reader, "-", "--limits", "19", "306", "500", "0.7", "--json"],
      { stdin: Buffer.from(raw), timeout: 20_000 });
    expect(run.exitCode).toBe(0);
    const answer = JSON.parse(run.stdout.toString());
    expect(answer.input_sha256).toBe(createHash("sha256").update(raw).digest("hex"));
    expect(answer.product_verdict).toBe("Indeterminate");
    expect(answer.grants).toEqual([]);
    expect(answer.samples.candidate.limits.R_et_m2_Pa_W.status).toBe("inside");
    expect(answer.samples.reference.limits.front_J_m2.status).toBe("outside");
    expect(answer.candidate_minus_reference.R_et_m2_Pa_W).toEqual(["25/6", "25/4"]);
    expect(answer.candidate_minus_reference.front_J_m2).toEqual(["130", "130"]);
    expect(answer.candidate_minus_reference.remelt_ratio).toEqual(["-3/20", "-3/20"]);
  }), 60_000);

  test("malformed case data leaves a labelled static example and the thermometer working", () => visit(async page => {
    await page.route("**/research/measurements/", async route => {
      const response = await route.fetch();
      await route.fulfill({ response, body: (await response.text()).replace(/data-plate="[^"]*"/, 'data-plate="{"') });
    });
    await page.goto(path);
    const root = page.locator("#wet-plate");
    expect(await root.locator("[data-plate-error]").isVisible()).toBeTrue();
    expect(await root.locator("[data-edit-plate]:visible").count()).toBe(0);
    expect(await root.locator("[data-range]").allTextContents()).toEqual(["10", "30"]);
    await page.selectOption("#probe-case", "39");
    expect(await page.locator("#probe-case").inputValue()).toBe("39");
  }), 45_000);
});
