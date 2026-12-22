import { expect, test } from "bun:test";
import { onSite } from "./site";

test("the measurements page opens a working foam comparison and preserves the return link", () => onSite(async (page) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await page.goto("/research/measurements/#foam");
  await page.getByRole("link", { name: "Compare cooling foams" }).click();
  await page.waitForURL("**/research/measurements/foam/");
  const headline = page.locator("#headline");
  expect(await headline.innerText()).toBe("Either foam could win");
  const precision = page.locator("#dt");
  expect(await precision.inputValue()).toBe("0.20");
  await page.locator("#whatIf summary").click();
  await page.locator('#effects [data-error="dt"] button').click();
  expect(await precision.inputValue()).toBe("0.10");
  expect(await headline.innerText()).toBe("The rival wins");
  await page.locator("#restoreError").click();
  expect(await precision.inputValue()).toBe("0.20");
  expect(await headline.innerText()).toBe("Either foam could win");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  expect(await page.getByRole("navigation", { name: "Model and sources" }).getByRole("link").count()).toBe(4);
  await page.getByRole("link", { name: "Measurements" }).click();
  await page.waitForURL("**/research/measurements/#foam");
  expect(await page.locator("#foam").isVisible()).toBe(true);
}), 90_000);
