import { expect, test } from "bun:test";
import { onSite } from "./site";

function deferred() {
  let resolve!: () => void;
  const promise = new Promise<void>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

test("hero keeps button clicks and slider moves made while the real WASM request is held", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const requested = deferred();
  const release = deferred();
  let wasmRequests = 0;

  await page.route("**/assets/engine-*.wasm", async (route) => {
    wasmRequests++;
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/", { waitUntil: "domcontentloaded" });
    await requested.promise;

    const hero = page.locator("#fig-hero");
    await hero.locator('[data-range="water"] input[aria-valuetext]').waitFor({ timeout: 20_000 });
    expect(await hero.getAttribute("data-ready")).toBeNull();

    const mdi = hero.getByRole("button", { name: "Polymeric MDI" });
    const dry = hero.getByRole("button", { name: "Leave the water out" });
    await mdi.click();
    await dry.click();
    expect(await mdi.getAttribute("aria-pressed")).toBe("true");
    expect(await dry.getAttribute("aria-pressed")).toBe("true");
    await hero.locator('[data-range="water"] input').fill("0.5");
    await hero.locator('[data-range="index"] input').fill("95");
    expect(await hero.locator('[data-range="water"] output').textContent()).toBe("0.5 g");
    expect(await hero.locator('[data-range="index"] output').textContent()).toBe("95");
    expect(await hero.locator("[data-iv]").count()).toBe(0);
    expect(await hero.locator("[data-out]").getAttribute("aria-busy")).toBe("true");

    release.resolve();
    await page.locator("#fig-hero[data-ready]").waitFor({ timeout: 20_000 });

    expect(wasmRequests).toBe(1);
    expect(await mdi.getAttribute("aria-pressed")).toBe("true");
    expect(await dry.getAttribute("aria-pressed")).toBe("true");
    expect(await hero.getAttribute("data-refused")).toBe("");
    expect(await hero.locator("[data-refusal] [data-code]").textContent()).toBe("FCHEM-ID-MISSING-AXIS");
    expect(await hero.locator('[data-pin="iso"] span').textContent()).toBe("Polymeric MDI to weigh");

    // Re-enabling water after ready uses the pre-load Polymeric MDI choice and slider values.
    await dry.click();
    expect(await hero.getAttribute("data-refused")).toBeNull();
    expect(await hero.locator('[data-n="iso"]').getAttribute("data-iv")).toBe(
      "61225785839/3234341040 128204287216/6266535765",
    );
    expect(await hero.locator('[data-n="iso"]').textContent()).toBe("18.9–20.5");
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("foam clears its dose on a failed download and recovers on keyboard retry", () => onSite(async (page) => {
  const release = deferred();
  const fail = deferred();
  let recover = false;
  await page.route("**/assets/engine-*.wasm", async (route) => {
    if (!recover) {
      await fail.promise;
      if (!page.isClosed()) await route.fulfill({ status: 503, body: "Service Unavailable" }).catch(() => {});
      return;
    }
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });
  try {
    await page.goto("/", { waitUntil: "domcontentloaded" });
    const hero = page.locator("#fig-hero");
    const out = hero.locator("[data-out]");
    const retry = out.locator("[data-retry]");
    const water = hero.locator('[data-range="water"] input');
    await hero.locator('[data-out][aria-busy="true"]').waitFor({ timeout: 20_000 });
    await water.fill("0.8");
    expect(await hero.locator("[data-iv]").count()).toBe(0);
    fail.resolve();
    await retry.waitFor({ timeout: 20_000 });
    expect(await hero.getAttribute("data-ready")).toBeNull();
    expect(await hero.getAttribute("data-status")).toBeNull();
    expect(await hero.locator("[data-iv], .noscript").count()).toBe(0);
    const polyol = hero.locator('[data-pin="polyol"]');
    expect(await polyol.locator("b").textContent()).toBe("100 g");
    expect(await hero.locator("[data-ok]").isVisible()).toBe(false);
    expect(await water.isDisabled()).toBe(true);
    expect(await out.getAttribute("aria-busy")).toBeNull();

    await retry.evaluate((el) => el.setAttribute("data-old", ""));
    await retry.press("Enter");
    await out.locator("[data-retry]:not([data-old])").waitFor({ timeout: 20_000 });
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);

    recover = true;
    await page.keyboard.press("Enter");
    await hero.locator('[data-out][aria-busy="true"]').waitFor({ timeout: 20_000 });
    expect(await retry.count()).toBe(0);
    expect(await hero.locator("[data-iv]").count()).toBe(0);
    // Form restoration can change a value without an input event.
    await water.evaluate((el: HTMLInputElement) => { el.value = "0.5"; });
    release.resolve();
    await page.locator("#fig-hero[data-ready]").waitFor({ timeout: 20_000 });
    expect(await water.isDisabled()).toBe(false);
    expect(await hero.locator('[data-range="water"] output').textContent()).toBe("0.5 g");
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await hero.locator("[data-retry], .noscript").count()).toBe(0);
    const selected = hero.locator('[data-seg="iso"] [aria-pressed="true"]');
    expect(await selected.evaluate((el) => document.activeElement === el)).toBe(true);
    await hero.getByRole("button", { name: "Polymeric MDI" }).click();
    await hero.locator('[data-range="index"] input').fill("95");
    expect(await hero.locator('[data-n="iso"]').textContent()).toBe("18.9–20.5");
    expect(await hero.locator(".receipts [data-iv]").count()).toBeGreaterThan(0);
    expect(await polyol.locator("b").textContent()).toBe("100 g");
    expect(await polyol.locator("em").textContent()).toBe("Input");

    // Post-ready pageshow: unchanged restore preserves focus and volatile buttons; silent slider restore recomputes.
    const mdi = hero.getByRole("button", { name: "Polymeric MDI" });
    const dry = hero.getByRole("button", { name: "Leave the water out" });
    const index = hero.locator('[data-range="index"] input');
    const dose = hero.locator('[data-n="iso"]');
    await dry.focus();
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await dry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await mdi.getAttribute("aria-pressed")).toBe("true");
    expect(await dry.getAttribute("aria-pressed")).toBe("false");
    expect(await dose.textContent()).toBe("18.9–20.5");

    await water.evaluate((el: HTMLInputElement) => { el.value = "3.5"; });
    await index.evaluate((el: HTMLInputElement) => { el.value = "105"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await hero.locator('[data-range="water"] output').textContent()).toBe("3.5 g");
    expect(await hero.locator('[data-range="index"] output').textContent()).toBe("105");
    expect(await hero.locator('[data-pin="water"] b').textContent()).toBe("3.5 g");
    expect(await mdi.getAttribute("aria-pressed")).toBe("true");
    expect(await dry.evaluate((el) => document.activeElement === el)).toBe(true);
    const restoredDose = await dose.textContent();
    const restoredIv = await dose.getAttribute("data-iv");
    expect(restoredDose).not.toBe("18.9–20.5");
    expect(restoredIv).toBeTruthy();

    // Matches handler-driven input events for the same controls, and silent restore back matches the known reading.
    await water.evaluate((el) => el.dispatchEvent(new Event("input", { bubbles: true })));
    await index.evaluate((el) => el.dispatchEvent(new Event("input", { bubbles: true })));
    expect(await dose.textContent()).toBe(restoredDose);
    expect(await dose.getAttribute("data-iv")).toBe(restoredIv);

    await water.evaluate((el: HTMLInputElement) => { el.value = "0.5"; });
    await index.evaluate((el: HTMLInputElement) => { el.value = "95"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await hero.locator('[data-range="water"] output').textContent()).toBe("0.5 g");
    expect(await hero.locator('[data-range="index"] output').textContent()).toBe("95");
    expect(await dose.textContent()).toBe("18.9–20.5");
    expect(await dose.getAttribute("data-iv")).toBe(
      "61225785839/3234341040 128204287216/6266535765",
    );
  } finally {
    fail.resolve();
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("GPC keeps button clicks and slider moves made while the real WASM request is held", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const requested = deferred();
  const release = deferred();
  let wasmRequests = 0;

  await page.route("**/assets/engine-*.wasm", async (route) => {
    wasmRequests++;
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/#gpc", { waitUntil: "domcontentloaded" });
    await requested.promise;

    const gpc = page.locator("#fig-gpc");
    await gpc.locator('[data-range="peak"] input[aria-valuetext]').waitFor({ timeout: 20_000 });
    expect(await gpc.getAttribute("data-ready")).toBeNull();

    // Restoring a form may change input.value without dispatching input.
    // An unchanged restore keeps the published result. A changed one
    // must not pair a new slider label with the old molar masses.
    const readings = gpc.locator("[data-out] .gpc-read");
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await readings.count()).toBeGreaterThan(0);
    await gpc.locator('[data-range="peak"] input').evaluate((el: HTMLInputElement) => { el.value = "4.9"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await readings.count()).toBe(0);
    expect(await gpc.locator("[data-out]").textContent()).toContain("Loading the molar-mass calculator");
    expect(await gpc.locator('[data-range="peak"] output').textContent()).toBe("79,433 g/mol");
    expect(await gpc.getAttribute("data-ready")).toBeNull();

    const weight = gpc.getByRole("button", { name: "Weight fractions" });
    const uncalibrated = gpc.getByRole("button", { name: "Not stated" });
    await gpc.locator('[data-range="peak"] input').fill("5.1");
    await weight.click();
    await uncalibrated.click();
    expect(await gpc.locator('[data-range="peak"] output').textContent()).toBe("125,893 g/mol");
    expect(await weight.getAttribute("aria-pressed")).toBe("true");
    expect(await uncalibrated.getAttribute("aria-pressed")).toBe("true");

    release.resolve();
    await page.locator("#fig-gpc[data-ready]").waitFor({ timeout: 20_000 });

    expect(wasmRequests).toBe(1);
    expect(await gpc.locator('[data-range="peak"] output').textContent()).toBe("125,893 g/mol");
    expect(await weight.getAttribute("aria-pressed")).toBe("true");
    expect(await uncalibrated.getAttribute("aria-pressed")).toBe("true");
    expect(await gpc.getAttribute("data-refused")).toBe("");

    // Switching calibration after ready preserves the pre-load weight basis and 5.1 peak.
    await gpc.getByRole("button", { name: "Light scattering" }).click();
    expect(await gpc.getAttribute("data-refused")).toBeNull();
    const out = await gpc.locator("[data-out]").innerText();
    expect(out).toContain("Exact · weight basis");
    expect(out).toContain("14804000000/116281");
    expect(out).not.toContain("49518500/939");
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("console recovers from HTTP 503 and renders only the latest submitted input once", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  let phase: "fail" | "defer" = "fail";
  let deferredRequests = 0;
  const requested = deferred();
  const release = deferred();

  await page.route("**/assets/engine-*.wasm", async (route) => {
    if (phase === "fail") {
      await route.fulfill({
        status: 503,
        contentType: "text/html",
        body: "Service Unavailable",
      });
      return;
    }
    deferredRequests++;
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/#try", { waitUntil: "domcontentloaded" });
    const section = page.locator("#try");
    const input = section.locator("#cx-input");
    const raw = section.locator("[data-raw]");

    await section.locator(".noscript").waitFor({ timeout: 20_000 });
    expect(await section.getAttribute("data-ready")).toBeNull();

    // Silent form restoration during initial failure clears stale SSR card, raw JSON and chip selection.
    await input.evaluate((el: HTMLInputElement) => { el.value = "N2O"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await section.locator("[data-card]").textContent()).toBe("");
    expect(await raw.textContent()).toBe("");
    expect(await section.locator('button[data-input][aria-pressed="true"]').count()).toBe(0);
    expect(await section.locator(".noscript").count()).toBe(1);

    // Record every real DOM render written into [data-card] once recovery begins.
    await section.locator("[data-card]").evaluate((card) => {
      const state = { renders: 0 };
      (window as unknown as { __consoleCardState?: { renders: number } }).__consoleCardState = state;
      new MutationObserver((records) => {
        for (const record of records) {
          if (record.addedNodes.length > 0) state.renders++;
        }
      }).observe(card, { childList: true });
    });

    phase = "defer";
    await input.fill("CCO");
    await input.press("Enter");
    await requested.promise;

    // Supersede CCO with H2O and duplicate CO2 submissions while the real WASM fetch is held.
    await input.fill("H2O");
    await input.press("Enter");
    await input.fill("CO2");
    await input.press("Enter");
    await input.press("Enter");

    const beforeRelease = await page.evaluate(
      () => (window as unknown as { __consoleCardState?: { renders: number } }).__consoleCardState?.renders ?? -1,
    );
    expect(beforeRelease).toBe(0);

    release.resolve();
    await raw.locator(".cx-call").filter({ hasText: "fc_admit" }).waitFor({ state: "attached", timeout: 20_000 });
    await page.locator("#try[data-ready]").waitFor({ timeout: 20_000 });

    expect(deferredRequests).toBe(1);
    expect(await section.locator(".noscript").count()).toBe(0);
    expect(await section.locator("[data-say]").textContent()).toBe("CO2: molar mass 44.0076–44.0112 g/mol.");
    expect(await raw.textContent()).toContain('"canonical":"CO2"');
    expect(await raw.textContent()).not.toContain("C2H6O");

    const afterRelease = await page.evaluate(
      () => (window as unknown as { __consoleCardState?: { renders: number } }).__consoleCardState?.renders ?? -1,
    );
    expect(afterRelease).toBe(1);

    // Post-ready pageshow: unchanged restore keeps CO2; changed restore clears CO2 without another WASM fetch.
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(deferredRequests).toBe(1);
    expect(await section.locator("[data-say]").textContent()).toBe("CO2: molar mass 44.0076–44.0112 g/mol.");
    expect(await raw.textContent()).toContain('"canonical":"CO2"');

    await input.evaluate((el: HTMLInputElement) => { el.value = "N2O"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(deferredRequests).toBe(1);
    expect(await section.locator("[data-say]").textContent()).not.toContain("CO2");
    expect(await raw.textContent()).not.toContain('"canonical":"CO2"');
    expect(await section.locator("[data-card]").textContent()).not.toContain("CO2");
    expect(await section.locator('button[data-input][aria-pressed="true"]').count()).toBe(0);
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("balancer recovers from HTTP 503 on explicit keyboard retry without losing restored edits", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => {
    const restore = new MutationObserver(() => {
      const lhs = document.querySelector<HTMLInputElement>("#fig-balance [name=lhs]");
      const rhs = document.querySelector<HTMLInputElement>("#fig-balance [name=rhs]");
      if (!lhs || !rhs) return;
      restore.disconnect();
      lhs.value = "2 H2 + O2";
      rhs.value = "2 H2O";
    });
    restore.observe(document, { childList: true, subtree: true });
  });

  let phase: "fail" | "defer" = "fail";
  let retryRequests = 0;
  const requested = deferred();
  const release = deferred();

  await page.route("**/assets/engine-*.wasm", async (route) => {
    if (phase === "fail") {
      await route.fulfill({ status: 503, contentType: "text/html", body: "Service Unavailable" });
      return;
    }
    retryRequests++;
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/#balance", { waitUntil: "load" });
    const bal = page.locator("#fig-balance");
    const lhs = bal.locator('[name="lhs"]');
    const rhs = bal.locator('[name="rhs"]');
    const out = bal.locator("[data-out]");
    const retry = bal.locator("[data-retry]");

    await page.locator('#fig-balance[data-state="error"]').waitFor({ timeout: 20_000 });
    await retry.waitFor({ timeout: 20_000 });
    expect(await bal.getAttribute("data-ready")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await bal.locator(".noscript").count()).toBe(0);
    expect(await lhs.isDisabled()).toBe(true);
    expect(await rhs.isDisabled()).toBe(true);
    expect(await bal.locator('[data-bal-form] button[type="submit"]').isDisabled()).toBe(true);
    expect(await bal.locator("[data-reaction]:enabled").count()).toBe(0);
    expect(await lhs.inputValue()).toBe("2 H2 + O2");
    expect(await rhs.inputValue()).toBe("2 H2O");
    expect(await bal.locator("[data-raw]").textContent()).toBe("");
    expect(retryRequests).toBe(0);

    // A repeated outage must replace the first retry button, keep focus, and
    // leave exactly one action. Two clicks on the old button cannot race.
    await retry.focus();
    expect(await retry.evaluate((element) => {
      const button = element as HTMLButtonElement;
      button.dataset.firstAttempt = "";
      button.click();
      button.click();
      return button.disabled;
    })).toBe(true);
    await bal.locator("[data-retry]:not([data-first-attempt])").waitFor({ timeout: 20_000 });
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await bal.getAttribute("data-ready")).toBeNull();
    expect(await bal.locator(".noscript").count()).toBe(0);
    expect(await lhs.inputValue()).toBe("2 H2 + O2");
    expect(await rhs.inputValue()).toBe("2 H2O");

    // Silent lhs restoration during error must keep the retry button and its focus intact.
    await lhs.evaluate((el: HTMLInputElement) => { el.value = "H2 + O2"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await bal.getAttribute("data-state")).toBe("error");
    expect(await lhs.inputValue()).toBe("H2 + O2");
    await lhs.evaluate((el: HTMLInputElement) => { el.value = "2 H2 + O2"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await lhs.inputValue()).toBe("2 H2 + O2");

    phase = "defer";
    await retry.focus();
    await page.keyboard.press("Enter");
    await page.locator('#fig-balance[data-state="loading"]').waitFor({ timeout: 20_000 });
    await requested.promise;

    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await bal.getAttribute("data-ready")).toBeNull();
    expect(await retry.count()).toBe(0);

    release.resolve();
    await page.locator("#fig-balance[data-ready]").waitFor({ timeout: 20_000 });

    expect(retryRequests).toBe(1);
    expect(await bal.getAttribute("data-state")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await bal.locator(".noscript").count()).toBe(0);
    expect(await lhs.isDisabled()).toBe(false);
    expect(await rhs.isDisabled()).toBe(false);
    expect(await lhs.inputValue()).toBe("2 H2 + O2");
    expect(await rhs.inputValue()).toBe("2 H2O");
    expect(await bal.locator("[data-action]").textContent()).toBe("Check");
    expect(await lhs.evaluate((el) => document.activeElement === el)).toBe(true);

    await lhs.press("Enter");
    await bal.locator(".bal-cert").waitFor({ timeout: 10_000 });
    expect(await bal.locator("[data-raw]").textContent()).toContain("fchem.conservation.v1");
    expect(await bal.locator(".ledger b").allTextContents()).toEqual(["4", "4", "2", "2"]);

    // Post-ready pageshow: unchanged restore preserves the certificate and pressed preset; changed restore prompts submit.
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await bal.locator(".bal-cert").count()).toBe(1);
    expect(await bal.locator("[data-raw]").textContent()).toContain("fchem.conservation.v1");
    expect(await bal.locator(".ledger b").allTextContents()).toEqual(["4", "4", "2", "2"]);

    const preset = bal.locator("[data-reaction]").first();
    await preset.click();
    expect(await preset.getAttribute("aria-pressed")).toBe("true");
    expect(await bal.locator(".bal-cert").count()).toBe(1);
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await preset.getAttribute("aria-pressed")).toBe("true");
    expect(await bal.locator(".bal-cert").count()).toBe(1);

    await lhs.evaluate((el: HTMLInputElement) => { el.value = `${el.value} + N2`; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await bal.locator(".bal-cert").count()).toBe(0);
    expect(await bal.locator("[data-raw]").textContent()).toBe("");
    expect(await bal.locator('[data-reaction][aria-pressed="true"]').count()).toBe(0);
    expect(await out.textContent()).toContain("Submit the edited reaction");
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("admit recovers from HTTP 503 on explicit keyboard retry without duplicate errors or losing restored input", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => {
    const restore = new MutationObserver(() => {
      const input = document.querySelector<HTMLInputElement>("#ag-formula");
      if (!input) return;
      restore.disconnect();
      input.value = "H2O";
    });
    restore.observe(document, { childList: true, subtree: true });
  });

  let phase: "fail" | "defer" = "fail";
  let retryRequests = 0;
  const requested = deferred();
  const release = deferred();

  await page.route("**/assets/engine-*.wasm", async (route) => {
    if (phase === "fail") {
      await route.fulfill({ status: 503, contentType: "text/html", body: "Service Unavailable" });
      return;
    }
    retryRequests++;
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/#admit", { waitUntil: "load" });
    const ag = page.locator("#fig-admit");
    const input = ag.locator("#ag-formula");
    const out = ag.locator("[data-out]");
    const retry = ag.locator("[data-retry]");

    await page.locator('#fig-admit[data-state="error"]').waitFor({ timeout: 20_000 });
    await retry.waitFor({ timeout: 20_000 });
    expect(await ag.getAttribute("data-ready")).toBeNull();
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await ag.locator(".noscript").count()).toBe(0);
    expect(await input.isDisabled()).toBe(true);
    expect(await ag.locator("[data-formula]:enabled, [data-submit]:enabled").count()).toBe(0);
    expect(await input.inputValue()).toBe("H2O");
    expect(retryRequests).toBe(0);

    // Silent input restoration during error must keep the retry button focused without extra requests.
    await retry.focus();
    await input.evaluate((el: HTMLInputElement) => { el.value = "CO2"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await ag.getAttribute("data-state")).toBe("error");
    expect(retryRequests).toBe(0);
    await input.evaluate((el: HTMLInputElement) => { el.value = "H2O"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(retryRequests).toBe(0);

    phase = "defer";
    await page.keyboard.press("Enter");
    await page.locator('#fig-admit[data-state="loading"]').waitFor({ timeout: 20_000 });
    await requested.promise;

    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await ag.getAttribute("data-ready")).toBeNull();
    expect(await retry.count()).toBe(0);

    release.resolve();
    await page.locator("#fig-admit[data-ready]").waitFor({ timeout: 20_000 });

    expect(retryRequests).toBe(1);
    expect(await ag.getAttribute("data-state")).toBe("admitted");
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await ag.locator(".noscript").count()).toBe(0);
    expect(await input.isDisabled()).toBe(false);
    expect(await input.inputValue()).toBe("H2O");
    expect(await input.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await out.locator(".mol-id").first().innerText()).toMatch(/^fchem:admission-receipt:/);
    expect(await ag.locator(".ag-value").innerText()).toMatch(/^18\.01\d+–18\.01\d+/);
    expect(await ag.locator('[data-passes="2"]').count()).toBe(1);

    await ag.locator('[data-submit="wide"]').click();
    await ag.locator(".refusal-card .rc", { hasText: "FCHEM-CLM-VERIFIER-DENY" }).waitFor({ timeout: 10_000 });
    expect(await ag.getAttribute("data-state")).toBe("denied");
    expect(await out.locator(".mol-id").count()).toBe(0);

    // Post-ready pageshow: unchanged restore preserves last verdict and pressed chip; changed restore clears them.
    const chip = ag.locator("[data-formula]").first();
    await chip.click();
    expect(await chip.getAttribute("aria-pressed")).toBe("true");
    expect(await ag.getAttribute("data-state")).toBe("denied");
    expect(await out.locator(".refusal-card").count()).toBe(1);
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await ag.getAttribute("data-state")).toBe("denied");
    expect(await ag.getAttribute("data-denied")).toBe("");
    expect(await out.locator(".refusal-card").count()).toBe(1);
    expect(await chip.getAttribute("aria-pressed")).toBe("true");
    expect(retryRequests).toBe(1);

    await input.evaluate((el: HTMLInputElement) => { el.value = el.value === "CO2" ? "N2O" : "CO2"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await ag.getAttribute("data-state")).toBe("pending");
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await out.textContent()).toBe("Recompute to check this formula.");
    expect(await out.locator(".refusal-card").count()).toBe(0);
    expect(await ag.locator('[data-formula][aria-pressed="true"]').count()).toBe(0);
    expect(retryRequests).toBe(1);
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("molecules intercepts pre-load submit, keeps preset edits across 503s and recovers on keyboard retry", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  let phase: "hold-fail" | "fail" | "defer" = "hold-fail", retryRequests = 0, record = false;
  const firstReq = deferred(), releaseFirst = deferred(), retryReq = deferred(), releaseRetry = deferred();
  const requests: { method: string; url: string; body: string; headers: string }[] = [];
  page.on("request", (req) => {
    if (record) requests.push({ method: req.method(), url: req.url(), body: req.postData() ?? "", headers: JSON.stringify(req.headers()) });
  });
  await page.route("**/assets/engine-*.wasm", async (route) => {
    if (phase === "hold-fail") {
      firstReq.resolve();
      await releaseFirst.promise;
      if (!page.isClosed()) await route.fulfill({ status: 503, body: "Service Unavailable" }).catch(() => {});
      return;
    }
    if (phase === "fail") { await route.fulfill({ status: 503, body: "Service Unavailable" }); return; }
    retryRequests++;
    retryReq.resolve();
    await releaseRetry.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });
  try {
    await page.goto("/#molecules", { waitUntil: "domcontentloaded" });
    const mol = page.locator("#fig-molecules"), input = mol.locator("#mol-input");
    const card = mol.locator("[data-card]"), retry = card.locator("[data-retry]"), caffeine = mol.locator('[data-mol="caffeine"]');
    await mol.scrollIntoViewIfNeeded();
    await page.locator('#fig-molecules[data-state="loading"]').waitFor({ timeout: 20_000 });
    await firstReq.promise;
    record = true;
    await input.fill("CCO");
    expect(await card.innerText()).not.toContain("Exact identity");
    expect(await mol.locator("[data-iv]").count()).toBe(0);
    await input.press("Enter");
    expect(new URL(page.url()).search).toBe("");
    await caffeine.click();
    const chosen = await input.inputValue();
    expect(chosen).toContain("Cn1cnc2");
    expect(await caffeine.getAttribute("aria-pressed")).toBe("true");
    phase = "fail"; releaseFirst.resolve();
    await page.locator('#fig-molecules[data-state="error"]').waitFor({ timeout: 20_000 });
    expect(await retry.count()).toBe(1);
    expect(await mol.locator(".noscript, [data-iv]").count()).toBe(0);
    expect(await mol.locator("#mol-input:enabled, [data-mol]:enabled, [data-mol-form] button:enabled").count()).toBe(0);
    await retry.evaluate((el) => el.setAttribute("data-old", ""));
    await retry.press("Enter");
    await card.locator("[data-retry]:not([data-old])").waitFor({ timeout: 20_000 });
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    await input.evaluate((el: HTMLInputElement) => { el.value = "CC"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await mol.getAttribute("data-state")).toBe("error");
    expect(retryRequests).toBe(0);
    await input.evaluate((el: HTMLInputElement, value: string) => { el.value = value; }, chosen);
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    phase = "defer";
    await page.keyboard.press("Enter");
    await page.locator('#fig-molecules[data-state="loading"]').waitFor({ timeout: 20_000 });
    await retryReq.promise;
    expect(await input.isDisabled()).toBe(true);
    for (const value of ["CC", chosen]) {
      await input.evaluate((el: HTMLInputElement, text: string) => { el.value = text; }, value);
      await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
      expect(await card.getAttribute("aria-busy")).toBe("true");
      expect(await card.textContent()).toBe("Loading the molecule reader…");
      expect(await caffeine.getAttribute("aria-pressed")).toBe(String(value === chosen));
    }
    releaseRetry.resolve();
    await page.locator("#fig-molecules[data-ready]").waitFor({ timeout: 20_000 });
    expect(retryRequests).toBe(1);
    expect(await mol.locator(".noscript").count()).toBe(0);
    expect(await input.isDisabled()).toBe(false);
    expect(await input.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await caffeine.getAttribute("aria-pressed")).toBe("true");
    expect(await card.locator(".mol-formula").textContent()).toBe("C8H10N4O2");
    expect(await mol.locator(".spell").isVisible()).toBe(true);
    const beforePageshow = requests.length;
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await caffeine.getAttribute("aria-pressed")).toBe("true");
    expect(await card.locator(".mol-formula").textContent()).toBe("C8H10N4O2");
    expect(await mol.locator(".spell").isVisible()).toBe(true);
    expect(requests.length).toBe(beforePageshow);

    await input.evaluate((el: HTMLInputElement) => { el.value = "CC"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await card.textContent()).toBe("Read the edited SMILES to see its identity.");
    expect(await card.locator(".mol-formula").count()).toBe(0);
    expect(await mol.locator(".spell").isVisible()).toBe(false);
    expect(await mol.locator('[data-mol][aria-pressed="true"]').count()).toBe(0);
    expect(requests.length).toBe(beforePageshow);
    expect(retryRequests).toBe(1);
    const origin = new URL(page.url()).origin;
    expect(requests.some((r) => /\/assets\/engine-.*\.wasm$/.test(new URL(r.url).pathname))).toBe(true);
    for (const r of requests) {
      const parsed = new URL(r.url);
      expect(r.method).toBe("GET");
      expect(parsed.protocol === "data:" || parsed.origin === origin).toBe(true);
      expect(r.body).toBe("");
      for (const token of ["CCO", chosen, encodeURIComponent(chosen)]) {
        expect(r.url).not.toContain(token);
        expect(r.headers).not.toContain(token);
        expect(r.body).not.toContain(token);
      }
    }
  } finally {
    record = false; releaseFirst.resolve(); releaseRetry.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);
