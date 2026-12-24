import { expect, test } from "bun:test";
import { onSite } from "./site";

test("the recipe compiler clears stale formulation and route IDs when refused and restores them on recovery", () => onSite(async (page) => {
  await page.goto("/");
  const cmp = page.locator("#fig-compiler");
  await cmp.scrollIntoViewIfNeeded();
  await page.locator("#fig-compiler[data-ready]").waitFor({ timeout: 30_000 });

  const formId = cmp.locator('[data-id="formulation"]');
  const routeId = cmp.locator('[data-id="route"]');
  const initialForm = await formId.innerText();
  const initialRoute = await routeId.innerText();
  expect(initialForm).toMatch(/^fchem:formulation:[0-9a-f]+…$/);
  expect(initialRoute).toMatch(/^fchem:route:[0-9a-f]+…$/);

  // Removing water must refuse and clear every computed readout and ID.
  await cmp.locator("[data-toggle=nowater]").click();
  await cmp.locator("[data-chip]", { hasText: "FCHEM-CLM-UNSTATED-UNCERTAINTY" }).waitFor({ timeout: 10_000 });
  expect(await cmp.locator("[data-cmp]").getAttribute("data-refused")).toBe("");
  expect(await cmp.locator('[data-read="iso"] b').innerText()).toBe("—");
  expect(await cmp.locator('[data-read="index"] b').innerText()).toBe("—");
  expect(await cmp.locator('[data-read="water"] b').innerText()).toBe("—");
  expect(await cmp.locator("[data-iv]").count()).toBe(0);
  expect(await formId.innerText()).toBe("—");
  expect(await routeId.innerText()).toBe("—");

  // Restoring water must recompile and restore the exact initial IDs.
  await cmp.locator("[data-toggle=nowater]").click();
  await cmp.locator("[data-chip]", { hasText: "Compiled" }).waitFor({ timeout: 10_000 });
  expect(await cmp.locator("[data-cmp]").getAttribute("data-refused")).toBeNull();
  expect(await formId.innerText()).toBe(initialForm);
  expect(await routeId.innerText()).toBe(initialRoute);
}), 90_000);
