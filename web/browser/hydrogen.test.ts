import { expect, test } from "bun:test";
import { onSite } from "./site";
import gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import score from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-score.json";
import tilt from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-score.json";
import energies from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-score.json";
import bands from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-gas.json";
import sensitivity from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-noise.json";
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
          const detail = section.locator("#h2-original-test");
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
          const exterior = section.locator(".rn-exterior");
          const edgeToggle = exterior.locator("summary");
          await edgeToggle.focus();
          await p.keyboard.press("Enter");
          const tables = exterior.locator("table");
          const count = energies.radii.reduce((n, r) => n + r.count, 0);
          expect(await tables.nth(0).locator("caption").innerText()).toBe("Mean absolute error for " + count + " energy predictions");
          expect(await exterior.innerText()).toContain((bands.D_K.length * bands.radii_A.length - count) + " calculated poses");
          const comparison = await exterior.locator(".rn-carry").innerText();
          const { low, high, signed } = hydrogenData.exterior.outer_contrast;
          for (const value of [low, high, signed]) expect(comparison).toContain(value.toFixed(2));
          expect(comparison).toContain("after seeing both results");
          const mixture = await exterior.locator(".rn-angles").innerText();
          expect(mixture).toContain(hydrogenData.exterior.outer_contrast.angular_high.toFixed(3) + " K·Å⁶");
          expect(mixture).toContain("At 300 K the tail contributes more");
          expect(mixture).toContain("inner region contributes more on the larger composite");
          expect(await tables.nth(0).locator("tbody tr").evaluateAll(rows =>
            rows.map(row => Array.from(row.querySelectorAll("th,td")).map(c => c.textContent))
          )).toEqual([...energies.radii].sort((a,b)=>a.r_A-b.r_A).map(row =>
            [row.r_A.toFixed(2),String(row.count),row.mae_K.toPrecision(3),row.passed?"Pass":"Miss"]));
          expect(await tables.nth(1).locator("tbody tr").evaluateAll(rows =>
            rows.map(row => Array.from(row.querySelectorAll("th,td")).map(c => c.textContent))
          )).toEqual(bands.rows.map(({ T_K,native }) => {
            const {inner,outer,covered} = native.scaled.bands;
            return [String(T_K),...[inner,outer,covered].map(x => format(x.signed)+(x.sign==="unresolved"?" ?":""))];
          }));
          expect(await exterior.locator("strong").allInnerTexts()).toEqual(
            [energies.passed,bands.ordering_passed].map(pass=>pass?"passed":"missed"));
          const failed = energies.radii.filter(r => !r.tests.mean);
          const notes = await exterior.locator(".rn-mean-miss").allInnerTexts();
          expect(notes.length).toBe(failed.length);
          for (const [i, row] of failed.entries()) {
            expect(notes[i]!).toContain(row.r_A.toFixed(2)+" Å");
            expect(notes[i]!).toContain(Math.abs(row.scaled_mean_error_K_A6).toFixed(2)+" K·Å⁶");
            expect(notes[i]!).toContain("The original failure stands.");
          }
          expect(await exterior.innerText()).toContain("6 of 6 temperatures");
          expect(await exterior.innerText()).toContain("cannot give a full gas prediction");
          expect(await exterior.evaluate(el=>el.scrollWidth<=el.clientWidth+1)).toBeTrue();
          await edgeToggle.click();
          const windowPanel = section.locator(".rn-window");
          await windowPanel.locator("summary").focus();
          await p.keyboard.press("Enter");
          const volume = (x: number) => x.toFixed(6).replace("-", "−");
          expect(await windowPanel.locator("tbody tr").evaluateAll(rows =>
            rows.map(row => Array.from(row.querySelectorAll<HTMLTableCellElement>("th,td")).map(c => c.innerText))
          )).toEqual(sensitivity.rows.map(r => [String(r.T_K),
            ...[r.native, r.transfer].map(m => {
              const q = m.scaled.controlled;
              return volume(q.mean) + (q.status === "retained" ? "" : " ?") + "\n± " + volume(q.SE);
            })]));
          const warm = hydrogenData.quantumRange.rows[5]!.native.linear;
          const prose = await windowPanel.innerText();
          const local = hydrogenData.quantumRange.rows;
          const miss = local[4]!.transfer.farLinear;
          const examples = await windowPanel.locator(".rn-local").allInnerTexts();
          for (const v of [local[3]!.transfer.innerLinear, local[3]!.transfer.farLinear])
            expect(examples[0]).toContain(volume(v.mean));
          expect(examples[1]).toContain(volume(miss.mean) + " ± " + volume(miss.SE));
          expect(examples[1]).toContain("one miss in 82 numerical tests");
          for (const check of [warm.direct, warm.start, warm.all_starts]) expect(prose).toContain(volume(check.mean));
          expect(prose).toContain("full gas response unknown");
          expect(await windowPanel.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBeTrue();
          await windowPanel.locator("summary").click();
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
