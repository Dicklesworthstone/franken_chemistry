import { describe, expect, test } from "bun:test";
import type { Locator } from "playwright-core";
import { sharedSite } from "./site";
import gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import score from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-score.json";
import tilt from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-score.json";
import energies from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-score.json";
import bands from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-gas.json";
import sensitivity from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-noise.json";
import { hydrogenData } from "../src/hydrogen";

// Keep real keyboard and pointer actions. Read one coherent frame for each open
// disclosure, including the rendered line breaks in the uncertainty table.
async function readPanel(panel: Locator) {
  const summary = panel.locator("summary");
  await summary.press("Enter");
  const data = await panel.evaluateAll(nodes => {
    const el = nodes[0];
    if (nodes.length !== 1 || !(el instanceof HTMLDetailsElement) || !el.open)
      throw Error("Expected one open hydrogen disclosure");
    const text = (selector: string) => Array.from(el.querySelectorAll<HTMLElement>(selector), e => e.innerText);
    const tables = Array.from(el.querySelectorAll("table"), table => ({
      caption: table.caption?.innerText,
      rows: Array.from(table.querySelectorAll("tbody tr"), tr =>
        Array.from(tr.querySelectorAll("th,td"), cell => cell.textContent)),
    }));
    return {
      fits: el.scrollWidth <= el.clientWidth + 1,
      prose: el.innerText,
      strong: text("strong"),
      carry: text(".rn-carry"),
      angles: text(".rn-angles"),
      notes: text(".rn-mean-miss"),
      local: text(".rn-local"),
      values: text("tbody td"),
      rendered: Array.from(el.querySelectorAll("tbody tr"), tr =>
        Array.from(tr.querySelectorAll<HTMLTableCellElement>("th,td"), cell => cell.innerText)),
      tables,
    };
  });
  expect(data.fits).toBeTrue();
  await summary.click();
  return data;
}

describe("hydrogen changes, paired errors and bar lengths at all six temperatures", () => {
  const visit = sharedSite();
  for (const scripts of [false, true]) {
    for (const width of [320, 390, 1200]) {
      test(`${width}px, JavaScript ${scripts ? "enabled" : "disabled"}`, () => visit(async page => {
        await page.goto("/research/#hydrogen");
        const file = page.locator('a[download][href="/research/hydrogen.json"]');
        expect(await file.isVisible()).toBeTrue();
        const response = await page.request.get((await file.getAttribute("href"))!);
        expect(await response.json()).toEqual(hydrogenData);
        await page.setViewportSize({ width, height: 900 });
        const section = page.locator("#hydrogen");
        const detail = section.locator("#h2-original-test");
        const toggle = detail.locator("summary");
        expect(await toggle.innerText()).toContain(score.comparison.hits + " of 15");
        const original = await readPanel(detail);
        const misses = score.comparison.rows.filter(row => !row.hit);
        const format = (x: number) => x.toFixed(5).replace("-", "−");
        expect(original.tables.flatMap(table => table.rows)).toEqual(misses.map(row => [row.r_A.toFixed(2), format(row.forecast_K), format(row.actual_K), format(row.bound_K)]));
        expect(original.prose).toContain(format(score.comparison.well_actual_K));

        const fresh = await readPanel(section.locator(".rn-tilt"));
        const methods = ["dz_K","pooled_K","polar_K","radial_K"] as const;
        expect(fresh.values).toEqual(
          methods.flatMap(key => tilt.radii.map(r => format(r.methods[key].mae_K))));
        expect(fresh.strong).toEqual(
          [tilt.passed, tilt.radial_passed].map(pass => pass ? "passed" : "missed"));

        const exterior = await readPanel(section.locator(".rn-exterior"));
        const { tables, notes, carry, angles } = exterior;
        const count = energies.radii.reduce((n, r) => n + r.count, 0);
        expect(tables[0]?.caption).toBe("Mean absolute error for " + count + " energy predictions");
        expect(exterior.prose).toContain((bands.D_K.length * bands.radii_A.length - count) + " calculated poses");
        expect(carry).toHaveLength(1);
        const comparison = carry[0]!;
        const { low, high, signed } = hydrogenData.exterior.outer_contrast;
        for (const value of [low, high, signed]) expect(comparison).toContain(value.toFixed(2));
        expect(comparison).toContain("after seeing both results");
        expect(angles).toHaveLength(1);
        const mixture = angles[0]!;
        expect(mixture).toContain(hydrogenData.exterior.outer_contrast.angular_high.toFixed(3) + " K·Å⁶");
        expect(mixture).toContain("At 300 K the tail contributes more");
        expect(mixture).toContain("inner region contributes more on the larger composite");
        expect(tables[0]?.rows).toEqual([...energies.radii].sort((a,b)=>a.r_A-b.r_A).map(row =>
          [row.r_A.toFixed(2),String(row.count),row.mae_K.toPrecision(3),row.passed?"Pass":"Miss"]));
        expect(tables[1]?.rows).toEqual(bands.rows.map(({ T_K,native }) => {
          const {inner,outer,covered} = native.scaled.bands;
          return [String(T_K),...[inner,outer,covered].map(x => format(x.signed)+(x.sign==="unresolved"?" ?":""))];
        }));
        expect(exterior.strong).toEqual(
          [energies.passed,bands.ordering_passed].map(pass=>pass?"passed":"missed"));
        const failed = energies.radii.filter(r => !r.tests.mean);
        expect(notes.length).toBe(failed.length);
        for (const [i, row] of failed.entries()) {
          expect(notes[i]!).toContain(row.r_A.toFixed(2)+" Å");
          expect(notes[i]!).toContain(Math.abs(row.scaled_mean_error_K_A6).toFixed(2)+" K·Å⁶");
          expect(notes[i]!).toContain("The original failure stands.");
        }
        expect(exterior.prose).toContain("6 of 6 temperatures");
        expect(exterior.prose).toContain("cannot give a full gas prediction");

        const windowPanel = await readPanel(section.locator(".rn-window"));
        const volume = (x: number) => x.toFixed(6).replace("-", "−");
        expect(windowPanel.rendered).toEqual(sensitivity.rows.map(r => [String(r.T_K),
          ...[r.native, r.transfer].map(m => {
            const q = m.scaled.controlled;
            return volume(q.mean) + (q.status === "retained" ? "" : " ?") + "\n± " + volume(q.SE);
          })]));
        const warm = hydrogenData.quantumRange.rows[5]!.native.linear;
        const prose = windowPanel.prose;
        const local = hydrogenData.quantumRange.rows;
        const miss = local[4]!.transfer.farLinear;
        const examples = windowPanel.local;
        for (const v of [local[3]!.transfer.innerLinear, local[3]!.transfer.farLinear])
          expect(examples[0]).toContain(volume(v.mean));
        expect(examples[1]).toContain(volume(miss.mean) + " ± " + volume(miss.SE));
        expect(examples[1]).toContain("one miss in 82 numerical tests");
        for (const check of [warm.direct, warm.start, warm.all_starts]) expect(prose).toContain(volume(check.mean));
        expect(prose).toContain("full gas response unknown");

        // Focusing an unselected button does not select it.
        await section.getByRole("radio").first().press("Space");
        for (const [i, r] of gas.rows.entries()) {
          if (i) await page.keyboard.press("ArrowRight");
          // Capture the selected radio, plotted values and layout in a single browser frame.
          const view = await section.locator(".rn-view:visible").evaluateAll(visible => {
            if (visible.length !== 1) throw Error("Expected one visible temperature");
            const active = visible[0]!;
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
      }, scripts), 30_000);
    }
  }
});
