import { expect, test } from "bun:test";
import type { Locator } from "playwright-core";
import { onSite } from "./site";

const move = (input: Locator, value: number) =>
  input.evaluate((el: HTMLInputElement, v) => {
    el.value = String(v);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  }, value);

test("the three findings answer their sliders, before and after their scenes are drawn", () => onSite(async (page) => {
  await page.goto("/");

  // Restored by the browser before the figure loads, as in fc-bd-001-ugs94.
  const foam = page.locator("#foam-stage");
  await foam.locator('[data-range="freeze"] input').evaluate((el: HTMLInputElement) => void (el.value = "240"));
  await foam.scrollIntoViewIfNeeded();
  await foam.locator(".word", { hasText: "Wax stays ahead" }).waitFor({ timeout: 30_000 });
  expect(await foam.locator('[data-range="freeze"] output').innerText()).toBe("4 min");
  // The study's own setting, moved to at once: the scene may still be loading.
  await move(foam.locator('[data-range="freeze"] input'), 600);
  await foam.locator(".word", { hasText: "Behind on the second touch" }).waitFor({ timeout: 30_000 });
  expect(await foam.locator(".touches b").allInnerTexts()).toEqual(["+2.54", "−0.44", "−1.08"]);
  await page.locator("#foam-stage[data-live]").waitFor({ timeout: 60_000 });
  // Shorten the rest while paused past the new end in absolute seconds.
  // The playhead stays at three quarters of the displayed experiment.
  const scrub = foam.locator(".scrub input");
  const rest = foam.locator('[data-range="rest"] input');
  const clock = foam.locator("[data-clock]");
  await move(scrub, 750);
  expect(await clock.innerText()).toBe("22:30");
  await move(rest, 60);
  await clock.filter({ hasText: "13:30" }).waitFor();
  expect(await scrub.inputValue()).toBe("750");
  expect(await foam.locator(".scrub .head").evaluate(el => (el as HTMLElement).style.left)).toBe("75%");

  // A restored page can have new values without any input events.
  await rest.evaluate((el: HTMLInputElement) => { el.value = "300"; });
  await foam.locator('[data-range="freeze"] input').evaluate((el: HTMLInputElement) => { el.value = "240"; });
  await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
  await foam.locator(".word", { hasText: "Wax stays ahead" }).waitFor();
  expect(await foam.locator('[data-range="freeze"] output').innerText()).toBe("4 min");
  expect(await foam.locator('[data-range="rest"] output').innerText()).toBe("5 min");
  expect(await clock.innerText()).toBe("22:30");
  expect(await scrub.inputValue()).toBe("750");
  await scrub.evaluate((el: HTMLInputElement) => { el.value = "250"; });
  await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
  await clock.filter({ hasText: /^7:30$/ }).waitFor();
  expect(await foam.locator(".scrub .head").evaluate(el => (el as HTMLElement).style.left)).toBe("25%");
  expect(await foam.locator(".play").getAttribute("aria-label")).toBe("Play");
  await scrub.evaluate((el: HTMLInputElement) => { el.value = "750"; });
  await rest.evaluate((el: HTMLInputElement) => { el.value = "60"; });
  await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
  await clock.filter({ hasText: /^13:30$/ }).waitFor();
  expect(await scrub.inputValue()).toBe("750");
  expect(await foam.locator(".scrub .head").evaluate(el => (el as HTMLElement).style.left)).toBe("75%");

  const gas = page.locator("#gas-stage");
  await gas.scrollIntoViewIfNeeded();
  const push = gas.locator(".scrub input");
  const shares = async () => (await gas.locator("[data-share]").allInnerTexts()).map((s) => parseInt(s));
  expect(await shares()).toEqual([36, 29]);
  await page.waitForFunction(() => (document.querySelector("#gas-stage .scrub .marks circle") as SVGElement | null)?.getAttribute("cx"), undefined, { timeout: 30_000 });
  await move(push, 717);
  const [small, large] = await shares();
  expect(large!).toBeGreaterThan(small!);
  expect(small!).toBeGreaterThan(50);
  await push.evaluate((el: HTMLInputElement) => { el.value = "700"; });
  await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
  expect(await gas.locator("[data-activity]").innerText()).toBe("700");
  expect(await shares()).toEqual([36, 29]);

  const coat = page.locator("#coating-stage");
  await coat.scrollIntoViewIfNeeded();
  await page.locator("#coating-stage[data-live]").waitFor({ timeout: 60_000 });
  const time = coat.locator(".scrub input");
  await move(time, 1);
  expect(await coat.locator("[data-skin]").innerText()).toBe("No");
  await move(time, 6);
  expect(await coat.locator("[data-when]").innerText()).toBe("2 hours later");
  expect(await coat.locator("[data-kept]").innerText()).toBe("1.13%");
  expect(await coat.locator("[data-skin]").innerText()).toBe("Yes");
  // Moving the slider stops the film playing on by itself.
  expect(await coat.locator(".play").getAttribute("aria-label")).toBe("Play");
  await time.evaluate((el: HTMLInputElement) => { el.value = "1"; });
  await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
  expect(await coat.locator("[data-skin]").innerText()).toBe("No");
  expect(await coat.locator(".play").getAttribute("aria-label")).toBe("Play");

  for (const width of [390, 820, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
}), 180_000);

test("the results and controls work with WebGL disabled in Chrome", () => onSite(async (page) => {
  await page.goto("/");
  for (const id of ["foam-stage", "gas-stage", "coating-stage"]) {
    const stage = page.locator(`#${id}`);
    await stage.scrollIntoViewIfNeeded();
    await page.locator(`#${id}[data-flat][data-ready]`).waitFor({ timeout: 30_000 });
    expect(await stage.locator(".scene").isVisible()).toBe(false);
    expect(await stage.locator(".play").isVisible()).toBe(false);
    expect(await stage.locator(".noscript").count()).toBe(0);
    const slider = stage.locator(".scrub input");
    if (id === "foam-stage") {
      await move(slider, 750);
      await move(stage.locator('[data-range="rest"] input'), 60);
      await stage.locator("[data-clock]", { hasText: "13:30" }).waitFor();
    } else if (id === "gas-stage") {
      await move(slider, 717);
      expect(await stage.locator("[data-share]").allInnerTexts()).toEqual(["80%", "89%"]);
    } else {
      await move(slider, 6);
      expect(await stage.locator("[data-when]").innerText()).toBe("2 hours later");
    }
  }
}, { webgl: false }), 150_000);

test("reduced motion waits for Play and then advances both timelines", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  for (const [selector, minimum] of [["#foam-stage", 10], ["#coating-stage", 1]] as const) {
    const stage = page.locator(selector);
    await stage.scrollIntoViewIfNeeded();
    await page.locator(`${selector}[data-live]`).waitFor({ timeout: 60_000 });
    const play = stage.locator(".play");
    const scrub = stage.locator(".scrub input");
    expect(await play.getAttribute("aria-label")).toBe("Play");
    expect(await scrub.inputValue()).toBe("0");

    await play.press("Enter");
    expect(await play.getAttribute("aria-label")).toBe("Pause");
    // One frame is capped at 50 ms. Both thresholds need repeated frames.
    await page.waitForFunction(
      ([id, value]) => document.querySelector<HTMLInputElement>(`${id} .scrub input`)!.valueAsNumber >= value,
      [selector, minimum] as const,
      { timeout: 45_000 },
    );
    await play.press("Enter");
    expect(await play.getAttribute("aria-label")).toBe("Play");
    const stopped = await scrub.inputValue();
    await page.evaluate(async () => {
      for (let i = 0; i < 6; ++i) await new Promise<number>((resolve) => requestAnimationFrame(resolve));
    });
    expect(await scrub.inputValue()).toBe(stopped);
  }
}), 240_000);

test("gas updates reduced-motion states across 717, 700, 717 and keeps centered labels inside a 320px scene", () => onSite(async (page) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.setViewportSize({ width: 320, height: 700 });
  await page.goto("/");
  const gas = page.locator("#gas-stage");
  await gas.locator(".scene").scrollIntoViewIfNeeded();
  await page.locator("#gas-stage[data-live]").waitFor({ timeout: 60_000 });

  const push = gas.locator(".scrub input");
  const shares = async () => (await gas.locator("[data-share]").allInnerTexts()).map((s) => parseInt(s));
  const check = async (expectedStates: readonly [string, string], expectedShares: readonly [number, number]) => {
    await page.waitForFunction(
      (want) => {
        const texts = [...document.querySelectorAll<HTMLElement>("#gas-stage [data-state]")].map((el) => el.textContent);
        return texts.length === want.length && texts.every((text, i) => text === want[i]);
      },
      expectedStates,
      { timeout: 15_000 },
    );
    expect(await gas.locator("[data-state]").allInnerTexts()).toEqual([...expectedStates]);
    expect(await shares()).toEqual([...expectedShares]);
    await page.evaluate(async () => {
      await document.fonts.ready;
      for (let i = 0; i < 3; ++i) await new Promise<number>((resolve) => requestAnimationFrame(resolve));
    });
    const labels = await gas.evaluate((root) => {
      const box = root.querySelector(".scene")!.getBoundingClientRect();
      return [...root.querySelectorAll<HTMLElement>(".mark3d span")].map((span) => {
        const r = span.getBoundingClientRect();
        return { text: span.innerText, width: r.width, leftOverflow: box.left - r.left, rightOverflow: r.right - box.right };
      });
    });
    expect(labels).toHaveLength(2);
    for (const label of labels) {
      expect(label.width, label.text).toBeGreaterThan(0);
      expect(label.leftOverflow, label.text).toBeLessThanOrEqual(1);
      expect(label.rightOverflow, label.text).toBeLessThanOrEqual(1);
    }
  };

  const at700 = ["6 molecules · gas", "10 molecules · gas"] as const;
  const at717 = ["90 molecules · liquid", "141 molecules · liquid"] as const;
  await check(at700, [36, 29]);
  await move(push, 717);
  await check(at717, [80, 89]);
  // Drive 717 right when 700 paints so ResizeObserver cannot flush stale departures on an extra 700 draw.
  const mid = await gas.evaluate((root, want) => {
    const input = root.querySelector<HTMLInputElement>(".scrub input")!;
    const states = [...root.querySelectorAll<HTMLElement>("[data-state]")];
    const drive = (v: number) => {
      input.value = String(v);
      input.dispatchEvent(new Event("input", { bubbles: true }));
    };
    return new Promise<{ states: string[]; shares: number[] }>((resolve, reject) => {
      const observer = new MutationObserver(() => {
        const texts = states.map((el) => el.textContent ?? "");
        if (!texts.every((text, i) => text === want[i])) return;
        observer.disconnect();
        clearTimeout(timer);
        const shares = [...root.querySelectorAll("[data-share]")].map((el) => parseInt(el.textContent ?? ""));
        drive(717);
        resolve({ states: texts, shares });
      });
      const timer = setTimeout(() => {
        observer.disconnect();
        reject(new Error("The gas boxes never returned to the low counts at 700"));
      }, 15_000);
      for (const el of states) observer.observe(el, { childList: true, characterData: true, subtree: true });
      drive(700);
    });
  }, at700);
  expect(mid).toEqual({ states: [...at700], shares: [36, 29] });
  await check(at717, [80, 89]);
}), 120_000);

test("the applications link and arrow fit the heading and work by keyboard on a narrow phone", () => onSite(async page => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/#glance");
  const link = page.locator("#glance .sec-head > a.more");
  await link.focus();
  await page.evaluate(() => document.fonts.ready);
  for (const width of [1024, 375, 320]) {
    await page.setViewportSize({ width, height: 702 });
    const row = await link.evaluate(a => {
      const heading = a.parentElement!.getBoundingClientRect();
      const text = a.getBoundingClientRect();
      const arrow = a.querySelector("svg")!.getBoundingClientRect();
      return {
        excess: Math.max(text.right, arrow.right) - heading.right,
        arrow: arrow.width,
        scroll: document.documentElement.scrollWidth - innerWidth,
      };
    });
    expect(row.excess).toBeLessThanOrEqual(1);
    expect(row.arrow).toBeGreaterThan(10);
    expect(row.scroll).toBeLessThanOrEqual(0);
  }
  await link.press("Enter");
  await page.waitForURL("**/uses/");
  expect(new URL(page.url()).pathname).toBe("/uses/");
}), 90_000);
