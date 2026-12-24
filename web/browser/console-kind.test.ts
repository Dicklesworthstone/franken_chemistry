import { expect, test } from "bun:test";
import { onSite } from "./site";

test("paired subscripts and an explicit ring give different console answers", async () => {
  await onSite(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.setViewportSize({ width: 320, height: 760 });
    await page.goto("/#try");
    const box = page.locator("#fig-try");
    const input = box.locator("#cx-input");
    const hint = box.locator("[data-kind]");
    const raw = box.locator("[data-raw]");
    const run = async (text: string, call: string) => {
      await input.fill(text);
      expect(await hint.textContent()).toContain(call);
      await input.press("Enter");
      await raw.locator(".cx-call").filter({ hasText: call }).waitFor({ state: "attached" });
      expect(await input.inputValue()).toBe(text);
    };

    await run("C2NO2", "fc_admit");
    expect(await hint.textContent()).toContain("C2-NO2");
    expect(await box.locator(".cx-frac code").allTextContents()).toEqual([
      "14004737992997631/200000000000000", "17507505045519513/250000000000000",
    ]);
    expect(await raw.textContent()).not.toContain("fc_smiles");
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);

    await run("C2-NO2", "fc_smiles");
    expect(await box.locator("[data-say]").textContent()).toContain("Read as SMILES: CH3NO");
    expect(await raw.textContent()).not.toContain("fc_admit");

    await run("C6F6", "fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("C6F6: molar mass");
    expect(await raw.textContent()).not.toContain("fc_smiles");

    await run("N(CF3)3", "fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("N(CF3)3: molar mass 221.0208–221.0278 g/mol.");
    expect(await raw.textContent()).toContain('"canonical":"C3NF9"');
    expect(await raw.textContent()).not.toContain("fc_smiles");

    await run("(NO2)2", "fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("(NO2)2: molar mass 92.0089–92.0137 g/mol.");
    expect(await raw.textContent()).toContain('"canonical":"N2O4"');
    expect(await raw.textContent()).not.toContain("fc_smiles");

    await run("K4[Fe(CN)6]", "fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("K4[Fe(CN)6]: molar mass");
    expect(await raw.textContent()).toContain('"canonical":"C6N6K4Fe"');
    expect(await raw.textContent()).not.toContain("fc_smiles");
    const k4Checks = box.locator(".mass-checks");
    expect(await k4Checks.textContent()).not.toContain("skips isotope labels");
    if ((await k4Checks.getAttribute("data-passes")) === "1") {
      expect(await k4Checks.textContent()).toContain("does not parse bracket groups");
    }

    await run("[Pt(NH3)2Cl2]", "fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("[Pt(NH3)2Cl2]: molar mass");
    expect(await raw.textContent()).toContain('"canonical":"H6N2Cl2Pt"');
    expect(await raw.textContent()).not.toContain("fc_smiles");

    await run("Na[BH4]", "fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("Na[BH4]: molar mass");
    expect(await raw.textContent()).toContain('"canonical":"H4BNa"');
    expect(await raw.textContent()).not.toContain("fc_smiles");

    await run("C1CC[NH]1", "fc_smiles");
    expect(await box.locator("[data-say]").textContent()).toContain("Read as SMILES: C3H7N");
    expect(await raw.textContent()).not.toContain("fc_admit");
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  });
}, 120_000);
