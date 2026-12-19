import { expect, test } from "bun:test";
import { onSite } from "./site";

// fc-bd-001-ugs94: the browser restores a slider before the figure mounts, and the first verdict once described the
// default 60 mg instead of the reading on screen.
test("the first weighing verdict uses the water reading the browser restored", () => onSite(async (page) => {
  await page.goto("/");
  const weigh = page.locator("#fig-weigh");
  expect(await weigh.getAttribute("data-ready")).toBeNull();
  await weigh.locator('[data-range="water"] input').evaluate((el: HTMLInputElement) => {
    el.value = "61";
  });
  await weigh.scrollIntoViewIfNeeded();
  await page.locator("#fig-weigh[data-ready]").waitFor({ timeout: 20_000 });
  expect(await weigh.getAttribute("data-outcome")).toBe("joint");
  expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.061");
}), 90_000);
