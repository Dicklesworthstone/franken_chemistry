import { expect, test } from "bun:test";
import { onSite } from "./site";
import gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import score from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-score.json";
import tilt from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-score.json";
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
          const detail = section.locator(".rn-basis:not(.rn-tilt)");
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
          const fresh = section.locator(".rn-tilt");
          await fresh.locator("summary").focus();
          await p.keyboard.press("Enter");
          const methods = ["dz_K","pooled_K","polar_K","radial_K"] as const;
          expect(await fresh.locator("tbody td").allInnerTexts()).toEqual(
            methods.flatMap(key => tilt.radii.map(r => format(r.methods[key].mae_K))));
          expect(await fresh.locator("strong").allInnerTexts()).toEqual(
            [tilt.passed, tilt.radial_passed].map(pass => pass ? "passed" : "missed"));
          expect(await fresh.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBeTrue();
          await fresh.locator("summary").click();
          const radios = section.getByRole("radio");
          await radios.first().focus();
          // Focusing an unselected button does not select it.
          await p.keyboard.press("Space");
          for (const [i, r] of gas.rows.entries()) {
            if (i) await p.keyboard.press("ArrowRight");
            // Capture the selected radio, plotted values and layout in a single browser frame.
            const view = await section.locator(".rn-view:visible").evaluate(active => {
              const area = active.closest("section")!;
              return {
                checked: Array.from(area.querySelectorAll<HTMLInputElement>('input[type="radio"]'), r => r.checked),
                id: active.id,
                title: active.querySelector("h3")?.innerText,
                shifts: Array.from(active.querySelectorAll(".rn-shift"), bar => ({
                  shown: bar.querySelector("b")!.innerText,
                  percent: parseFloat(bar.querySelector("i")!.style.width),
                })),
                fits: area.scrollWidth <= area.clientWidth + 1 &&
                  area.getBoundingClientRect().right <= innerWidth &&
                  Array.from(area.querySelectorAll("label")).every(l => l.offsetWidth > 40),
              };
            });
            expect(view.checked).toEqual(gas.rows.map((_, j) => j === i));
            expect(view.id).toBe("h2-shifts-" + r.T_K);
            expect(view.title).toContain(r.T_K + " K");
            expect(view.shifts.length).toBe(2);
            for (const [j, key] of (["native_fit", "native_post"] as const).entries()) {
              const { shown, percent } = view.shifts[j]!;
              const { mean, SE } = r.contrasts[key].quantum;
              const precision = j ? 5 : 6;
              expect(shown).toBe(mean.toFixed(precision) + " ± " + SE.toFixed(precision));
              expect(Number(shown.split(" ± ")[1])).toBeGreaterThan(0);
              expect(percent).toBeCloseTo(-80 * mean, 3);
            }
            expect(view.fits).toBeTrue();
          }
        }
      }
    } finally {
      await plain.close();
    }
  });
}, 30000);
