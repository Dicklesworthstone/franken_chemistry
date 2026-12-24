import { expect, test } from "bun:test";
import { onSite } from "./site";
import type { Result } from "../src/scan-model";

const path = "/research/measurements/calorimeter/";

test("a heating example changes with the cursor and geometry, saves the displayed data and refuses cooling", () => onSite(async page => {
  await page.goto("/research/measurements/");
  await page.getByRole("link", { name: "Compare melting curves" }).click();
  await page.waitForURL("**" + path);
  const figure = page.locator("#sc-output");
  const save = page.getByRole("button", { name: "Save traces" });
  const sample = page.getByRole("combobox", { name: "Material" });
  const direction = page.getByRole("combobox", { name: "Direction" });
  const cutoff = page.getByRole("spinbutton", { name: "Cutoff in °C" });
  const area = page.getByRole("spinbutton", { name: "Face in mm²" });
  const mass = page.getByRole("spinbutton", { name: "Mass in mg" });
  const rate = page.getByRole("spinbutton", { name: "Rate in K/min" });
  const slide = page.getByRole("slider", { name: "Cutoff slider in °C" });
  const source = page.locator("#sc-source");
  await save.waitFor();
  expect(await sample.inputValue()).toBe("PUF-PCM5.0");
  expect(await figure.innerText()).toContain("26.60 mJ");
  expect(await figure.innerText()).toContain("15.03 mJ");
  expect(await figure.innerText()).toContain("524.2 J/m²");
  expect(await figure.locator("polyline").count()).toBe(2);
  expect(await source.innerText()).toContain("± 126.6 J/kg");
  const shading = figure.locator("polygon").first();
  const before = await shading.getAttribute("points");
  await slide.focus();
  await page.keyboard.press("ArrowRight");
  expect(await cutoff.inputValue()).toBe("25.01");
  expect(await shading.getAttribute("points")).not.toBe(before);
  await page.getByRole("button", { name: "Onset" }).click();
  expect(await cutoff.inputValue()).toBe("23.57");
  expect(await figure.innerText()).toContain("Neither curve");
  await page.getByRole("button", { name: "End", exact: true }).click();
  expect(await figure.innerText()).toContain("Both curves have reached");
  expect(await figure.locator(".sc-readings strong").allTextContents()).toEqual(Array(3).fill("52.42 mJ"));
  await page.getByRole("button", { name: "Peak" }).click();
  expect(await cutoff.inputValue()).toBe("25.34");
  expect(await slide.inputValue()).toBe("25.34");
  await mass.fill("20");
  await area.fill("50");
  expect(await figure.innerText()).toContain("104.84 mJ");
  expect(await figure.innerText()).toContain("2,096.8 J/m²");
  const pending = page.waitForEvent("download");
  await save.click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe("illustrative-melting-PUF-PCM5.0.json");
  const answer: Result = await Bun.file(await download.path()).json();
  expect(answer.classification).toBe("Estimated");
  expect(answer.grants).toEqual([]);
  expect(answer.source.attribution).toContain("CC-BY-4.0");
  expect(answer.published.heat.observation).toBe("obs-24");
  expect(answer.request).toMatchObject({ mass_mg: 20, area_mm2: 50, cutoff_C: 25.34 });
  expect(answer.total_J_m2).toBeCloseTo(2096.8, 9);
  expect(answer.early.partial_mJ).toBeGreaterThan(answer.late.partial_mJ);
  for (const curve of [answer.early, answer.late]) {
    expect(curve.trace[curve.cutoff_index]!.temperature_C).toBe(25.34);
    expect(await figure.innerText()).toContain(curve.partial_mJ.toFixed(2) + " mJ");
    expect(curve.integral_mJ).toBeCloseTo(104.84, 9);
  }
  async function refused(code: string) {
    expect(await figure.innerText()).toContain("FCHEM-PROT-" + code);
    expect(await figure.locator("svg").count()).toBe(0);
    expect(await source.innerText()).toBe("");
    expect(await save.isDisabled()).toBe(true);
  }
  await direction.selectOption("cooling");
  await refused("SUPERCOOL-UNMODELLED");
  await direction.selectOption("heating");
  await rate.fill("10");
  await refused("RATE-EXTRAPOLATION");
  await rate.fill("5");
  await area.fill("0");
  await refused("OUT-OF-BOX");
  await area.fill("1");
  await cutoff.fill("31");
  await refused("OUT-OF-BOX");
  await cutoff.fill("25");
  await mass.fill("");
  await refused("OUT-OF-BOX");
  await page.getByRole("button", { name: "Reset" }).click();
  expect(await save.isEnabled()).toBe(true);
  expect(await figure.innerText()).toContain("52.42 mJ");
  expect(await source.innerText()).toContain("± 126.6 J/kg");
}), 120_000);

test("all six samples fit small screens, with linked inputs and a static example", () => onSite(async page => {
  await page.setViewportSize({ width: 320, height: 780 });
  await page.goto("/research/measurements/catalog/");
  await page.getByRole("link", { name: "Compare melting curves" }).click();
  const sample = page.getByRole("combobox", { name: "Material" });
  await sample.waitFor();
  expect(await sample.locator("option").count()).toBe(6);
  await page.locator("summary").filter({ hasText: "How the two traces" }).click();
  for (const value of await sample.locator("option").allTextContents()) {
    await sample.selectOption(value);
    expect(await page.locator("figcaption").innerText()).toContain(value);
    expect(await page.locator("#sc-source").innerText()).toContain(value);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  }
  await page.getByRole("button", { name: "Reset" }).click();
  expect(await sample.inputValue()).toBe("PUF-PCM5.0");
  expect(await page.locator("figcaption").innerText()).toContain("PUF-PCM5.0");
  expect(await page.locator(".sc-ticks span").evaluateAll(ticks => ticks.length === 6 &&
    ticks.every(t => t.getBoundingClientRect().height <= parseFloat(getComputedStyle(t).lineHeight) + 1))).toBe(true);
  await page.getByRole("link", { name: "Latent heat" }).click();
  await page.waitForURL("**/catalog/#PMC6212961-claim-49");
  expect(await page.locator("#PMC6212961-claim-49 summary").innerText()).toContain("5,242 ± 126.6 J/kg");
  const plain = await page.context().browser()!.newPage({ javaScriptEnabled: false });
  try {
    await plain.goto(new URL(path, page.url()).href);
    expect(await plain.locator("#sc-controls").isVisible()).toBe(false);
    expect(await plain.locator("#sc-output").innerText()).toContain("26.60 mJ");
    expect(await plain.locator("#sc-output").innerText()).toContain("15.03 mJ");
    expect(await plain.locator(".sc-values a").count()).toBe(4);
    expect(await plain.locator(".sc-note").innerText()).toContain("illustrations");
  } finally {
    await plain.close();
  }
}), 120_000);
