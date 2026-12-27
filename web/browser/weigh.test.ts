import { expect, test } from "bun:test";
import type { Locator } from "playwright-core";
import { onSite } from "./site";

function deferred() {
  let resolve!: () => void;
  const promise = new Promise<void>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

const borderOf = (out: Locator) =>
  out.evaluate(
    (el) =>
      new Promise<string>((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(() => resolve(getComputedStyle(el).borderColor))),
      ),
  );

// fc-bd-001-ugs94: the browser restores a slider before the figure mounts, and the first verdict once described the
// default 60 mg instead of the reading on screen.
test("weigh clears stale green output while loading a restored reading and styles joint, alone and ok distinctly", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const requested = deferred();
  const release = deferred();

  await page.route("**/assets/engine-*.wasm", async (route) => {
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/", { waitUntil: "domcontentloaded" });
    await requested.promise;
    const weigh = page.locator("#fig-weigh");
    const out = weigh.locator("[data-out]");
    const input = weigh.locator('[data-range="water"] input');
    expect(await weigh.getAttribute("data-ready")).toBeNull();
    await input.evaluate((el: HTMLInputElement) => {
      el.value = "61";
    });
    await weigh.scrollIntoViewIfNeeded();
    await page.locator('#fig-weigh[data-outcome="loading"]').waitFor({ timeout: 20_000 });
    expect(await weigh.getAttribute("data-ready")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.061");
    expect(await out.innerText()).toContain("Loading");
    expect(await out.innerText()).not.toContain("Consistent");
    const loadingBorder = await borderOf(out);
    expect(loadingBorder).not.toContain("110, 231, 183");

    release.resolve();
    await page.locator("#fig-weigh[data-ready]").waitFor({ timeout: 20_000 });
    expect(await weigh.getAttribute("data-outcome")).toBe("joint");
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.061");
    const jointBorder = await borderOf(out);
    expect(jointBorder).toContain("255, 143, 112");
    expect(jointBorder).not.toContain("110, 231, 183");

    await input.evaluate((el: HTMLInputElement) => {
      el.value = "78";
      el.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(await weigh.getAttribute("data-outcome")).toBe("alone");
    const aloneBorder = await borderOf(out);
    expect(aloneBorder).toContain("255, 143, 112");

    await input.evaluate((el: HTMLInputElement) => {
      el.value = "60";
      el.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(await weigh.getAttribute("data-outcome")).toBe("ok");
    const okBorder = await borderOf(out);
    expect(okBorder).toContain("110, 231, 183");
    expect(okBorder).not.toBe(loadingBorder);
    expect(okBorder).not.toBe(jointBorder);
    await input.focus();
    await input.evaluate((el: HTMLInputElement) => { el.value = "61"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await input.evaluate(el => document.activeElement === el)).toBe(true);
    expect(await weigh.getAttribute("data-outcome")).toBe("joint");
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.061");
    expect(await weigh.locator('[data-range="water"] output').innerText()).toBe("0.061 g");
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("weigh clears the static verdict on failure and uses the restored reading on keyboard retry", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const fail = deferred();
  let recover = false;
  const release = deferred();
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
    await page.goto("/#weigh", { waitUntil: "domcontentloaded" });
    const weigh = page.locator("#fig-weigh");
    const out = weigh.locator("[data-out]");
    await weigh.scrollIntoViewIfNeeded();
    await weigh.locator('[data-out][aria-busy="true"]').waitFor({ timeout: 20_000 });
    const input = weigh.locator('[data-range="water"] input');
    // Restoring the unchanged record may keep the server's verdict while loading.
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await input.inputValue()).toBe("60");
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.06");
    expect(await out.innerText()).toContain("Consistent");
    await input.evaluate((el: HTMLInputElement) => { el.value = "61"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await weigh.getAttribute("data-outcome")).toBe("loading");
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.061");
    expect(await out.innerText()).toContain("Loading");
    expect(await out.innerText()).not.toContain("Consistent");
    fail.resolve();
    await page.locator('#fig-weigh[data-outcome="refused"]').waitFor({ timeout: 20_000 });
    expect(await weigh.getAttribute("data-ready")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await input.isDisabled()).toBe(true);
    expect(await out.innerText()).toContain("could not load");
    expect(await out.innerText()).not.toContain("Consistent");
    const refusedBorder = await borderOf(out);
    expect(refusedBorder).toContain("255, 143, 112");
    expect(refusedBorder).not.toContain("110, 231, 183");

    // A restore in the failed state and a late input event must preserve retry.
    await input.evaluate((el: HTMLInputElement) => { el.value = "60"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.06");
    expect(await weigh.getAttribute("data-outcome")).toBe("refused");
    await input.evaluate((el: HTMLInputElement) => {
      el.value = "61";
      el.dispatchEvent(new Event("input", { bubbles: true }));
    });
    const retry = out.locator("[data-retry]");
    expect(await retry.count()).toBe(1);
    await retry.evaluate((el) => el.setAttribute("data-old", ""));
    await retry.press("Enter");
    await out.locator("[data-retry]:not([data-old])").waitFor({ timeout: 20_000 });
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await weigh.getAttribute("data-ready")).toBeNull();
    recover = true;
    await retry.press("Enter");
    await page.locator('#fig-weigh[data-outcome="loading"]').waitFor({ timeout: 20_000 });
    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await retry.count()).toBe(0);

    // A history restoration can update the actual slider without firing another event.
    await input.evaluate((el: HTMLInputElement) => { el.value = "78"; });
    release.resolve();
    await page.locator("#fig-weigh[data-ready]").waitFor({ timeout: 20_000 });
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await input.isDisabled()).toBe(false);
    expect(await input.evaluate((el) => document.activeElement === el)).toBe(true);
    expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.078");
    expect(await weigh.getAttribute("data-outcome")).toBe("alone");
    await input.fill("60");
    expect(await weigh.getAttribute("data-outcome")).toBe("ok");
  } finally {
    fail.resolve();
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);
