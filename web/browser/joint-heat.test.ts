import { describe, expect, test } from "bun:test";
import { join } from "node:path";
import type { JointHeat } from "../src/joint-heat";
import { sharedSite } from "./site";

const path = "/research/measurements/#joint-heat";
const fw = join(import.meta.dir, "../../docs/delivery/FW-82");

describe("two targets on a single pair of contacts", () => {
  const visit = sharedSite();

  test("the original heat balance is legible without a script", () => visit(async page => {
    await page.goto(path);
    const area = page.locator("#joint-heat");
    expect(await area.locator("[data-heat-controls]").isVisible()).toBeFalse();
    expect(await area.locator("[data-heat-error]").isVisible()).toBeFalse();
    expect(await area.locator("[data-heat-static]").innerText()).toContain("exact balance");
    expect(await area.locator("[data-heat-pair]").innerText()).toBe("100 face\u00a0· 0 melting J/m²");
    await area.locator("summary").click();
    expect(await area.locator("[data-heat-cell]").allTextContents()).toEqual(
      ["100", "200", "60", "180", "20", "0", "20", "20", "0", "0"]);
  }, false), 45_000);

  test("the 3 and 5 ticks stay separate on phone screens", () => visit(async page => {
    await page.goto(path);
    const axis = page.locator("#joint-heat svg");
    await page.evaluate(() => document.fonts.ready);
    for (const width of [320, 375, 480]) {
      await page.setViewportSize({ width, height: 780 });
      const ticks = await axis.locator("text").evaluateAll(nodes => Object.fromEntries(nodes.map(t => {
        const { top, bottom } = t.getBoundingClientRect();
        return [t.textContent, { top, bottom }];
      })));
      const { 5: peak, 3: target, 0: zero } = ticks;
      if (!peak || !target || !zero) throw Error("Missing heat axis tick");
      expect(peak.bottom, String(width)).toBeLessThanOrEqual(target.top);
      expect(target.bottom, String(width)).toBeLessThanOrEqual(zero.top);
    }
  }), 45_000);

  test("the first fit, both neighbours and a looser fit work offline by keyboard", () => visit(async page => {
    await page.setViewportSize({ width: 320, height: 780 });
    await page.goto(path);
    const section = page.locator("#joint-heat");
    const limit = section.locator("#heat-limit");
    await limit.waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.context().setOffline(true);
    await section.locator('[data-heat-t="149"]').click();
    expect(await section.locator("[data-heat-reason]").innerText()).toContain("short by 0.02");
    await limit.press("ArrowRight");
    expect(await limit.getAttribute("aria-valuetext")).toBe("1.50 J/m²");
    expect(await section.locator("[data-heat-outcome]").innerText()).toContain("Just one pair");
    expect(await section.locator("[data-heat-marker]").getAttribute("cx")).toBe("292");
    expect(await section.locator("#heat-summary").textContent()).toContain("103 at the face and 3 from melting");
    expect(await section.locator('[aria-pressed="true"]').innerText()).toBe("1.50");
    await limit.press("ArrowRight");
    expect(await section.locator("[data-heat-pair]").innerText()).toContain("103.02 face · 3.02 melting");
    expect(await section.locator('[aria-pressed="true"]').count()).toBe(0);
    await limit.press("End");
    expect(await section.locator("[data-heat-outcome]").innerText()).toContain("Some pairs");
    await section.locator("summary").click();
    expect(await section.locator("[data-heat-cell]").allTextContents()).toEqual(
      ["104", "208", "62", "186", "20", "0", "20", "24", "2", "−2"]);
    expect(await section.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBeTrue();
    await limit.press("Home");
    expect(await section.locator("[data-heat-outcome]").innerText()).toContain("No pair");
    expect(await section.locator("[data-heat-shape]").getAttribute("points")).toBe("52.000,91.000 352.000,201.000");
  }), 90_000);

  test("the published selection matches the original paired reader", () => visit(async page => {
    await page.goto(path);
    const section = page.locator("#joint-heat");
    await section.locator('[data-heat-t="150"]').click();
    const href = await section.locator("a[download]").getAttribute("href");
    expect(href).toBe("/research/measurements/results.json");
    const result = await page.request.get(href!);
    expect(result.ok()).toBeTrue();
    const data = (await result.json()).heat as JointHeat;
    expect(data).toEqual(JSON.parse((await section.getAttribute("data-heat"))!));
    expect(data.rows.length).toBe(201);
    const command = await section.locator("[data-heat-command]").textContent();
    expect(command).toBe("python3 -IB contact_balance.py gain-plate.json gain-balance.json --tolerance 1.50 --min-gains 103 3 --json");
    const run = Bun.spawnSync(["python3", "-IB", "contact_balance.py", "gain-plate.json", "gain-balance.json",
      "--tolerance", "1.50", "--min-gains", "103", "3", "--json"], { cwd: fw, timeout: 20_000 });
    expect(run.exitCode).toBe(0);
    const answer = JSON.parse(run.stdout.toString());
    expect(answer.paired_gains.best_pair_J_m2).toEqual(["103", "3"]);
    expect(answer.paired_gains.minimum_margin_J_m2[1]).toBe("0");
    expect(answer.paired_gains.compatible).toBeTrue();
    expect(answer.paired_gains.status).toBe(data.rows[150]!.status);
    expect(answer.product_verdict).toBe("Indeterminate");
    expect(answer.grants).toEqual([]);
  }), 60_000);

  test("changed polygon data leaves the fixed illustration and other exercises intact", () => visit(async page => {
    await page.route("**/research/measurements/", async route => {
      const response = await route.fetch();
      const html = await response.text();
      await route.fulfill({ response, body: html.replace("[[95000,5000],[105000,-5000]]", "[[95000,5001],[105000,-5000]]") });
    });
    await page.goto(path);
    const section = page.locator("#joint-heat");
    await section.locator("[data-heat-error]").waitFor();
    expect(await section.locator("[data-heat-controls]").isVisible()).toBeFalse();
    expect(await section.locator("[data-heat-static]").isVisible()).toBeTrue();
    expect(await section.locator("[data-heat-pair]").innerText()).toBe("100 face\u00a0· 0 melting J/m²");
    await page.locator("#pull-distance").waitFor();
    expect(await page.locator("#wet-reading").isVisible()).toBeTrue();
  }), 60_000);
});
