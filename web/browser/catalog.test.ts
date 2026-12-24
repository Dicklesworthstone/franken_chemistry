import { expect, test } from "bun:test";
import { onSite } from "./site";

test("a reader can distinguish model-dependent values and return to the same filtered view", () => onSite(async page => {
  await page.setViewportSize({ width: 360, height: 780 });
  await page.goto("/research/measurements/");
  await page.getByRole("link", { name: "Look up published material data" }).click();
  await page.waitForURL("**/research/measurements/catalog/");
  const rows = page.locator(".cat-entry:visible");
  const input = page.getByRole("searchbox");
  const model = page.getByRole("checkbox", { name: "Model estimates only" });
  const spread = page.getByRole("combobox", { name: "Reported spread", exact: true });
  const paper = page.getByRole("combobox", { name: "Paper", exact: true });
  const clear = page.getByRole("button", { name: "Clear filters" });
  const count = page.getByRole("status");
  await input.waitFor();
  expect(await count.textContent()).toBe("344 of 344 values");
  expect(await rows.count()).toBe(344);
  await spread.selectOption("missing");
  expect(await rows.count()).toBe(209);
  await clear.click();
  expect(await rows.count()).toBe(344);
  expect(await spread.inputValue()).toBe("");
  await model.check();
  expect(await rows.count()).toBe(28);
  await page.getByRole("button", { name: "SUPUR-1 crosslinks" }).click();
  expect(await rows.count()).toBe(2);
  const texts = await rows.locator("summary").allTextContents();
  expect(texts[0]).toContain("3,900 mol/m³");
  expect(texts[0]).toContain("10 Hz");
  expect(texts[1]).toContain("2,200 mol/m³");
  for (const text of texts) {
    expect(text).toContain("Spread unstated");
    expect(text).toContain("Model estimate");
    expect(text).not.toContain("SUPUR-10");
  }
  await spread.selectOption("stated");
  expect(await rows.count()).toBe(0);
  expect(await page.locator("#cat-empty").isVisible()).toBe(true);
  await clear.click();
  await input.fill("toluene_swelling_295K SUPUR-1");
  await paper.selectOption("PMC9319899");
  await model.check();
  expect(await rows.count()).toBe(1);
  await page.reload();
  await input.waitFor();
  expect(await rows.count()).toBe(1);
  expect(await paper.inputValue()).toBe("PMC9319899");
  expect(await model.isChecked()).toBe(true);
  await rows.locator("summary").focus();
  await page.keyboard.press("Enter");
  expect(await rows.innerText()).toContain("PMC9319899 Table 1");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await rows.getByRole("link", { name: "Source PMC9319899" }).click();
  expect(new URL(page.url()).hash).toBe("#PMC9319899");
  expect(await page.locator("#PMC9319899").innerText()).toContain("10.3390/ijms23147904");
  await clear.click();
  expect(new URL(page.url()).search).toBe("");
  expect(await rows.count()).toBe(344);
}), 120_000);

test("heat and heat capacity stay separate, and sources remain available without JavaScript", () => onSite(async page => {
  await page.goto("/research/measurements/catalog/");
  await page.getByRole("button", { name: "PUF-PCM5.0" }).click();
  const rows = page.locator(".cat-entry:visible");
  expect(await rows.count()).toBe(11);
  const latent = rows.filter({ hasText: "Latent heat of melting" });
  expect(await latent.innerText()).toContain("5,242 ± 126.6 J/kg");
  const sensible = rows.filter({ hasText: "Sensible heat capacity" });
  expect(await sensible.innerText()).toContain("1,620 J/(kg·K)");
  expect(await sensible.innerText()).toContain("Spread unstated");
  await page.getByRole("button", { name: "Thermal conductivity" }).click();
  expect(await rows.count()).toBe(15);
  await page.getByRole("combobox", { name: "Paper", exact: true }).selectOption("PMC6212961");
  expect(await rows.count()).toBe(11);
  const download = page.getByRole("link", { name: "Download all 344 values" });
  const url = new URL((await download.getAttribute("href"))!, page.url());
  const response = await page.request.get(url.href);
  expect(response.ok()).toBe(true);
  const file = await response.json();
  expect(file.sources.map((s: { rows: unknown[] }) => s.rows.length)).toEqual([87, 75, 77, 105]);
  expect(file.grants).toEqual([]);
  const plain = await page.context().browser()!.newPage({ javaScriptEnabled: false });
  try {
    await plain.goto(new URL(".", url).href);
    expect(await plain.getByRole("searchbox").count()).toBe(0);
    expect(await plain.locator(".cat-entry").count()).toBe(344);
    const row = plain.locator('[data-sample="PUF-PCM5.0"]').filter({ hasText: "Latent heat of melting" });
    await row.locator("summary").click();
    expect(await row.innerText()).toContain("PMC6212961 Table 2");
    expect(await plain.getByRole("link", { name: /Open article/ }).count()).toBe(4);
  } finally {
    await plain.close();
  }
}), 120_000);
