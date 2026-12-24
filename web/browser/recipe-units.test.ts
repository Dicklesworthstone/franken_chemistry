import { expect, test } from "bun:test";
import { batchTools } from "../src/batch";
import { onSite } from "./site";

test("offline calculators refuse %NCO mass fractions, kg/m³ density and °C cure temps before saving (fc-bd-001-pa2ay)", async () => {
  await onSite(async page => {
    const at = (selector: string) => page.locator(selector);
    await page.setViewportSize({ width: 320, height: 780 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    for (const tool of batchTools) {
      await page.goto(tool.path);
      await at("#copy").waitFor();
      await page.context().setOffline(true);
      await at("#edit").click();
      const recipe = at("#recipe");
      const original = await recipe.inputValue();
      const mistakes: [string, string, string, string][] = tool.index ? [
        ["nco_pct = [21.5, 22.1], nominal = 21.8", "nco_pct = [0.215, 0.221], nominal = 0.218", "NCO content", "21.8"],
        [
          'oh_number = [108, 116], nominal = 112, amount = "70"',
          'oh_number = [108, 116], nominal = 112, density = [1080, 1120], density_temperature_k = 298.15, amount = "70"',
          "density", "1.1 g/cm³",
        ],
        ["cure 30 min 353 K", "cure 30 min 80 K", "setpoint of 80 K", "353.15 K"],
      ] : [
        ["nco_pct = [30.5, 31.5], nominal = 31.0", "nco_pct = [0.305, 0.315], nominal = 0.31", "NCO content", "21.8"],
        ["cure 24 h 296 K", "cure 24 h 23 K", "setpoint of 23 K", "296.15 K"],
      ];
      for (const [from, to, field, hint] of mistakes) {
        const edited = original.replace(from, to);
        expect(edited).not.toBe(original);
        await recipe.fill(edited);
        await at("#run").click();
        expect(await at("#copy").isVisible()).toBe(false);
        const error = await at(".refusal").innerText();
        for (const piece of ["FCHEM-ID-COMPOSITION-UNCLOSED", field, hint]) expect(error).toContain(piece);
        expect(await recipe.inputValue()).toBe(edited);
        expect(await at("#raw").textContent()).toBe("");
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
        if (!tool.index) {
          expect(await at("#save-check").isVisible()).toBe(false);
          expect(await at("#duty-save").isDisabled()).toBe(true);
          expect(await at("#duty-raw").textContent()).toBe("");
        }
        await recipe.fill(original);
        await at("#run").click();
        expect(await at("#copy").isVisible()).toBe(true);
        if (!tool.index) expect(JSON.parse((await at("#duty-raw").textContent())!).verdict).toBe("Excluded");
      }
      await page.context().setOffline(false);
    }
  });
}, 120_000);
