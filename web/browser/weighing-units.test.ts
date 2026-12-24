import { expect, test } from "bun:test";
import { batchTools } from "../src/batch";
import { onSite } from "./site";

test("offline weighing refuses wrong units before a pad or coating answer can be saved", async () => {
  await onSite(async page => {
    const at = (selector: string) => page.locator(selector);
    await page.setViewportSize({ width: 320, height: 780 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    for (const tool of batchTools) {
      await page.goto(tool.path);
      await at("#copy").waitFor();
      await page.context().setOffline(true);
      await at("#edit").click();
      const record = at("#record");
      const original = await record.inputValue();
      const mistakes: [string, string, string][] = [
        ["scale", 'scale = "100"', "100%"],
      ];
      if (!tool.index) mistakes.push(
        ["correction_gain", 'correction_gain = ["99", "101"]', "0.99"],
        ["sample_mass_mg", 'sample_mass_mg = ["0.001", "0.00101"]', "1 mg"],
        ["temperature_k", 'temperature_k = ["16", "18"]', "293.15 K"],
      );
      for (const [field, replacement, hint] of mistakes) {
        const edited = original.replace(new RegExp("^" + field + " = .*", "gm"), replacement);
        expect(edited).not.toBe(original);
        await record.fill(edited);
        await at("#run").click();
        expect(await at("#copy").isVisible()).toBe(false);
        const error = await at(".refusal").innerText();
        for (const piece of ["FCHEM-DATA-COMPOSITION-ENCLOSURE", field, hint]) expect(error).toContain(piece);
        expect(await record.inputValue()).toBe(edited);
        expect(await at("#raw").textContent()).toBe("");
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
        if (!tool.index) {
          expect(await at("#save-check").isVisible()).toBe(false);
          expect(await at("#duty-save").isDisabled()).toBe(true);
          expect(await at("#duty-raw").textContent()).toBe("");
        }
        await record.fill(original);
        await at("#run").click();
        expect(await at("#copy").isVisible()).toBe(true);
        if (!tool.index) expect(JSON.parse((await at("#duty-raw").textContent())!).verdict).toBe("Excluded");
      }
      if (!tool.index) {
        const directJkg = original
          .replace(/\[article\.latent\.dsc\.trace\][\s\S]*/, "")
          .replace('scan_rate_k_per_min = "5"', 'scan_rate_k_per_min = "5"\nenthalpy = "200000"');
        await record.fill(directJkg);
        await at("#run").click();
        expect(await at("#copy").isVisible()).toBe(false);
        const error = await at(".refusal").innerText();
        for (const piece of ["FCHEM-DATA-COMPOSITION-ENCLOSURE", "enthalpy", "200000 J/kg"]) expect(error).toContain(piece);
        expect(await at("#save-check").isVisible()).toBe(false);
        expect(await at("#duty-save").isDisabled()).toBe(true);
        expect(await at("#duty-raw").textContent()).toBe("");
        await record.fill(original);
        await at("#run").click();
        expect(await at("#copy").isVisible()).toBe(true);
        expect(JSON.parse((await at("#duty-raw").textContent())!).verdict).toBe("Excluded");
      }
      await page.context().setOffline(false);
    }
  });
}, 120_000);
