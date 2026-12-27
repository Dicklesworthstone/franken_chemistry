import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { sharedSite } from "./site";

const path = "/research/measurements/#pull-off";
const fw = join(import.meta.dir, "../../docs/delivery/FW-82");

describe("synthetic dry-film pull-off", () => {
  const visit = sharedSite();

  test("the fixed case is complete without scripts", () => visit(async page => {
    await page.goto(path);
    const section = page.locator("#pull-off");
    expect(await section.locator("[data-work-range]").innerText()).toBe("23.625 to 28.875");
    expect(await section.locator("[data-side]").getAttribute("data-side")).toBe("outside");
    expect(await section.locator("[data-edit-pull]:visible").count()).toBe(0);
    expect(await section.locator("[data-pull-error]").isVisible()).toBeFalse();
    expect(await section.locator("[data-pull-area]").getAttribute("d")).toBe("M88 154 L208 34 L368 154 Z");
    await section.locator(".rn-copy summary").click();
    expect(await section.locator(".rn-copy details").innerText()).toContain("initial compression");
  }, false), 45_000);

  test("keyboard and presets move the falling edge but keep the same peak offline", () => visit(async page => {
    await page.setViewportSize({ width: 320, height: 700 });
    await page.goto(path);
    const section = page.locator("#pull-off");
    const release = section.locator("#pull-distance");
    const limit = section.locator("#pull-limit");
    const line = section.locator("[data-pull-path]");
    const status = () => section.locator("[data-side]").getAttribute("data-side");
    await release.waitFor();
    await page.evaluate(() => document.fonts.ready);
    await page.context().setOffline(true);
    await release.focus();
    await release.press("Home");
    expect(await release.getAttribute("aria-valuetext")).toBe("1.20 mm");
    expect(await line.getAttribute("d")).toBe("M48 194 L208 34 L240 154");
    expect(await status()).toBe("inside");
    await release.press("ArrowRight");
    expect(await section.locator("[data-distance]").innerText()).toBe("1.25");
    expect(await section.locator('[aria-pressed="true"]').count()).toBe(0);
    await release.press("End");
    expect(await section.locator("[data-work]").innerText()).toBe("32.25");
    expect(await status()).toBe("outside");
    await limit.press("End");
    expect(await status()).toBe("inside");
    await section.getByRole("button", { name: "Near limit" }).click();
    expect(await status()).toBe("unresolved");
    expect(await section.locator("[data-work-range]").innerText()).toBe("18.225 to 22.275");
    expect(await section.locator("[data-pull-end]").getAttribute("cx")).toBe("304");
    expect(await limit.getAttribute("aria-valuetext")).toBe("20 J/m²");
    await limit.press("ArrowRight");
    expect(await section.locator("[data-pull-command]").textContent()).toEndWith("--work-max 20.125");
    await section.locator("figure summary").click();
    await section.locator(".rn-copy summary").click();
    expect(await section.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBeTrue();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBeTrue();
    await section.getByRole("button", { name: "Original" }).click();
    expect(await status()).toBe("outside");
    expect(await section.locator('[aria-pressed="true"]').allTextContents()).toEqual(["Original"]);
    expect(await line.getAttribute("d")).toBe("M48 194 L208 34 L368 154");
  }), 60_000);

  test("a selected withdrawal and changed maximum replay in the paired reader", () => visit(async page => {
    await page.goto(path);
    const root = page.locator("#pull-off");
    await root.getByRole("button", { name: "Short pull" }).click();
    await root.locator("#pull-limit").press("ArrowLeft");
    await root.locator("figure summary").click();
    expect(await root.locator("[data-pull-command]").innerText()).toEndWith("--work-max 19.875");
    const [file] = await Promise.all([page.waitForEvent("download"), root.locator("[data-save-pull]").click()]);
    expect(file.suggestedFilename()).toBe("dry-strip.tack");
    const text = await Bun.file(await file.path()).text();
    const sample = await Bun.file(join(fw, "dry-strip.tack")).text();
    expect(text).toBe(sample.replace("sample=0.002,0", "sample=0.0012,0"));
    const read = Bun.spawnSync(["python3", "-IB", "-Werror", "soft_feel.py", "glass-step.toml",
      "--sweep", "instrument-shear.csv", "--window-k", "283", "287", "--storage-mpa", "2.9", "3.1",
      "--probe", "-", "--work-max", "19.875", "--json"], { cwd: fw, stdin: Buffer.from(text), timeout: 20_000 });
    expect(read.exitCode).toBe(0);
    const answer = JSON.parse(read.stdout.toString());
    expect(answer.probe.input_sha256).toBe(createHash("sha256").update(text).digest("hex"));
    expect(answer.probe.work_range_J_m2).toEqual(["513/40", "627/40"]);
    expect(answer.probe.trial).toEqual({ max_work_J_m2: "159/8", relation: "inside" });
    expect(answer.both_trials).toBe("inside");
    expect(answer.product_verdict).toBe("Indeterminate");
    expect(answer.grants).toEqual([]);
  }), 60_000);

  test("tampering with the download keeps the original illustration and disables edits", () => visit(async page => {
    await page.route("**/research/measurements/", async route => {
      const response = await route.fetch();
      const changed = (await response.text()).replace("sample=0.001,3", "sample=0.001,9");
      await route.fulfill({ response, body: changed });
    });
    await page.goto(path);
    const root = page.locator("#pull-off");
    await root.locator("[data-pull-error]").waitFor();
    expect(await root.locator("[data-edit-pull]:visible").count()).toBe(0);
    expect(await root.locator("[data-work-range]").innerText()).toBe("23.625 to 28.875");
    expect(await page.locator("#wet-reading").isVisible()).toBeTrue();
  }), 45_000);
});
