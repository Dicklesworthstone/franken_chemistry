// Run with node test_decision_ui.mjs. Add --webkit to check the native menu in WebKit.
import assert from "node:assert/strict";
import { createRequire } from "node:module";

const { chromium, webkit } = createRequire(new URL("../../../web/package.json", import.meta.url))("playwright-core");
const browser = process.argv.includes("--webkit") ? await webkit.launch({ headless: true }) : await chromium.launch({
  channel: "chrome", headless: true, args: ["--disable-gpu", "--renderer-process-limit=1"],
});
const url = new URL("decision.html", import.meta.url).href;
const errors = [];
try {
  for (const width of [1280, 390, 320]) {
    const touch = width < 500;
    const page = await browser.newPage({
      viewport: { width, height: 900 }, hasTouch: touch, isMobile: touch, offline: true, reducedMotion: "reduce",
    });
    page.setDefaultTimeout(10000);
    page.on("request", req => { if (req.url() !== url) errors.push(req.url()); });
    page.on("pageerror", e => errors.push(e.message));
    await page.goto(url);
    // Exact contact with either edge of the target stays open, even for recharge.
    assert.deepEqual(await page.evaluate(() =>
      [true, false].map(night => [[-2,-1],[-1,0],[0,0],[0,1],[1,2]]
        .map(([low,high]) => rangeDecision(low,high,night)))), [
      ["below", "unresolved", "unresolved", "unresolved", "meets"],
      ["reference", "unresolved", "unresolved", "unresolved", "rival"],
    ]);
    const text = id => page.locator("#" + id).innerText();
    const click = selector => touch ? page.locator(selector).tap() : page.locator(selector).click();
    const sample = name => click('.lesson [data-example="' + name + '"]');
    const enter = async (id, value) => {
      const input = page.locator("#" + id);
      await input.fill(value);
      await input.press("Enter");
    };
    const effects = () => page.locator("#effects div").evaluateAll(rows =>
      Object.fromEntries(rows.map(row => [row.dataset.error, row.querySelector("dd").textContent])));
    const precision = () => page.locator("#effects div").evaluateAll(rows =>
      Object.fromEntries(rows.map(row => [row.dataset.error, row.querySelector("dt small")?.textContent])));
    const tryLimit = async (id, original, expected, outcome) => {
      const button = page.locator('#effects [data-error="' + id + '"] button');
      const prior = await text("headline");
      const values = () => page.locator("input[type=number]").evaluateAll(fields =>
        Object.fromEntries(fields.map(field => [field.id, field.value])));
      const before = await values();
      assert.equal(before[id], original);
      assert.ok(await button.isVisible());
      if (touch) await button.tap();
      else await button.press("Enter");
      assert.deepEqual(await values(), { ...before, [id]: expected });
      assert.equal(await text("headline"), outcome);
      assert.ok(await page.locator("#whatIf").isHidden());
      const restore = page.locator("#restoreError");
      assert.ok(await restore.evaluate(el => document.activeElement === el));
      assert.ok((await text("restoreError")).includes(original));
      await fits();
      await click("#zoom");
      assert.ok(await restore.isVisible());
      if (touch) await restore.tap();
      else await restore.press("Enter");
      assert.deepEqual(await values(), before);
      assert.equal(await text("headline"), prior);
      assert.ok(await restore.isHidden());
      assert.ok(await button.evaluate(el => document.activeElement === el));
      await click("#zoom");
    };
    // Probe the real SVG fills at the material coordinates from test_decision.py.
    const regions = points => page.evaluate(samples => {
      const { a, b, c, d, L, R, T, B } = windowScale;
      const layer = selector => document.querySelector("#chart g " + selector);
      return samples.map(([t, h]) => {
        const point = new DOMPoint(L + (100*t-a)/(b-a)*(R-L), B - (10*h-c)/(d-c)*(B-T));
        if (layer('path[fill="#d1ede4"]')?.isPointInFill(point)) return "win";
        if (layer("[data-band]")?.isPointInFill(point)) return "uncertain";
        if (layer('rect[fill="#e1e8f9"]')?.isPointInFill(point)) return "lose";
        if (layer('rect[fill="url(#outside)"]')?.isPointInFill(point)) return "outside";
        throw Error("Unpainted decision region");
      });
    }, points);
    const fits = async () => assert.ok(await page.evaluate(() =>
      document.documentElement.scrollWidth <= innerWidth && document.querySelector("#chart g path") !== null));
    await fits();
    assert.equal(await text("headline"), "Either foam could win");
    assert.match(await text("numbers"), /−0\.137 to \+1\.061 kJ\/m².*±0\.096 kJ\/m²/);
    assert.match(await text("margins"), /0\.323 K/);
    assert.match(await text("margins"), /4\.138 J\/g/);
    if (touch) await click("#whatIf summary");
    assert.ok(await page.locator("#effects").isVisible());
    assert.deepEqual(await effects(), { dt: "The rival wins", dh: "The rival wins" });
    assert.deepEqual(await precision(), { dt: "±0.10 K or less", dh: "±0.7 J/g or less" });
    assert.match(await text("whatIf"), /0\.1 K and 3 J\/g/);
    assert.equal(await page.locator("#effects dt span").count(), 1);
    await tryLimit("dt", "0.20", "0.10", "The rival wins");
    await tryLimit("dh", "2.0", "0.7", "The rival wins");
    // Clicking the action must also work straight from typing. Blur must not replace its target.
    await page.locator("#dt").fill(".19");
    await click('#effects [data-error="dt"] button');
    assert.equal(await text("headline"), "The rival wins");
    await click("#restoreError");
    assert.equal(await page.locator("#dt").inputValue(), "0.19");
    await sample("both");
    for (const [input, last, next] of [["dt", "0.10", "0.11"], ["dh", "0.7", "0.8"]]) {
      await enter(input, last);
      assert.equal(await text("headline"), "The rival wins");
      assert.deepEqual(await precision(), {});
      await enter(input, next);
      assert.equal(await text("headline"), "Either foam could win");
      await sample("both");
    }
    for (const which of ["temp", "heat"]) {
      await sample(which);
      assert.equal(await text("headline"), "The rival wins");
    }
    await sample("peak");
    assert.equal(await text("headline"), "The rival wins");
    assert.match(await text("numbers"), /\+0\.225 to \+0\.919 kJ\/m²/);
    assert.deepEqual(await regions([[23.5, 88], [23.5, 84.2], [23.5, 82]]), ["win", "uncertain", "lose"]);
    await sample("same");
    assert.equal(await text("headline"), "Tied at the center");
    assert.match(await text("numbers"), /−0\.096 to \+0\.096/);
    assert.ok(await page.locator("#whatIf").isHidden());
    await enter("t", "25.41");
    await enter("h", "100.2");
    assert.equal(await text("headline"), "Either foam could win");
    assert.match(await text("numbers"), /−0\.018 kJ\/m².*−0\.114 to \+0\.079/);
    assert.match(await text("constraint"), /allowance alone/);
    assert.ok(await page.locator("#whatIf").isHidden());
    await sample("night");
    assert.equal(await text("headline"), "Recharge is uncertain");
    const limit = await page.locator("#limit").boundingBox();
    assert.ok(limit && limit.height >= 44 && limit.width >= 44, "Recharge target must be at least 44 × 44 px");
    await fits();
    await enter("dh", "0");
    await enter("t", "23.07");
    await enter("h", "95.4");
    assert.equal(await text("headline"), "Recharge is uncertain");
    assert.match(await text("numbers"), /90\.04%.*89\.74% to 90\.35%/);
    await page.locator("#limit").selectOption("800");
    assert.equal(await text("headline"), "Recharge meets the target");
    await enter("s", "8");
    assert.equal(await text("headline"), "Decision withheld");
    await sample("night");
    await enter("dh", "0");
    await enter("t", "22.24");
    await enter("h", "100");
    await enter("dt", "0.89");
    assert.equal(await text("headline"), "Recharge is uncertain");
    // The upper endpoint at 23.13 °C and the 90% crossing must both be visible.
    const closeView = await page.evaluate(() => {
      const frame = document.querySelector('#chart g rect[stroke="#9fb3af"]').getBBox();
      const box = document.querySelector("#chart g rect[stroke-dasharray]").getBBox();
      return {
        fits: box.x >= frame.x && box.x + box.width <= frame.x + frame.width,
        crossing: !!document.querySelector('#chart g path[stroke="#12383b"]'),
      };
    });
    await enter("dt", "0");
    await enter("t", "31.88");
    await enter("h", "103.4");
    await enter("s", "8");
    // The upward edge is nearer than the downward 0.806 K crossing.
    const nearest = await page.locator("#margins div").first().innerText();
    await enter("s", "9");
    assert.equal(await text("headline"), "Check the highlighted input");
    await click('[data-mode="1800"]');
    await fits();
    assert.equal(await text("plotTitle"), "Where the ranking flips");
    await click('[data-mode="recharge"]');
    const returned = {
      value: await page.locator("#s").inputValue(),
      title: await text("plotTitle"), legend: await text("kWin"),
      headline: await text("headline"), paths: await page.locator("#chart path").count(),
    };
    assert.deepEqual({ closeView, nearest, returned }, {
      closeView: { fits: true, crossing: true },
      nearest: "Melting point\n↑ 0.805 K\nRange edge",
      returned: { value: "9", title: "Will it recharge?", legend: "Meets target",
        headline: "Check the highlighted input", paths: 0 },
    });
    await enter("s", "8");
    await fits();
    await sample("both");
    await enter("h", "900");
    await page.locator("#rt").press("ArrowRight");
    assert.equal(await text("headline"), "Check the highlighted input");
    assert.equal(await page.locator("#h").inputValue(), "900");
    assert.equal(await page.locator("#chart path").count(), 0);
    await click('[data-mode="recharge"]');
    assert.equal(await text("plotTitle"), "Will it recharge?");
    assert.equal(await text("kLose"), "Below target");
    assert.equal(await page.locator("#chart path").count(), 0);
    await click('[data-mode="1800"]');
    await enter("h", "113.4");
    assert.equal(await page.locator("#t").inputValue(), "26.20");
    assert.equal(await text("headline"), "Either foam could win");
    await click('[data-mode="28800"]');
    assert.equal(await text("headline"), "The rival wins");
    await click('[data-mode="60"]');
    assert.equal(await text("headline"), "Either foam could win");
    await click("#zoom");
    assert.equal(await text("zoom"), "Close view");
    await fits();
    // These are the same uncertain-reference and freezing cases as the exact calculator.
    assert.deepEqual(await page.evaluate(() =>
      ["drT", "drH", "ds"].filter(id => !document.getElementById(id))), []);
    await sample("reference");
    assert.equal(await text("headline"), "Either foam could win");
    assert.match(await text("numbers"), /\+0\.462 kJ\/m².*−0\.620 to \+1\.529 kJ\/m²/);
    assert.deepEqual(await effects(), { drT: "Either foam could win", drH: "Either foam could win" });
    assert.deepEqual(await precision(), { drT: "Even zero is insufficient", drH: "Even zero is insufficient" });
    assert.equal(await page.locator("#effects button").count(), 0);
    await enter("drT", ".25");
    assert.deepEqual(await effects(), { drT: "Either foam could win", drH: "The rival wins" });
    assert.deepEqual(await precision(), { drT: "Even zero is insufficient", drH: "±0.3 J/g or less" });
    assert.equal(await page.locator('#effects [data-error="drT"] button').count(), 0);
    await tryLimit("drH", "5.0", "0.3", "The rival wins");
    assert.ok(await page.locator("#reference[open] #drH").isVisible());
    assert.ok(await page.locator("#bandKey").isVisible());
    assert.equal(await page.locator("#chart [data-band]").count(), 1);
    assert.deepEqual(await regions([[26.19, 93.4], [26.19, 113.4], [26.19, 133.4]]),
      ["lose", "uncertain", "win"]);
    await fits();
    await enter("drT", "0");
    await enter("drH", "0");
    assert.equal(await text("headline"), "The rival wins");
    assert.ok(await page.locator("#bandKey").isVisible());
    assert.deepEqual(await regions([[25.69, 103.4]]), ["uncertain"]);
    assert.ok(await page.locator("#whatIf").isHidden());
    assert.deepEqual(await effects(), {});
    await enter("drH", "5");
    assert.equal(await text("headline"), "Either foam could win");
    await click("#reference summary");
    assert.match(await text("refStatus"), /5\.0 J\/g/);
    await click("#reference summary");
    await enter("drH", "51");
    assert.equal(await text("headline"), "Check the highlighted input");
    await click('[data-mode="recharge"]');
    assert.ok(await page.locator("#reference").isHidden());
    await fits();
    await click('[data-mode="60"]');
    assert.equal(await page.locator("#drH").inputValue(), "51");
    assert.equal(await text("headline"), "Check the highlighted input");
    assert.equal(await page.locator("#chart path").count(), 0);
    await sample("freezing");
    assert.equal(await text("headline"), "Recharge is uncertain");
    assert.match(await text("numbers"), /91\.08%.*86\.99% to 95\.16%.*±0\.30 percentage points/);
    assert.ok(await page.locator("#chart [data-band]").isVisible());
    assert.deepEqual(await effects(), { ds: "Recharge meets the target" });
    assert.deepEqual(await precision(), { ds: "±0.02 K or less" });
    await tryLimit("ds", "0.10", "0.02", "Recharge meets the target");
    await enter("ds", "0.02");
    assert.equal(await text("headline"), "Recharge meets the target");
    await enter("ds", "0.03");
    assert.equal(await text("headline"), "Recharge is uncertain");
    await enter("ds", "0.10");
    assert.equal(await text("shiftMargin"), "Supercooling ↑ 0.028 K · Decision boundary");
    assert.deepEqual(await regions([[26.90, 100], [27.1, 100], [27.3, 100]]), ["lose", "uncertain", "win"]);
    await click("#zoom");
    assert.deepEqual(await regions([[24.05, 100], [24.11, 100], [31.89, 100], [31.95, 100]]),
      ["outside", "lose", "win", "outside"]);
    await click("#zoom");
    await fits();
    await enter("ds", "0");
    assert.equal(await text("headline"), "Recharge meets the target");
    await enter("dt", "0.02");
    assert.equal(await text("headline"), "Recharge meets the target");
    await enter("ds", "0.02");
    assert.equal(await text("headline"), "Recharge is uncertain");
    assert.deepEqual(await effects(), { dt: "Recharge meets the target", ds: "Recharge meets the target" });
    assert.deepEqual(await precision(), { dt: "Only zero at this step", ds: "Only zero at this step" });
    await tryLimit("ds", "0.02", "0.00", "Recharge meets the target");
    await click('#effects [data-error="dt"] button');
    await enter("dt", "0.02");
    assert.ok(await page.locator("#restoreError").isHidden());
    // Box ends exactly at 20 °C after subtracting the largest shift.
    await enter("t", "24.04");
    assert.equal(await text("headline"), "Recharge falls short");
    await enter("t", "24.03");
    assert.equal(await text("headline"), "Decision withheld");
    await enter("dt", "0");
    await enter("t", "32.68");
    await enter("s", "5");
    await enter("ds", "0.20");
    assert.equal(await text("headline"), "Recharge meets the target");
    await enter("dt", "0.01");
    assert.equal(await text("headline"), "Decision withheld");
    assert.match(await text("numbers"), /32\.685/);
    await enter("s", "8");
    assert.equal(await text("headline"), "Decision withheld");
    assert.match(await text("numbers"), /0–8 K/);
    assert.equal(await page.locator("#chart [data-band]").count(), 0);
    assert.ok(await page.locator("#edgeKey").isVisible());
    assert.ok(await page.locator("#whatIf").isHidden());
    await enter("ds", "-1");
    assert.equal(await text("headline"), "Check the highlighted input");
    await click('[data-mode="1800"]');
    await fits();
    await click('[data-mode="recharge"]');
    assert.equal(await page.locator("#ds").inputValue(), "-1");
    assert.equal(await text("headline"), "Check the highlighted input");
    await sample("both");
    assert.equal(await text("headline"), "Either foam could win");
    await fits();
    await sample("freezing");
    await enter("t", "28");
    await enter("ds", "4");
    assert.equal(await text("headline"), "Recharge is uncertain");
    assert.match(await text("numbers"), /0\.00% to 100\.00%/);
    assert.match(await text("numbers"), /limited to 0–100%/);
    assert.match(await text("guidance"), /only at 28/);
    await enter("t", "28.01");
    assert.equal(await text("headline"), "Decision withheld");
    await page.close();
    console.log("Passed at", width, "CSS pixels");
  }
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
