import { expect, test } from "bun:test";
import type { Locator } from "playwright-core";
import { onSite } from "./site";

const move = (input: Locator, value: number) =>
  input.evaluate((el: HTMLInputElement, v) => {
    el.value = String(v);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  }, value);

test("the three findings answer their sliders, before and after their scenes are drawn", () => onSite(async (page) => {
  await page.goto("/");

  // Restored by the browser before the figure loads, as in fc-bd-001-ugs94.
  const foam = page.locator("#foam-stage");
  await foam.locator('[data-range="freeze"] input').evaluate((el: HTMLInputElement) => void (el.value = "240"));
  await foam.scrollIntoViewIfNeeded();
  await foam.locator(".word", { hasText: "Wax stays ahead" }).waitFor({ timeout: 30_000 });
  expect(await foam.locator('[data-range="freeze"] output').innerText()).toBe("4 min");
  // The study's own setting, moved to at once: the scene may still be loading.
  await move(foam.locator('[data-range="freeze"] input'), 600);
  await foam.locator(".word", { hasText: "Behind on the second touch" }).waitFor({ timeout: 30_000 });
  expect(await foam.locator(".touches b").allInnerTexts()).toEqual(["+2.54", "−0.44", "−1.08"]);
  await page.locator("#foam-stage[data-live]").waitFor({ timeout: 60_000 });

  const gas = page.locator("#gas-stage");
  await gas.scrollIntoViewIfNeeded();
  const push = gas.locator(".scrub input");
  const shares = async () => (await gas.locator("[data-share]").allInnerTexts()).map((s) => parseInt(s));
  expect(await shares()).toEqual([36, 29]);
  await page.waitForFunction(() => (document.querySelector("#gas-stage .scrub .marks circle") as SVGElement | null)?.getAttribute("cx"), undefined, { timeout: 30_000 });
  await move(push, 717);
  const [small, large] = await shares();
  expect(large!).toBeGreaterThan(small!);
  expect(small!).toBeGreaterThan(50);

  const coat = page.locator("#coating-stage");
  await coat.scrollIntoViewIfNeeded();
  await page.locator("#coating-stage[data-live]").waitFor({ timeout: 60_000 });
  const time = coat.locator(".scrub input");
  await move(time, 1);
  expect(await coat.locator("[data-skin]").innerText()).toBe("No");
  await move(time, 6);
  expect(await coat.locator("[data-when]").innerText()).toBe("2 hours later");
  expect(await coat.locator("[data-kept]").innerText()).toBe("1.13%");
  expect(await coat.locator("[data-skin]").innerText()).toBe("Yes");
  // Moving the slider stops the film playing on by itself.
  expect(await coat.locator(".play").getAttribute("aria-label")).toBe("Play");

  for (const width of [390, 820, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
}), 180_000);
