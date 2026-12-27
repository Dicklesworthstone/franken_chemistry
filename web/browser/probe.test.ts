import { describe, expect, test } from "bun:test";
import { join } from "node:path";
import { frac } from "../src/figures/shared";
import type { ProbeResult } from "../src/probe-fit";
import { sharedSite } from "./site";

const path = "/research/measurements/";
const run = join(import.meta.dir, "../../docs/delivery/BD-554/probe_replay.py");

describe("paired thermometer readings", () => {
  const visit = sharedSite();

  test("the static example remains readable without scripting", () => visit(async page => {
    await page.goto(path);
    expect(await page.locator("#probe-plan [data-current]").first().textContent()).toBe("39");
    expect(await page.locator("#probe-case option").count()).toBe(132);
    expect(await page.locator("[data-stage]").first().isVisible()).toBeTrue();
    expect(await page.locator("[data-band]").first().isVisible()).toBeTrue();
    expect(await page.locator("#probe-reader").isVisible()).toBeFalse();
    expect(await page.locator("[data-heat-panel]").isVisible()).toBeFalse();
    expect(await page.getByText("Try paired temperatures").isVisible()).toBeFalse();
  }, false), 30_000);

  test("load a case deliberately, add pairs and check intermediate resistances offline", () => visit(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(path);
    await page.context().setOffline(true);
    await page.getByText("Try paired temperatures").click();
    const live = page.locator("#probe-reader");
    const set = (i: number) => live.locator(`[data-schedule="${i}"]`).click();
    const limits = (model: string, method = "between") => live.locator(`[data-error="${model}"] [data-model-fit="${method}"]`);
    const label = live.locator("[data-reading-source]");
    expect(await live.locator(".rn-sample").count()).toBe(8);
    expect(await live.locator("input:checked").count()).toBe(3);
    expect(await live.locator("input:disabled").count()).toBe(10);
    expect(await limits("stable", "points").innerText()).toContain("Layered wins");
    expect(await limits("stable").innerText()).toContain("−6.10 to 21.69");
    await live.locator("[data-error=stable] summary").click();
    expect(await live.locator("[data-error=stable] [data-witness]").innerText()).toContain("between cases");
    await set(2);
    expect(await live.locator("input:checked").count()).toBe(8);
    expect(await limits("stable").innerText()).toContain("Undecided");
    await set(0);
    await page.selectOption("#probe-case", "48");
    expect(await label.innerText()).toMatch(/case 39/i);
    expect(await live.locator("[data-load]").innerText()).toBe("Load case 48");
    await live.locator("[data-load]").click();
    expect(await label.innerText()).toMatch(/case 48/i);
    expect(await limits("free").innerText()).toContain("Undecided");
    await set(1);
    expect(await limits("free").innerText()).toContain("Layered wins");
    await page.selectOption("#probe-case", "97");
    await live.locator("[data-load]").click();
    expect(await limits("stable").innerText()).toContain("No gain");
    const row = live.locator(".rn-sample").first();
    await row.getByRole("checkbox").press("Space");
    expect(await label.innerText()).toMatch(/4 pairs/i);
    expect(await row.getByRole("textbox").first().isDisabled()).toBeTrue();
    await live.locator("[data-clear]").click();
    expect(await live.locator("[data-probe-results]").isVisible()).toBeFalse();
    expect(await live.locator("[data-probe-message]").innerText()).toContain("positive temperature");
    await live.locator("[data-load]").click();
    expect(await live.locator("[data-probe-results]").isVisible()).toBeTrue();
  }), 60_000);

  test("the offline download replays through the Python reader after editing a temperature", () => visit(async page => {
    await page.goto(path + "#probe-reader");
    await page.context().setOffline(true);
    const live = page.locator("#probe-reader");
    const entry = live.getByRole("textbox", { name: "Contact 1 · probe at 60 s, layered in K" });
    const status = live.locator("[data-probe-message]");
    const results = live.locator("[data-probe-results]");
    await entry.fill("302,448");
    expect(await status.innerText()).toContain("positive temperature");
    expect(await results.isVisible()).toBeFalse();
    await entry.fill("210");
    expect(await status.innerText()).toContain("no shared fit on the 24 or 48 cell grid");
    expect(await results.locator("[data-restricted]:visible").count()).toBe(0);
    expect(await results.locator(".rn-fit > [data-model-fit] [data-limits]").allTextContents())
      .toEqual(Array(4).fill("FCHEM-RUNG-OUT-OF-DOMAIN"));
    await entry.fill("302.4483");
    expect(await live.locator("[data-reading-source]").innerText()).toMatch(/entered readings/i);
    const download = async (selector: string, name: string) => {
      const [file] = await Promise.all([page.waitForEvent("download"), live.locator(selector).click()]);
      expect(file.suggestedFilename()).toBe(name);
      return Bun.file(await file.path()).text();
    };
    const raw = await download("[data-save-readings]", "probe-readings.json");
    const comparison: ProbeResult = JSON.parse(await download("[data-save-probe]", "probe-comparison.json"));
    expect(comparison.readings).toEqual(JSON.parse(raw));
    expect(comparison.readings.source).toContain("unverified");
    expect(comparison.readings.samples).toHaveLength(3);
    expect(comparison.readings.samples[0]!.candidate_K).toBe(302.4483);
    expect([comparison.colour, comparison.admitted, comparison.grants]).toEqual(["Estimated", false, []]);
    const replay = Bun.spawnSync(["python3", "-IB", "-Werror", run, "--readings", "-", "--offset-K", ".008", "--between", "--both"],
      { stdin: Buffer.from(raw), timeout: 30_000 });
    expect(replay.exitCode).toBe(0);
    const reference = JSON.parse(replay.stdout.toString());
    expect(reference.readings).toEqual(comparison.readings);
    for (const [answer, points, between] of [
      [comparison.free, reference.fixed_sensors.free_error, reference.between_free_error],
      [comparison.stable, reference.fixed_sensors, reference.between],
    ] as const) {
      expect(answer.points.last_use).toBe(points.last_use);
      expect(answer.between.last_use).toBe(between.last_use);
      expect(frac(answer.points.min!.gain_J_m2)).toBeCloseTo(points.minimum_gain_J_m2, 11);
      expect(frac(answer.points.max!.gain_J_m2)).toBeCloseTo(points.maximum_gain_J_m2, 11);
      expect(frac(answer.between.min!.gain_J_m2)).toBeCloseTo(between.minimum.gain_J_m2, 11);
      expect(frac(answer.between.max!.gain_J_m2)).toBeCloseTo(between.maximum.gain_J_m2, 11);
    }
    // A browser may restore fields without dispatching an input event.
    await entry.evaluate(node => { (node as HTMLInputElement).value = ""; });
    await live.locator("[data-save-probe]").click();
    expect(await results.isVisible()).toBeFalse();
    await entry.evaluate(node => { (node as HTMLInputElement).value = "302.4483"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await results.isVisible()).toBeTrue();
    for (const choice of await live.getByRole("checkbox").all()) await choice.uncheck();
    expect(await results.isVisible()).toBeFalse();
    expect(await status.innerText()).toContain("Select at least one pair");
  }), 90_000);

  test("face limits distinguish the two buried joins and replay without a hidden change of article", () => visit(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(path + "#probe-reader");
    await page.context().setOffline(true);
    const live = page.locator("#probe-reader");
    const lo = live.locator("[data-face-low]"), hi = live.locator("[data-face-high]");
    const results = live.locator("[data-probe-results]");
    const row = (name: string) => live.locator(`[data-error=stable] [data-model-fit="${name}"]`);
    expect(await row("conditioned").isVisible()).toBeFalse();
    await live.getByRole("button", { name: /^Try 0\.0329–\u2060?0\.0331$/ }).click();
    expect(await row("between").innerText()).toContain("Undecided");
    expect(await row("conditioned").innerText()).toContain("Layered wins");
    expect(await row("conditioned").innerText()).toContain("0.10 to 13.27");
    await live.getByRole("button", { name: "Try 0.0335" }).click();
    expect(await row("conditioned").innerText()).toContain("Undecided");
    const joins = live.locator("[data-error=stable] [data-joins]");
    expect(await joins.innerText()).toContain("Perfect buried join · Layered wins");
    expect(await joins.innerText()).toContain("0.01 m² K/W · No gain");
    const download = async (selector: string) => {
      const [file] = await Promise.all([page.waitForEvent("download"), live.locator(selector).click()]);
      return Bun.file(await file.path()).text();
    };
    const raw = await download("[data-save-readings]");
    const comparison: ProbeResult = JSON.parse(await download("[data-save-probe]"));
    expect(comparison.readings).toEqual(JSON.parse(raw));
    expect(comparison.readings.layered_face_m2K_W).toEqual(["0.0335", "0.0335"]);
    expect(comparison.constraint?.uniform_face_m2K_W).toBe(.005);
    const replay = Bun.spawnSync(["python3", "-IB", "-Werror", run, "--readings", "-", "--offset-K", ".008", "--both"],
      { stdin: Buffer.from(raw), timeout: 30_000 });
    expect(replay.exitCode).toBe(0);
    const ref = JSON.parse(replay.stdout.toString());
    for (const [fit, target] of [
      [comparison.free.conditioned!, ref.conditioned_free_error],
      [comparison.stable.conditioned!, ref.conditioned],
    ] as const) {
      expect(fit.last_use).toBe(target.last_use);
      expect([fit.min?.gain_J_m2, fit.max?.gain_J_m2]).toEqual(target.exact_J_m2);
      expect(fit.by_interface).toHaveLength(2);
      for (const [i, group] of fit.by_interface.entries()) {
        const expected = target.by_interface[i];
        expect([group.interface_m2K_W, group.last_use, group.matches])
          .toEqual([expected.interface_m2K_W, expected.last_use, expected.matches]);
        expect([group.min?.gain_J_m2, group.max?.gain_J_m2]).toEqual(expected.exact_J_m2);
      }
    }
    await lo.fill("");
    expect(await results.isVisible()).toBeFalse();
    expect(await live.locator("[data-probe-message]").innerText()).toContain("both layered face limits");
    await lo.fill("0.04");
    expect(await results.isVisible()).toBeFalse();
    await hi.fill("0.04");
    expect(await row("conditioned").innerText()).toContain("No fit");
    expect(await results.locator("[data-restricted] [data-limits]").allTextContents())
      .toEqual(Array(2).fill("FCHEM-RUNG-OUT-OF-DOMAIN"));
    expect(await joins.innerText()).toBe("");
    await live.getByRole("button", { name: "Clear limits" }).click();
    expect(await row("conditioned").isVisible()).toBeFalse();
    expect(await row("between").innerText()).toContain("Undecided");
    await live.getByRole("button", { name: "Try 0.0335" }).click();
    await page.selectOption("#probe-case", "48");
    await live.locator("[data-load]").click();
    expect([await lo.inputValue(), await hi.inputValue()]).toEqual(["", ""]);
    expect(await row("conditioned").isVisible()).toBeFalse();
  }), 90_000);

  test("case 39 keeps its winner when neither heat amount fits, with a separate offline download", () => visit(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(path + "#probe-reader");
    // Include the page icon and fonts in the initial load, before any data entry.
    await page.waitForLoadState("networkidle");
    const attempts: string[] = [];
    page.on("request", r => { if (r.url().startsWith("http")) attempts.push(r.url()); });
    await page.context().setOffline(true);
    const live = page.locator("#probe-reader");
    const panel = live.locator("[data-heat-panel]");
    const note = panel.locator("[data-heat-status]");
    const download = async (selector: string) => {
      const [file] = await Promise.all([page.waitForEvent("download"), live.locator(selector).click()]);
      return JSON.parse(await Bun.file(await file.path()).text());
    };
    // The typesetter inserts a word joiner after the dash in this label.
    await live.getByRole("button", { name: /Try 0\.0329–\u2060?0\.0331/ }).click();
    expect(await note.isVisible()).toBeFalse();
    await panel.locator("summary").press("Enter");
    const input = panel.getByRole("textbox", { name: "Layered heat" });
    await page.keyboard.press("Tab");
    expect(await input.evaluate(n => n === document.activeElement)).toBeTrue();
    await panel.getByRole("button", { name: "Try case 39 heats" }).press("Space");
    expect(await input.inputValue()).toBe("8288.384639");
    const report = "The sign agrees. One history fits both heats.";
    for (const text of await note.locator("p").allTextContents()) expect(text).toContain(report);
    expect(await note.locator("p").count()).toBe(2);
    const fit: ProbeResult = await download("[data-save-probe]");
    expect([fit.colour, fit.admitted, fit.grants]).toEqual(["Estimated", false, []]);
    expect(fit.third_contact).toMatchObject({ face_limits_applied: true, sign: "positive",
      front_J_m2: { layered: "8288.384639", uniform: "8286.460492", separate: "0.05", common: "3" } });
    expect(fit.stable.heat_check).toMatchObject({ joint_check: "compatible", witness: { cases: [27, 39] } });
    await panel.getByRole("button", { name: "Try both +1,000" }).click();
    expect(await note.locator("strong").innerText()).toContain("1.824 to 2.025 J/m²");
    expect(await note.locator("p").allTextContents()).toEqual(["Free error", "Stable offsets"].map(label =>
      label + " · The sign agrees. No single history fits both heats. Check the meter and interfaces."));
    const changed: ProbeResult = await download("[data-save-probe]");
    expect(changed.third_contact!.difference_J_m2).toEqual(fit.third_contact!.difference_J_m2);
    expect(changed.stable.heat_check).toMatchObject({ joint_check: "incompatible", matching_segments: 0 });
    expect(changed.stable.heat_check?.witness).toBeUndefined();
    expect(changed.free.conditioned).toEqual(fit.free.conditioned);
    expect(changed.stable.conditioned).toEqual(fit.stable.conditioned);
    expect(changed.readings).toEqual(fit.readings);

    const error = panel.getByRole("textbox", { name: "Common error" });
    await error.fill("-3");
    expect(await note.innerText()).toContain("nonnegative");
    expect(await note.locator("p").count()).toBe(0);
    expect(await live.locator("[data-save-probe]").isDisabled()).toBeTrue();
    expect(await download("[data-save-readings]")).toEqual(fit.readings);
    await panel.locator("summary").press("Enter");
    expect(await live.locator("[data-probe-message]").innerText()).toContain("Complete or clear the heat fields");
    await panel.locator("summary").press("Enter");
    await error.fill("3");
    expect(await error.evaluate(n => n === document.activeElement)).toBeTrue();
    await live.locator("[data-heat-clear]").click();
    expect(await live.locator("[data-save-probe]").isEnabled()).toBeTrue();
    const early = await download("[data-save-probe]");
    expect(early.third_contact).toBeUndefined();
    expect(early.stable.heat_check).toBeUndefined();
    expect(early.readings).toEqual(fit.readings);
    await panel.locator("[data-heat-example='0']").click();
    await live.locator("[data-face-example='']").click();
    expect(await note.innerText()).toContain("The forecast leaves the sign open.");
    await page.selectOption("#probe-case", "48");
    await live.locator("[data-load]").click();
    expect(await panel.locator("input").evaluateAll(nodes => nodes.map(n => (n as HTMLInputElement).value)))
      .toEqual(["", "", "", ""]);
    expect(attempts).toEqual([]);
  }), 45_000);

  test("all digits and results fit the narrow layout", () => visit(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(path + "#probe-answer");
    const live = page.locator("#probe-reader");
    await live.locator("[data-probe-results]").waitFor();
    await live.getByRole("button", { name: "Try 0.0335" }).click();
    await live.locator("[data-heat-panel] summary").click();
    await live.locator("[data-heat-example='1000']").click();
    await page.evaluate(() => document.fonts.ready);
    for (const width of [320, 375, 540, 800, 1080, 1350]) {
      await page.setViewportSize({ width, height: 860 });
      expect(await live.evaluate(e => e.scrollWidth <= e.clientWidth && e.getBoundingClientRect().right <= innerWidth)).toBeTrue();
      expect(await live.locator("input[type=text]").evaluateAll(nodes =>
        nodes.filter(n => n.scrollWidth > n.clientWidth + 1).map(n => n.getAttribute("aria-label")))).toEqual([]);
    }
    await page.setViewportSize({ width: 320, height: 760 });
    await live.getByText("Back to readings").click();
    await live.getByText("Jump to the estimate").click();
    expect(page.url()).toEndWith("#probe-answer");
    const title = (await live.locator("h3").boundingBox())!;
    expect(title.y).toBeGreaterThan(55);
    expect(title.y).toBeLessThan(300);
  }), 45_000);
});
