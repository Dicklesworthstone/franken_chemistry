import { expect, test } from "bun:test";
import { onSite } from "./site";

test("restoring edited reactions drops the precomputed examples before the next calculation", async () => {
  await onSite(async page => {
    // Restore values as the fields appear, before the script attaches any input listeners.
    await page.addInitScript(() => {
      const restore = new MutationObserver(() => {
        const box = document.querySelector<HTMLInputElement>("#cx-input");
        const lhs = document.querySelector<HTMLInputElement>("[data-bal-form] [name=lhs]");
        if (!box || !lhs) return;
        restore.disconnect();
        box.value = "Fe2+ + Ce4+ -> Fe3+ + Ce3+";
        lhs.value = "Fe2+";
        lhs.dataset.startedDisabled = String(lhs.disabled);
      });
      restore.observe(document, { childList: true, subtree: true });
    });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#try");
    const box = page.locator("#fig-try");
    await box.locator(".charge-choice").waitFor();
    expect(await box.locator("[data-raw]").textContent()).toBe("");
    expect(await box.locator("button[aria-pressed=true]").count()).toBe(0);
    const input = box.locator("#cx-input");
    await input.fill("");
    await input.press("Enter");
    await box.locator(".cx-empty").waitFor();
    expect(await box.locator(".charge-choice").count()).toBe(0);
    expect(await box.locator("[data-say]").textContent()).toBe("");
    expect(await box.locator("[data-raw-box]").isHidden()).toBe(true);

    const lhs = page.locator("[data-bal-form] [name=lhs]");
    await lhs.scrollIntoViewIfNeeded();
    expect(await lhs.getAttribute("data-started-disabled")).toBe("true");
    await page.locator("[data-bal-form] [name=lhs]:enabled").waitFor();
    const panel = page.locator(".bal").filter({ has: lhs });
    expect(await panel.locator("[data-raw]").textContent()).toBe("");
    expect(await panel.locator(".bal-cert").count()).toBe(0);
    expect(await panel.locator("[aria-pressed=true]").count()).toBe(0);
    await lhs.press("Enter");
    await panel.locator(".charge-choice").getByText("Fe+2", { exact: true }).waitFor();
  });
}, 120_000);

test("a pasted hydrate is refused until the reader accepts its plain spelling", async () => {
  await onSite(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.setViewportSize({ width: 320, height: 760 });
    await page.goto("/#try");
    const box = page.locator("#fig-try");
    const input = box.locator("#cx-input"), offer = box.locator(".charge-choice");
    const raw = box.locator("[data-raw]");
    await input.fill("CuSO₄·5H₂O");
    await offer.getByText("CuSO4·5H2O", { exact: true }).waitFor();
    // The refusal and the typed text stay until the click.
    expect(await input.inputValue()).toBe("CuSO₄·5H₂O");
    expect(await raw.textContent()).toContain("FCHEM-ID-FORMULA-SYNTAX");
    expect(await raw.textContent()).not.toContain("fc_admit");
    expect(await box.locator("[data-say]").textContent()).toContain("plain spelling CuSO4·5H2O");
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);

    // An edit takes the old offer away.
    await input.fill("H2O");
    await raw.filter({ hasText: "fc_admit" }).waitFor({ state: "attached" });
    expect(await offer.count()).toBe(0);

    await input.fill("CuSO₄·5H₂O");
    await offer.getByRole("button").click();
    await raw.filter({ hasText: "fc_admit" }).waitFor({ state: "attached" });
    expect(await input.inputValue()).toBe("CuSO4·5H2O");
    expect(await offer.count()).toBe(0);
    expect(await box.locator("[data-say]").textContent()).toContain("CuSO4·5H2O: molar mass 249.6716–249.7041 g/mol.");

    // fc-bd-001-2pv26: pasted Unicode reaction arrow + subscripts stay refused until accepted, then balance live.
    await input.fill("H₂ + O₂ ⟶ H₂O");
    await offer.getByText("H2 + O2 ⟶ H2O", { exact: true }).waitFor();
    expect(await input.inputValue()).toBe("H₂ + O₂ ⟶ H₂O");
    await offer.getByRole("button").click();
    await raw.filter({ hasText: "fc_formula --balance" }).waitFor({ state: "attached" });
    expect(await input.inputValue()).toBe("H2 + O2 ⟶ H2O");
    expect(await offer.count()).toBe(0);
    expect(await box.locator("[data-say]").textContent()).toContain("Balanced: 2 H2 + O2 → 2 H2O.");
  });
}, 120_000);

test("a charge choice edits one term, preserves coefficients and never shows a stale balance", async () => {
  await onSite(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.setViewportSize({ width: 360, height: 810 });
    await page.goto("/#try");
    const console = page.locator("#fig-try");
    const input = console.locator("#cx-input");
    const ask = async (formula: string) => {
      await input.fill(formula);
      await input.press("Enter");
    };
    const narrow = async () => expect(await page.evaluate(() =>
      document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    const raw = console.locator("[data-raw]");
    await ask("Fe2+");
    await console.locator(".cx-note").filter({ hasText: "Fe2+1" }).waitFor();
    expect(await console.locator("[data-say]").textContent()).toContain("write Fe+2");
    await ask("Fe2+ + Ce4+ -> Fe3+ + Ce3+");
    for (const spelling of ["Fe+2", "Ce+4", "Fe+3", "Ce+3"]) {
      const option = console.locator(".charge-choice").getByText(spelling, {exact:true});
      await option.waitFor();
      expect(await raw.textContent()).toBe("");
      expect(await console.locator(".bal-cert").count()).toBe(0);
      await narrow();
      await option.click();
    }
    await console.locator(".bal-cert").waitFor();
    expect(await input.inputValue()).toBe("Fe+2 + Ce+4 -> Fe+3 + Ce+3");
    expect(await console.locator("[data-say]").textContent()).toBe("Balanced: Fe+2 + Ce+4 → Fe+3 + Ce+3.");
    expect(await raw.textContent()).toContain("fc_formula --balance");
    await narrow();

    // An equation that cancels completely must still be refused.
    await ask("1/2 Fe+2 + 1/2 Fe2+1 → 1/2 Fe+2 + 1/2 Fe2+1");
    await raw.filter({ hasText: "FCHEM-ID-COMPOSITION-UNCLOSED" }).waitFor({ state: "attached" });
    expect(await console.locator(".bal-cert").count()).toBe(0);

    // Pick two different readings of the same text. Only the second is a spectator.
    await ask("1/2 Fe2+ + 1/2 Fe2+ + 1/2 Ce+4 → 1/2 Fe+3 + 1/2 Fe2+1 + 1/2 Ce+3");
    await console.locator(".charge-choice").getByText("Fe+2", {exact:true}).click();
    expect(await input.inputValue()).toBe("1/2 Fe+2 + 1/2 Fe2+ + 1/2 Ce+4 → 1/2 Fe+3 + 1/2 Fe2+1 + 1/2 Ce+3");
    await console.locator(".charge-choice").getByText("Fe2+1", {exact:true}).click();
    await console.locator(".bal-cert").waitFor();
    expect(await input.inputValue()).toBe("1/2 Fe+2 + 1/2 Fe2+1 + 1/2 Ce+4 → 1/2 Fe+3 + 1/2 Fe2+1 + 1/2 Ce+3");
    expect(await raw.textContent()).toContain("fc_formula --reaction");
    expect(await console.locator("[data-say]").textContent()).toContain("conserve atoms");
    await ask("SO42- + Ba+2 → BaSO4");
    await console.locator(".charge-choice").getByText("SO4-2", {exact:true}).waitFor();
    await console.locator("button[data-input]").first().click();
    expect(await console.locator(".charge-choice").count()).toBe(0);
    await console.locator("[data-card] .mol-verdict").waitFor();

    const form = page.locator("[data-bal-form]");
    await form.scrollIntoViewIfNeeded();
    const panel = page.locator(".bal").filter({ has: form });
    const lhs = form.locator("[name=lhs]"), rhs = form.locator("[name=rhs]");
    await lhs.fill("3Fe2+1, 3Ce4+1");
    await rhs.fill("2 Fe3+ + 4 Ce3+1");
    await form.locator("button").click();
    const choices = panel.locator(".charge-choice");
    await choices.waitFor();
    expect(await choices.innerText()).toContain("product side");
    expect(await panel.locator("[data-raw]").textContent()).toBe("");
    await narrow();
    await choices.getByText("Fe3+1", {exact:true}).click();
    expect(await lhs.inputValue()).toBe("3Fe2+1, 3Ce4+1");
    expect(await rhs.inputValue()).toBe("2 Fe3+1 + 4 Ce3+1");
    await panel.locator(".bal-cert").waitFor();
    expect(await panel.locator("[data-raw]").textContent()).toContain("fchem.conservation.v1");
    await page.setViewportSize({ width: 1200, height: 920 });
    await lhs.fill("[Cu(NH3)4]2+");
    await rhs.fill("Cu+2 + NH3");
    await lhs.press("Enter");
    await choices.getByText("[Cu(NH3)4]+2", {exact:true}).click();
    expect(await lhs.inputValue()).toBe("[Cu(NH3)4]+2");
    await panel.locator(".bal-cert").waitFor();
    await lhs.fill("Fe2+");
    expect(await panel.locator("[data-raw]").textContent()).toBe("");
    expect(await panel.locator(".bal-cert").count()).toBe(0);
  });
}, 120_000);
