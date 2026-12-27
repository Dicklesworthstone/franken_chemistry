import { describe, expect, test } from "bun:test";
import { sharedSite } from "./site";
import study from "../../docs/delivery/BD-554/origin/diagnostics/rounding.json";

describe("one reservoir moves both nitrogen curves with reported uncertainty", () => {
  const visit = sharedSite();

  test("the download and the initial figure work without scripting", () => visit(async page => {
    await page.goto("/research/#nitrogen");
    const figure = page.locator(".rn-phase");
    const slider = figure.getByRole("slider");
    await slider.waitFor();
    const file = page.locator('a[download][href="/research/nitrogen.json"]');
    expect(await file.count()).toBe(1);
    expect(await (await page.request.get((await file.getAttribute("href"))!)).json()).toEqual(study);
    const plain = await page.context().browser()!.newPage({ javaScriptEnabled: false, viewport: { width: 320, height: 900 } });
    try {
      await plain.goto(page.url());
      const example = plain.locator(".rn-phase");
      expect(await example.locator("input").isVisible()).toBeFalse();
      expect(await example.locator("svg").isVisible()).toBeTrue();
      expect(await example.locator("output").innerText()).toBe(await figure.locator("output").innerText());
      expect(await example.locator("[data-phase-value]").textContent()).toBe("700");
      expect(await plain.locator('a[download][href="/research/nitrogen.json"]').isVisible()).toBeTrue();
    } finally {
      await plain.close();
    }
  }), 30_000);

  for (const width of [320, 390, 1200]) {
    test(`the slider preserves both curves and paired errors at ${width}px`, () => visit(async page => {
      await page.goto("/research/#nitrogen");
      const figure = page.locator(".rn-phase");
      const slider = figure.getByRole("slider");
      await slider.waitFor();
      const pct = (p: number) => (100 * p).toFixed(1);
      await page.setViewportSize({ width, height: 900 });
      await slider.press("Home");
      for (const i of study.activity_A3_inv.keys()) {
        if (i) await slider.press("ArrowRight");
        const values = await figure.locator("output b").allTextContents();
        expect(values).toEqual([
          ...study.boxes.map(b => pct(b.liquid[i]!) + " ± " + pct(b.se.liquid[i]!) + "%"),
          pct(study.large_minus_small[i]!) + " ± " + pct(study.difference_se[i]!) + " percentage points",
        ]);
        expect(await figure.locator("[data-phase-value]").textContent()).toBe(String(693+i));
        const g = figure.locator("[data-phase-mark]");
        expect(await g.getAttribute("transform")).toBe(`translate(${56+15*i} 0)`);
        const [small, large] = study.boxes.map(b => (244-224*b.liquid[i]!).toFixed(3));
        expect(await g.locator("circle").getAttribute("cy")).toBe(small!);
        expect(await g.locator("rect").getAttribute("transform")).toBe(`translate(0 ${large!})`);
      }
      expect(await figure.evaluate(el => el.scrollWidth <= el.clientWidth && el.getBoundingClientRect().right <= innerWidth)).toBeTrue();
    }), 30_000);
  }
});
