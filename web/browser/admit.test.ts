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

const styleOf = (out: Locator) =>
  out.evaluate(
    (el) =>
      new Promise<{ border: string; borderStyle: string; bg: string }>((resolve) =>
        requestAnimationFrame(() =>
          requestAnimationFrame(() => {
            const s = getComputedStyle(el);
            resolve({ border: s.borderColor, borderStyle: s.borderStyle, bg: s.backgroundImage });
          }),
        ),
      ),
  );

test("admit distinguishes loading from load failure and keeps controls disabled on error", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.route("**/assets/engine-*.wasm", (route) =>
    route.fulfill({ status: 503, contentType: "text/html", body: "Service Unavailable" }),
  );
  try {
    await page.goto("/#admit", { waitUntil: "domcontentloaded" });
    const ag = page.locator("#fig-admit");
    const out = ag.locator("[data-out]");
    await page.locator('#fig-admit[data-state="error"]').waitFor({ timeout: 20_000 });
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await ag.getAttribute("data-ready")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await ag.locator("#ag-formula").isDisabled()).toBe(true);
    expect(await out.innerText()).toContain("could not load");
    const errorStyle = await styleOf(out);
    expect(errorStyle.border).toContain("251, 191, 36");
    expect(errorStyle.border).not.toContain("110, 231, 183");
  } finally {
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);

test("admit shows distinct loading, refusal, non-green pending edit and admitted recovery", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const requested = deferred();
  const release = deferred();

  await page.route("**/assets/engine-*.wasm", async (route) => {
    requested.resolve();
    await release.promise;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/#admit", { waitUntil: "domcontentloaded" });
    await requested.promise;

    const ag = page.locator("#fig-admit");
    const out = ag.locator("[data-out]");
    const input = ag.locator("#ag-formula");
    await page.locator('#fig-admit[data-state="loading"]').waitFor({ timeout: 20_000 });
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await ag.getAttribute("data-ready")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await input.isDisabled()).toBe(true);
    const loadingStyle = await styleOf(out);
    expect(loadingStyle.border).toContain("92, 200, 255");
    expect(loadingStyle.border).not.toContain("110, 231, 183");

    release.resolve();
    await page.locator("#fig-admit[data-ready]").waitFor({ timeout: 20_000 });
    expect(await ag.getAttribute("data-state")).toBe("admitted");
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await out.locator(".mol-id").first().innerText()).toMatch(/^fchem:admission-receipt:/);
    const admittedStyle = await styleOf(out);
    expect(admittedStyle.border).toContain("110, 231, 183");

    // Refusal via forged interval, then unknown element with honest mode restored.
    await ag.locator('[data-submit="wide"]').click();
    await ag.locator(".refusal-card .rc", { hasText: "FCHEM-CLM-VERIFIER-DENY" }).waitFor({ timeout: 10_000 });
    expect(await ag.getAttribute("data-denied")).toBe("");
    expect(await ag.getAttribute("data-state")).toBe("denied");
    expect(await out.locator(".mol-id").count()).toBe(0);
    const deniedStyle = await styleOf(out);
    expect(deniedStyle.border).toContain("255, 143, 112");

    await ag.locator('[data-submit="honest"]').click();
    await ag.locator('[data-formula="Xx2O"]').click();
    await ag.locator(".refusal-card .rc", { hasText: "FCHEM-ID-UNKNOWN-ELEMENT" }).waitFor({ timeout: 10_000 });
    expect(await ag.getAttribute("data-denied")).toBe("");
    expect(await ag.getAttribute("data-state")).toBe("denied");

    // Pending edit directly after refusal must clear denial and stay non-green until submitted.
    await input.fill("H2O");
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await ag.getAttribute("data-state")).toBe("pending");
    expect(await out.innerText()).toBe("Recompute to check this formula.");
    expect(await out.locator(".mol-id").count()).toBe(0);
    const pendingStyle = await styleOf(out);
    expect(pendingStyle.borderStyle).toBe("dashed");
    expect(pendingStyle.bg).toBe("none");
    expect(pendingStyle.border).not.toContain("110, 231, 183");
    expect(pendingStyle.border).not.toBe(admittedStyle.border);
    expect(pendingStyle.border).not.toBe(deniedStyle.border);
    expect(pendingStyle.border).not.toBe(loadingStyle.border);

    // Submitting recovers a live K-VER receipt and green admitted styling.
    await input.press("Enter");
    await out.locator(".mol-id").first().waitFor({ timeout: 10_000 });
    expect(await ag.getAttribute("data-denied")).toBeNull();
    expect(await ag.getAttribute("data-state")).toBe("admitted");
    expect(await out.innerText()).toContain("Verified · admitted");
    expect(await ag.locator(".ag-value").innerText()).toMatch(/^18\.01\d+–18\.01\d+/);
    const recoveredStyle = await styleOf(out);
    expect(recoveredStyle.border).toBe(admittedStyle.border);
  } finally {
    release.resolve();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);
