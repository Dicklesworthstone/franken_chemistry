import { expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { onSite } from "./site";

test("GPC decisions and local downloads follow the visible records through edits and refusals", async () => {
  await onSite(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#gpc");
    const figure = page.locator("#fig-gpc");
    await figure.scrollIntoViewIfNeeded();
    const summary = figure.locator(".gpc-edit summary");
    await summary.focus();
    await summary.press("Enter");
    const a = figure.locator('[data-trace="A"]'), b = figure.locator('[data-trace="B"]');
    const cutoff = figure.locator("#trace-cutoff");
    const input = a.locator("textarea"), file = a.locator('input[type="file"]');
    const title = figure.locator("[data-trace-comparison]");
    const output = a.locator("[data-trace-output]");
    await a.locator(".gpc-moments").waitFor();
    expect(await b.isVisible()).toBe(false);
    expect(await a.locator(".gpc-share code").allTextContents()).toEqual(["1/4", "1/10"]);
    await figure.locator("#trace-pair").check();
    expect(await title.innerText()).toBe("Equal Mn and Mw. Both shares are higher in A.");
    await cutoff.fill("300");
    expect(await title.innerText()).toContain("higher in B");
    expect(await b.locator(".gpc-share code").allTextContents()).toEqual(["3/4", "3/5"]);
    await cutoff.fill("400");
    expect(await title.innerText()).toContain("higher in A");
    await cutoff.fill("2");
    expect(await output.innerText()).toContain("FCHEM-IO-MWD-INVALID");
    expect(await title.isVisible()).toBe(false);
    expect(await a.locator("[data-save-result]").isVisible()).toBe(false);

    const requests: string[] = [];
    page.on("request", r => requests.push(r.url() + (r.postData() || "")));
    await page.context().setOffline(true);
    await cutoff.fill("300");
    const source = "weight\r\nPS-Lab42 <img src=oops>\r\n100 1\r\n300 1\r\n";
    await file.setInputFiles({ name: "sample.gpc", mimeType: "text/plain", buffer: Buffer.from(source) });
    await a.locator(".gpc-calibration").filter({ hasText: "PS-Lab42" }).waitFor();
    expect(await a.locator(".gpc-calibration img").count()).toBe(0);
    expect(await title.innerText()).toContain("different calibration");
    expect(await a.locator(".gpc-share code").allTextContents()).toEqual(["3/4", "1/2"]);
    const save = async (button: string) => {
      const [download] = await Promise.all([page.waitForEvent("download"), a.locator(button).click()]);
      return readFileSync(await download.path(), "utf8");
    };
    expect(await save("[data-save-input]")).toBe(source);
    const command = resolve(import.meta.dir, "../src/calculate.ts");
    const terminal = execFileSync(process.execPath, [command, "mwd", "-", "--below-g-mol", "300"],
      { input: source, encoding: "utf8" });
    expect(await save("[data-save-result]")).toBe(terminal);
    expect(requests.filter(r => /Lab42|sample\.gpc|oops/.test(r))).toEqual([]);

    for (const width of [1320, 880, 375, 320]) {
      await page.setViewportSize({ width, height: 880 });
      const overflow = await figure.locator(".gpc-edit").evaluate(el => el.scrollWidth - el.clientWidth);
      expect(overflow, String(width)).toBeLessThanOrEqual(1);
    }
    await input.fill("number\n100 1\n300 1");
    expect(await output.innerText()).toContain("line 2 needs a calibration standard");
    expect(await a.locator("[data-save-result]").isVisible()).toBe(false);
    expect(await title.isVisible()).toBe(false);
    await file.setInputFiles({ name: "bad.gpc", mimeType: "text/plain", buffer: Buffer.from([255, 254]) });
    await output.filter({ hasText: "UTF-8" }).waitFor();
    expect(await a.locator("[data-save-input]").isVisible()).toBe(false);
    await a.locator("[data-use-plot]").click();
    expect(await output.innerText()).toContain("36 slices");
    // A real local read resolves asynchronously. Intervening edits must win.
    await a.evaluate(el => {
      const picker = el.querySelector<HTMLInputElement>('input[type="file"]')!;
      const data = new DataTransfer();
      data.items.add(new File(["number\nOLD\n100 1"], "old.gpc"));
      picker.files = data.files;
      picker.dispatchEvent(new Event("change"));
      const area = el.querySelector("textarea")!;
      area.value = "number\nCURRENT\n200 1";
      area.dispatchEvent(new Event("input"));
    });
    expect(await save("[data-save-input]")).toBe("number\nCURRENT\n200 1");
    // A restored value need not have emitted an input event.
    await input.evaluate(el => { (el as HTMLTextAreaElement).value = "number\nPS\n2 1"; });
    await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
    expect(await output.innerText()).toContain("10 g/mol");
    expect(await a.locator("[data-save-result]").isVisible()).toBe(false);
    await figure.locator("[data-trace-reset]").click();
    expect(await cutoff.inputValue()).toBe("200");
    expect(await title.innerText()).toContain("higher in A");
  });
}, 200_000);

test("the whole GPC comparison is navigable offline, matches the terminal and cannot outlive its inputs", async () => {
  await onSite(async page => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#gpc");
    const figure = page.locator("#fig-gpc");
    await figure.scrollIntoViewIfNeeded();
    await figure.locator(".gpc-edit summary").click();
    const pair = figure.locator("#trace-pair"), cutoff = figure.locator("#trace-cutoff");
    const sweep = figure.locator("[data-sweep]"), ranks = sweep.locator("[data-ranks]");
    const a = figure.locator('[data-trace="A"] textarea'), b = figure.locator('[data-trace="B"] textarea');
    await pair.check();
    await sweep.waitFor();
    await page.context().setOffline(true);
    const jump = figure.locator("[data-jump-sweep]");
    expect(await jump.innerText()).toContain("Both rankings can reverse");
    // The comparison is taller than a phone. Its heading and download need
    // to land below the fixed navigation, even when the table has many rows.
    await page.setViewportSize({ width: 320, height: 640 });
    await jump.press("Enter");
    expect(await sweep.evaluate(el => el === document.activeElement)).toBe(true);
    expect(await sweep.evaluate(el => {
      const top = document.querySelector(".top")!.getBoundingClientRect().bottom;
      return ["strong", "[data-save-pair]"].every(selector => {
        const r = el.querySelector(selector)!.getBoundingClientRect();
        return r.top >= top && r.bottom <= window.innerHeight;
      });
    })).toBe(true);
    await sweep.locator("[data-edit-cut]").press("Enter");
    expect(await cutoff.evaluate(el => el === document.activeElement)).toBe(true);
    await page.setViewportSize({ width: 1280, height: 800 });
    expect(await ranks.locator("button").allTextContents().then(a => a.map(s => s.trim()))).toEqual([
      "A +1/4 at 200 g/mol", "B +1/2 at 300 g/mol", "A +2/5 at 400 g/mol", "B +1/2 at 300 g/mol",
    ]);
    const current = sweep.locator("tr[aria-current]");
    expect(await current.locator("td").allTextContents()).toEqual(["A +1/4", "A +1/10"]);
    await ranks.locator("button").nth(1).press("Enter");
    expect(await cutoff.inputValue()).toBe("300");
    expect(await current.locator("td").allTextContents()).toEqual(["B +1/2", "B +1/2"]);
    expect(await page.locator(":focus").getAttribute("aria-label")).toContain("Chains, B");
    await sweep.locator("tbody button").last().click();
    expect(await cutoff.inputValue()).toBe("400");
    expect(await current.locator("td").allTextContents()).toEqual(["A +1/4", "A +2/5"]);
    await cutoff.fill("200.000000000001");
    expect(await current.locator("td").allTextContents()).toEqual(["B +1/2", "B +1/2"]);
    await cutoff.fill("401");
    expect(await current.count()).toBe(0);
    await cutoff.fill("200");
    const file = resolve(import.meta.dir, "../../annex/fchem-cli/examples/inputs/oligomer.gpc");
    await a.fill(readFileSync(file, "utf8"));
    const source = "weight\r\npolystyrene\r\n100 2\r\n1000 10\r\n";
    await figure.locator('[data-trace="B"] input[type=file]').setInputFiles({
      name: "b.gpc", mimeType: "text/plain", buffer: Buffer.from(source),
    });
    await ranks.getByText("A +5/6 at 1000 g/mol").waitFor();
    const [download] = await Promise.all([page.waitForEvent("download"), sweep.locator("[data-save-pair]").click()]);
    const command = resolve(import.meta.dir, "../src/calculate.ts");
    const expected = execFileSync(process.execPath, [command, "mwd", file, "--against", "-", "--below-g-mol", "200"],
      { input: source, encoding: "utf8" });
    expect(readFileSync(await download.path(), "utf8")).toBe(expected);
    await b.fill("weight\nPS\n10 1");
    expect(await sweep.isVisible()).toBe(false);
    expect(await jump.isVisible()).toBe(false);
    expect(await ranks.innerHTML()).toBe("");
    await b.fill("number\npolystyrene\n100 1\n200 1");
    expect(await ranks.locator("button").count()).toBe(0);
    expect(await ranks.innerText()).toContain("Always equal");
    expect(await sweep.locator("[data-cut-note]").isVisible()).toBe(false);
    await b.fill("number\npolystyrene\n10 0");
    expect(await sweep.isVisible()).toBe(false);
    await b.fill("number\npolystyrene\n" + Array.from({length: 20}, (_, i) => (100 + i * 10) + " 1").join("\n"));
    await cutoff.fill("110");
    expect(await sweep.locator("tbody tr").count()).toBe(6);
    const position = sweep.locator("[data-pages] span");
    expect(await position.innerText()).toBe("Rows 1 to 6 of 19");
    expect(await sweep.locator("[data-prev]").isDisabled()).toBeTrue();
    await sweep.locator("[data-next]").click();
    expect(await position.innerText()).toBe("Rows 7 to 12 of 19");
    expect(await sweep.locator("tbody button").first().getAttribute("data-cut")).toBe("170");
    await sweep.locator("[data-prev]").click();
    expect(await sweep.locator("tbody button").first().getAttribute("data-cut")).toBe("110");
    await cutoff.fill("290");
    expect(await position.innerText()).toBe("Row 19 of 19");
    expect(await sweep.locator("[data-next]").isDisabled()).toBeTrue();
    expect(await current.locator("button").getAttribute("data-cut")).toBe("290");
    await cutoff.fill("no");
    expect(await sweep.isVisible()).toBe(false);
    await cutoff.fill("230");
    expect(await current.count()).toBe(1);
    await pair.uncheck();
    expect(await sweep.isVisible()).toBe(false);
  });
}, 200_000);

test("GPC clears stale output on pre-load edit and HTTP 503, preserves edits and silent DOM restoration, and recovers on keyboard retry", () => onSite(async page => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  let releaseFirst!: () => void;
  const firstReleased = new Promise<void>(r => { releaseFirst = r; });
  let resolveFirst!: () => void;
  const firstRequested = new Promise<void>(r => { resolveFirst = r; });
  let releaseRetry!: () => void;
  const retryReleased = new Promise<void>(r => { releaseRetry = r; });
  let resolveRetry!: () => void;
  const retryRequested = new Promise<void>(r => { resolveRetry = r; });
  let phase: "hold-fail" | "fail" | "defer" = "hold-fail";
  let retryRequests = 0;

  await page.route("**/assets/engine-*.wasm", async route => {
    if (phase === "hold-fail") {
      resolveFirst();
      await firstReleased;
      if (!page.isClosed()) {
        await route.fulfill({ status: 503, contentType: "text/html", body: "Service Unavailable" }).catch(() => {});
      }
      return;
    }
    if (phase === "fail") {
      await route.fulfill({ status: 503, contentType: "text/html", body: "Service Unavailable" });
      return;
    }
    retryRequests++;
    resolveRetry();
    await retryReleased;
    if (!page.isClosed()) await route.continue().catch(() => {});
  });

  try {
    await page.goto("/#gpc", { waitUntil: "domcontentloaded" });
    const gpc = page.locator("#fig-gpc");
    const peak = gpc.locator('[data-range="peak"] input');
    const peakOut = gpc.locator('[data-range="peak"] output');
    const out = gpc.locator("[data-out]");
    const retry = gpc.locator("[data-retry]");
    const weight = gpc.getByRole("button", { name: "Weight fractions" });
    const mals = gpc.getByRole("button", { name: "Light scattering" });

    // Changing a control before await engine() settles clears stale static output immediately.
    await page.locator('#fig-gpc[data-state="loading"]').waitFor({ timeout: 20_000 });
    await firstRequested;
    expect(await out.locator(".gpc-read").count()).toBeGreaterThan(0);
    await weight.click();
    expect(await out.locator(".gpc-read").count()).toBe(0);
    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await weight.getAttribute("aria-pressed")).toBe("true");
    expect(await gpc.getAttribute("data-ready")).toBeNull();

    // Failing with 503 enters error state, keeps the edit and exposes one retry button.
    phase = "fail";
    releaseFirst();
    await page.locator('#fig-gpc[data-state="error"]').waitFor({ timeout: 20_000 });
    await retry.waitFor({ timeout: 20_000 });
    expect(await gpc.getAttribute("data-ready")).toBeNull();
    expect(await gpc.getAttribute("data-refused")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await gpc.locator(".noscript").count()).toBe(0);
    expect(await out.locator(".gpc-read").count()).toBe(0);
    expect(await retry.count()).toBe(1);
    expect(await weight.getAttribute("aria-pressed")).toBe("true");

    // Edit calibration and silently restore the slider DOM value without firing input while failed.
    await mals.click();
    await peak.evaluate(el => { (el as HTMLInputElement).value = "5.1"; });
    expect(await retry.count()).toBe(1);
    expect(await out.locator(".gpc-read").count()).toBe(0);

    // Repeated 503 replaces the single retry button, preserves focus, syncs silent DOM edits and cannot race.
    await retry.focus();
    expect(await retry.evaluate(el => {
      const button = el as HTMLButtonElement;
      button.dataset.firstAttempt = "";
      button.click();
      button.click();
      return button.disabled;
    })).toBe(true);
    await gpc.locator("[data-retry]:not([data-first-attempt])").waitFor({ timeout: 20_000 });
    expect(await retry.count()).toBe(1);
    expect(await retry.evaluate(el => document.activeElement === el)).toBe(true);
    expect(await out.locator(".gpc-read").count()).toBe(0);
    expect(await peakOut.textContent()).toBe("125,893 g/mol");

    phase = "defer";
    await retry.focus();
    await page.keyboard.press("Enter");
    await page.locator('#fig-gpc[data-state="loading"]').waitFor({ timeout: 20_000 });
    await retryRequested;
    expect(await out.getAttribute("aria-busy")).toBe("true");
    expect(await retry.count()).toBe(0);
    expect(await out.locator(".gpc-read").count()).toBe(0);
    expect(await gpc.getAttribute("data-ready")).toBeNull();

    releaseRetry();
    await page.locator("#fig-gpc[data-ready]").waitFor({ timeout: 20_000 });
    expect(retryRequests).toBe(1);
    expect(await gpc.getAttribute("data-state")).toBeNull();
    expect(await gpc.getAttribute("data-refused")).toBeNull();
    expect(await out.getAttribute("aria-busy")).toBeNull();
    expect(await gpc.locator(".noscript").count()).toBe(0);
    expect(await peak.evaluate(el => document.activeElement === el)).toBe(true);
    expect(await peakOut.textContent()).toBe("125,893 g/mol");
    expect(await weight.getAttribute("aria-pressed")).toBe("true");
    expect(await mals.getAttribute("aria-pressed")).toBe("true");
    const text = await out.innerText();
    expect(text).toContain("Exact · weight basis");
    expect(text).toContain("14804000000/116281");
    expect(text).not.toContain("49518500/939");
  } finally {
    releaseFirst();
    releaseRetry();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  }
}), 90_000);
