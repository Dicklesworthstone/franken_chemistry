import { expect, test } from "bun:test";
import { onSite } from "./site";
import gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import score from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-score.json";
import { hydrogenData } from "../src/hydrogen";

test("hydrogen changes, paired errors and bar lengths agree at all six temperatures without scripting", async () => {
  await onSite(async page => {
    await page.goto("/research/#hydrogen");
    const file = page.locator('a[download][href="/research/hydrogen.json"]');
    expect(await file.isVisible()).toBeTrue();
    const response = await page.request.get((await file.getAttribute("href"))!);
    expect(await response.json()).toEqual(hydrogenData);
    const plain = await page.context().browser()!.newPage({ javaScriptEnabled: false });
    try {
      await plain.goto(page.url());
      for (const p of [plain, page]) {
        for (const width of [320, 390, 1200]) {
          await p.setViewportSize({ width, height: 900 });
          const section = p.locator("#hydrogen");
          const detail = section.locator(".rn-basis");
          const toggle = detail.locator("summary");
          expect(await toggle.innerText()).toContain(score.comparison.hits + " of 15");
          await toggle.focus();
          await p.keyboard.press("Enter");
          const misses = score.comparison.rows.filter(row => !row.hit);
          const format = (x: number) => x.toFixed(5).replace("-", "−");
          expect(await detail.locator("tbody tr").evaluateAll(trs =>
            trs.map(tr => Array.from(tr.querySelectorAll("th,td"), cell => cell.textContent))
          )).toEqual(misses.map(row => [row.r_A.toFixed(2), format(row.forecast_K), format(row.actual_K), format(row.bound_K)]));
          expect(await detail.innerText()).toContain(format(score.comparison.well_actual_K));
          expect(await detail.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBeTrue();
          await toggle.click();
          const radios = section.getByRole("radio");
          await radios.first().focus();
          // Focusing an unselected button does not select it.
          await p.keyboard.press("Space");
          for (const [i, r] of gas.rows.entries()) {
            if (i) await p.keyboard.press("ArrowRight");
            const active = section.locator(".rn-view:visible");
            expect(await radios.nth(i).isChecked()).toBeTrue();
            expect(await active.getAttribute("id")).toBe("h2-shifts-" + r.T_K);
            expect(await active.locator("h3").innerText()).toContain(r.T_K + " K");
            for (const [j, key] of (["native_fit", "native_post"] as const).entries()) {
              const shift = active.locator(".rn-shift").nth(j);
              const { mean, SE } = r.contrasts[key].quantum;
              const precision = j ? 5 : 6;
              const shown = await shift.locator("b").innerText();
              expect(shown).toBe(mean.toFixed(precision) + " ± " + SE.toFixed(precision));
              expect(Number(shown.split(" ± ")[1])).toBeGreaterThan(0);
              const percent = await shift.locator("i").evaluate(el => parseFloat(el.style.width));
              expect(percent).toBeCloseTo(-80 * mean, 3);
            }
            expect(await section.evaluate(el => el.scrollWidth <= el.clientWidth + 1 &&
              el.getBoundingClientRect().right <= innerWidth &&
              Array.from(el.querySelectorAll("label")).every(l => l.offsetWidth > 40))).toBeTrue();
          }
        }
      }
    } finally {
      await plain.close();
    }
  });
}, 30000);
