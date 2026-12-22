import assert from "node:assert/strict";
import type { Page } from "playwright-core";
import surface from "../../docs/lab-notebook/surface/design.json";

/** Follow the measurements link into the separate J-A model and back to the original probe study. */
export async function checkFoam(page: Page) {
  await page.getByRole("link", { name: "Compare cooling foams" }).click();
  await page.waitForURL("**/research/measurements/foam/");
  const headline = page.locator("#headline");
  assert.equal(await headline.innerText(), "Either foam could win");
  await page.getByRole("button", { name: "Near the melting peak" }).click();
  assert.equal(await headline.innerText(), "The rival wins");
  assert.match(await page.locator("#numbers").innerText(), /\+0\.225 to \+0\.919 kJ\/m²/);
  await page.getByRole("button", { name: "Uncertain freezing" }).click();
  assert.equal(await headline.innerText(), "Recharge is uncertain");
  assert.match(await page.locator("#numbers").innerText(), /86\.99% to 95\.16%/);
  const cooling = page.locator("#s");
  await cooling.fill("8");
  await cooling.press("Enter");
  assert.equal(await headline.innerText(), "Decision withheld");
  await page.getByRole("button", { name: "Both errors" }).click();
  assert.equal(await headline.innerText(), "Either foam could win");
  await page.getByRole("link", { name: "Measurements" }).click();
  await page.waitForURL("**/research/measurements/#foam");
  await page.locator("#probe-case").waitFor({ state: "visible" });
  assert.equal(await page.locator("#probe-case option").count(), 132);
}

/** The same checks run against the local build and any preview passed to the site smoke test. */
export async function checkNotebook(page: Page) {
  await page.goto("/notebook/");
  await page.locator(".research-link").click();
  await page.waitForURL("**/research/");
  const view = page.locator("#isotopes .rn-view:visible");
  assert.match(await view.innerText(), /56\.30[\s\S]*69\.37/);
  await page.getByRole("radio", { name: "Acetyl" }).press("ArrowRight");
  assert.match(await view.innerText(), /38\.54[\s\S]*24\.73/);
  await page.getByText("No label", { exact: true }).click();
  assert.match(await view.innerText(), /14\.53[\s\S]*24\.65/);
  const test = page.locator(".rn-heat .rn-view:visible");
  assert.match(await test.innerText(), /71\.08 [/] 72\.29[\s\S]*74\.46 [/] 75\.39/);
  await page.getByText("Nominal", { exact: true }).click();
  assert.match(await test.innerText(), /62\.52 [/] 64\.26[\s\S]*65\.44 [/] 66\.60/);
  assert.equal(await page.locator("figure.rn-gas tbody tr").count(), 6);
  const meter = page.locator("#meter .rn-view:visible");
  assert.match(await meter.innerText(), /3\.652%[\s\S]*0\.073%/);
  await page.getByRole("radio", { name: "Hold speed" }).press("ArrowRight");
  assert.match(await meter.innerText(), /356\.54[\s\S]*353\.12[\s\S]*350\.07[\s\S]*0\.0009%[\s\S]*0\.031%/);
  await page.getByText("Hold speed", { exact: true }).click();
  assert.match(await meter.innerText(), /1\.14409[\s\S]*1\.12358[\s\S]*1\.10306/);
  await page.goto("/search/?q=acetoxyacetate");
  const result = page.locator('#results a[href*="/research/"]').first();
  assert.equal(await result.locator(".where b").innerText(), "Research notes");
  await page.goto("/research/");
  await page.getByRole("link", { name: "What should we measure next?" }).click();
  await page.waitForURL("**/research/measurements/");
  const calls = page.locator("#foam .rn-view:visible");
  assert.match(await calls.innerText(), /60\s+[/] 132/);
  await page.getByRole("radio", { name: "Probe only" }).press("ArrowRight");
  assert.match(await calls.innerText(), /88\s+[/] 132\b[\s\S]*\b4 temperatures/);
  await page.getByText("Full set", { exact: true }).click();
  assert.match(await calls.innerText(), /88\s+[/] 132\b[\s\S]*\b16 temperatures/);
  const planner = page.locator("#probe-plan");
  const picker = planner.getByLabel("Simulated readings");
  await picker.waitFor({ state: "visible" });
  assert.equal(await picker.locator("option").count(), 132);
  const [probe, rest] = [planner.locator("[data-stage]").first(), planner.locator("[data-stage]").last()];
  assert.equal(await picker.inputValue(), "39");
  const bands = planner.locator(".rn-resistance .rn-view:visible");
  const callsForCase = () => bands.locator("[data-call]").allTextContents();
  assert.deepEqual(await callsForCase(), ["Undecided", "Undecided", "Layered wins", "Undecided"]);
  await planner.getByRole("button", { name: "Sampled points mislead" }).click();
  assert.match(await probe.innerText(), /Both outcomes fit between sampled points/);
  assert.match(await rest.innerText(), /Measure contact resistance/);
  await planner.getByRole("button", { name: "Case 48" }).click();
  assert.equal((await callsForCase())[1], "Undecided");
  await planner.getByRole("radio", { name: "3 pairs" }).press("ArrowRight");
  assert.equal((await callsForCase())[1], "Layered wins");
  await planner.getByRole("button", { name: "Case 97" }).click();
  assert.equal((await callsForCase())[3], "No gain");
  await planner.getByRole("button", { name: "Case 39" }).click();
  await planner.getByText("8 pairs", { exact: true }).click();
  assert.equal(await picker.inputValue(), "39");
  assert.deepEqual(await callsForCase(), ["Undecided", "Undecided", "Layered wins", "Undecided"]);
  assert.equal(await bands.locator("[data-span]").last().textContent(), "−6.10 to +20.59");
  await planner.getByRole("button", { name: "Fast freezing" }).click();
  assert.match(await probe.innerText(), /42\s+[/] 132[\s\S]*312 of 448/);
  assert.match(await rest.innerText(), /14\s+[/] 132[\s\S]*28 opposing pairs[\s\S]*61, 67/);
  await planner.getByRole("button", { name: "Slow freezing" }).click();
  assert.equal(await picker.inputValue(), "51");
  assert.match(await rest.innerText(), /48 opposing pairs/);
  assert.doesNotMatch(await rest.innerText(), /61, 67/);
  await picker.selectOption("36");
  assert.match(await rest.innerText(), /All matches favor the layered foam/);
  // Native macOS selects handle Home as page navigation. Exercise type-ahead
  // so the browser commits the choice and dispatches its own change event.
  await picker.pressSequentially("Case 0");
  assert.equal(await picker.inputValue(), "0");
  assert.match(await probe.innerText(), /24\s+[/] 132/);
  assert.equal(await rest.locator("meter").getAttribute("value"), "4");
  await checkFoam(page);
  const coating = page.locator("#coating .rn-view:visible");
  assert.match(await coating.innerText(), /^0\s+[/] 144[\s\S]*16\.0%/);
  await page.getByText("Warm recovery", { exact: true }).click();
  assert.match(await coating.innerText(), /^0\s+[/] 192[\s\S]*46\.1%/);
  const solvent = page.locator("#solvents .rn-view:visible");
  assert.match(await solvent.innerText(), /36 [/] 190[\s\S]*541\.29/);
  await page.getByText("±0.01", { exact: true }).click();
  assert.match(await solvent.innerText(), /6 [/] 190[\s\S]*No separation/);
  await page.goto("/search/?q=thermometer");
  const measurement = page.locator('#results a[href*="/research/measurements/"]').first();
  assert.equal(await measurement.locator(".where b").innerText(), "Research notes");
  await page.goto("/notebook/");
  const all = await page.locator(".nb-group .nb-card").count();
  assert(all >= 20, `${all} studies`);
  await page.locator('[data-verdict-filter="reversed"]').click();
  const kept = await page.locator(".nb-group .nb-card:visible").count();
  assert(kept > 0 && kept < all);
  assert.equal(await page.locator('.nb-group .nb-card:visible:not([data-verdict="reversed"])').count(), 0);
  await page.reload();
  assert.equal(await page.locator(".nb-group .nb-card:visible").count(), kept, "verdict filter lost on reload");
  await page.locator('[data-verdict-filter="reversed"]').click();
  assert.equal(await page.locator(".nb-group .nb-card:visible").count(), all, "clearing the filter lost studies");
  await page.locator('.nb-group a[href="/notebook/surface/"]').click();
  assert.equal(await page.locator("h1").first().innerText(), "Can two feeds hold surface tension steady?");
  assert.match(await page.locator(".st-summary").innerText(), /Both model-selected feed paths missed/);
  const prior = page.getByRole("complementary", { name: "Prior work" });
  assert.match(await prior.innerText(), /chose the mixing line after seeing results/);
  assert.match(await prior.locator("p a").getAttribute("href") ?? "", /10\.1111\/jace\.70654$/);
  await page.locator(".st-forecasts summary").click();
  const trials = page.locator(".st-forecasts li");
  assert.equal(await trials.count(), 4, "surface trial count");
  const tension = page.locator('[data-trial="surface/tension"]');
  assert.match(await tension.innerText(), /Order reported by analyst/, "surface forecast order disclosure");
  assert.match(await tension.locator(".st-scope").innerText(), /ethanol with glycerol.*225 interior.*294–\u2060?328\.15\sK/);
  assert.match(await tension.getByText("Scope source", { exact: true }).getAttribute("href") ?? "", /surface\/PROTOCOL\.md$/);
  assert.match(await tension.getByText("Forecast", { exact: true }).getAttribute("href") ?? "",
    /surface\/forecast\.json$/, "surface forecast file");
  assert.match(await tension.getByText("Score summary").getAttribute("href") ?? "",
    /surface\/scores\.json$/, "surface score file");
  const choices = page.locator(".st-choices");
  assert.match(await choices.innerText(), /5 comparisons[\s\S]*161 paths[\s\S]*four distinct choices failed/);
  await choices.locator("summary").click();
  assert.equal(await choices.locator("li").count(), 5);
  assert.match(await choices.innerText(), /Ideal Butler · headline\s*3\.259/);
  assert.match(await choices.innerText(), /Mole average\s*9\.698/);
  assert.match(await page.locator(".st-next").innerText(), /55% feed B.*72\.5% feed B/);
  assert.equal(await page.locator('.st-evidence a[href$="README.md#two-feed-surface-trial"]').count(), 1);
  const frame = page.locator(".st-frame iframe");
  await frame.scrollIntoViewIfNeeded();
  const explorer = page.frameLocator(".st-frame iframe");
  await explorer.locator("h1").waitFor({ timeout: 20_000 });
  const ratio = explorer.getByRole("slider", { name: "Fraction of second feed" });
  assert.equal(surface.line.length, 41);
  for (const [i, sample] of surface.line.entries()) {
    await ratio.press(i === 0 ? "Home" : "ArrowRight");
    const state = await explorer.locator("body").evaluate((body) => ({
      fraction: body.querySelector("#fraction")?.textContent,
      masses: [...body.querySelectorAll("#ingredients b")].map((el) => parseFloat(el.textContent ?? "")),
      range: body.querySelector("#range")?.textContent,
      density: body.querySelector("#density")?.textContent,
    }));
    const where = `surface blend ${i}`;
    assert.equal(state.fraction, (sample.f * 100).toFixed(1) + "%", where + " feed");
    assert.equal(state.masses.length, sample.wt.length, where + " components");
    for (const [j, weight] of sample.wt.entries())
      assert(Math.abs(state.masses[j]! - 100 * weight) <= 0.00501, where + " component " + j);
    assert(Math.abs(state.masses.reduce((a, b) => a + b, 0) - 100) < 0.02, where + " mass balance");
    const interval = (column: number, places: number) => {
      const values = [sample.linear, sample.pchip, sample.corrected].map((row) => row[column]!);
      return Math.min(...values).toFixed(places) + "–" + Math.max(...values).toFixed(places);
    };
    assert.equal(state.range, interval(0, 2), where + " surface tension");
    assert.equal(state.density, interval(1, 1) + " kg/m³", where + " density");
  }
  for (const [i, bars] of [5, 4, 4, 4].entries()) {
    const tab = explorer.locator("#tabs button").nth(i);
    await tab.click();
    assert.equal(await tab.getAttribute("aria-pressed"), "true", `surface comparison ${i} selection`);
    assert.equal(await explorer.locator("#bars .bench").count(), bars, `surface comparison ${i} controls`);
  }
  await page.locator(".st-report summary").click();
  assert((await page.locator(".st-report .nb-prose").innerText()).length > 2000);
}
