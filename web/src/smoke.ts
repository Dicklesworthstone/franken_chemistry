/**
 * Drives a running site in Chrome: every figure mounts, the Rust in the page answers and refuses as the CLI does, the
 * notebook filters and opens its reports, search and the palette work, nothing overflows on a phone, and every share
 * card is an image of the size it claims.
 *
 *   bun run smoke                                  # the local preview
 *   bun run smoke https://frankenchemistry.com     # a deployment
 */
import assert from "node:assert/strict";
import { chromium, type Page } from "playwright-core";

const base = new URL(process.argv[2] ?? "http://localhost:8787").origin;
const browser = await chromium.launch({ channel: "chrome", headless: true });
const errors: string[] = [];
const watch = (page: Page) => {
  page.on("pageerror", (e) => errors.push(`${page.url()}: ${e.message}`));
  page.on("response", (r) => {
    if (r.status() >= 400 && !r.url().endsWith("/no-such-page/")) errors.push(`${r.status()} ${r.url()}`);
  });
  return page;
};
const overflow = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);

try {
  const page = watch(await browser.newPage({ baseURL: base, viewport: { width: 1440, height: 900 } }));

  /* The hero: the dose comes from the Rust, and leaving the water out is refused. */
  await page.goto("/");
  await page.locator("#fig-hero[data-ready]").waitFor({ timeout: 20_000 });
  const hero = page.locator("#fig-hero");
  assert.match(await hero.locator("[data-n=iso]").innerText(), /^\d+\.\d–\u2060?\d+\.\d$/);
  // The four receipts carry the calculator's numbers, and a refusal greys them out.
  assert.deepEqual(
    (await hero.locator(".receipts [data-v]").allInnerTexts()).map((t) => /\d/.test(t)),
    [true, true, true, true],
  );
  // They follow the controls: 2.0 g of water is 2 / 9.0075 = 0.2220 equivalents.
  const slide = (name: string, value: string) =>
    hero.locator(`[data-range="${name}"] input`).evaluate((el: HTMLInputElement, v) => {
      el.value = v;
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }, value);
  await slide("water", "2");
  assert.equal(await hero.locator('.receipts [data-r="1"] [data-v]').innerText(), "0.2220");
  await slide("water", "3.5");
  assert.equal(await hero.locator('.receipts [data-r="1"] [data-v]').innerText(), "0.3886");
  await hero.locator("[data-toggle=dry]").click();
  assert.equal(await hero.locator("[data-refusal] [data-code]").innerText(), "FCHEM-ID-MISSING-AXIS");
  assert.equal(await hero.getAttribute("data-refused"), "");
  assert.equal(await hero.locator(".receipts li.off").count(), 4);
  await hero.locator("[data-toggle=dry]").click();
  assert.equal(await hero.getAttribute("data-refused"), null);
  await hero.locator("[data-seg=iso] button", { hasText: "MDI" }).click();
  assert.equal(await hero.locator("[data-refusal]").isVisible(), false);

  /* Every figure mounts when it comes on screen, without an error. */
  const ids = await page.locator("[data-fig]").evaluateAll((all) => all.map((e) => e.id));
  assert.equal(ids.length, 8);
  for (const id of ids) {
    await page.evaluate((x) => document.getElementById(x)!.scrollIntoView({ block: "center", behavior: "instant" }), id);
    await page.locator(`#${id}[data-ready]`).waitFor({ timeout: 20_000 }).catch(() => {
      throw Error(`${id} did not mount`);
    });
  }

  /* The bench: a hydrate is exact, a made-up element is refused with its code, and a reaction balances. */
  const bench = page.locator("#fig-bench");
  await bench.locator("#bench-input").fill("Xx2O");
  await bench.locator("#bench-input").press("Enter");
  await bench.locator("[data-chip]", { hasText: "FCHEM-ID-UNKNOWN-ELEMENT" }).waitFor({ timeout: 5_000 });
  await bench.locator("[data-seg=mode] button", { hasText: "Balance" }).click();
  await bench.locator("[data-presets] button").nth(1).click();
  await bench.locator("[data-facts]", { hasText: /2.*16.*2.*2.*5.*8/s }).waitFor({ timeout: 5_000 });
  await bench.locator("[data-seg=mode] button", { hasText: "SMILES" }).click();
  await bench.locator("#bench-input").fill("C1CC");
  await bench.locator("#bench-input").press("Enter");
  await bench.locator("[data-chip]", { hasText: /^Refused · FCHEM-IO-SMILES/ }).waitFor({ timeout: 5_000 });

  /* The compiler: the recipe is coloured, deleting the water line is refused and marked, and changing the index changes the formulation ID. */
  const cmp = page.locator("#fig-compiler");
  assert.ok((await cmp.locator(".toml .tk-key").count()) > 10, "the recipe has no key colours");
  const id0 = await cmp.locator('[data-id="formulation"]').innerText();
  await cmp.locator("[data-toggle=index]").click();
  assert.notEqual(await cmp.locator('[data-id="formulation"]').innerText(), id0);
  await cmp.locator("[data-toggle=nowater]").click();
  await cmp.locator("[data-chip]", { hasText: "FCHEM-CLM-UNSTATED-UNCERTAINTY" }).waitFor({ timeout: 5_000 });
  assert.ok((await cmp.locator(".toml del.ln").count()) > 0, "the deleted water line is not marked");
  assert.ok((await cmp.locator(".toml del.ln .tk-key").count()) > 0, "a marked line lost its colours");

  /* The passport: asking for Validated is denied. */
  const pp = page.locator("#fig-passport");
  await pp.locator("[data-ask]").click();
  await pp.locator('[data-card="ask"]', { hasText: "FCHEM-CLM-VERIFIER-DENY" }).waitFor({ timeout: 5_000 });

  /* The sealed null comparison opens. */
  const nulls = page.locator("#fig-nulls");
  await nulls.locator("[data-reveal]").click();
  await page.waitForFunction(() => document.querySelector("#fig-nulls")!.hasAttribute("data-open"));

  /* The agent session prints a refusal line. */
  await page.locator("#fig-agent .t-out.refused").first().waitFor({ timeout: 30_000 });

  // Only the chrome is fixed to the window.
  const fixed = await page.evaluate(() =>
    [...document.querySelectorAll("main *")].filter((e) => getComputedStyle(e).position === "fixed").map((e) => e.className),
  );
  assert.deepEqual(fixed, []);
  const unnamed = await page.evaluate(() =>
    [...document.querySelectorAll("input")].filter((e) => !e.getAttribute("aria-label") && !e.labels?.length).length,
  );
  assert.equal(unnamed, 0, "Unnamed controls");

  /* The palette, from the keyboard. */
  await page.keyboard.press("/");
  const palette = page.locator("dialog.palette[open]");
  await palette.waitFor();
  await page.keyboard.type("supercooling");
  await palette.locator('[role="option"]').first().waitFor({ timeout: 20_000 });
  await page.keyboard.press("Escape");
  await palette.waitFor({ state: "hidden" });

  /* The notebook: the filter keeps only one verdict, survives a reload, and a study embeds its report. */
  await page.goto("/notebook/");
  const all = await page.locator(".nb-group .nb-card").count();
  assert(all >= 20, `${all} studies`);
  await page.locator('[data-verdict-filter="reversed"]').click();
  const kept = await page.locator(".nb-group .nb-card:visible").count();
  assert(kept > 0 && kept < all);
  assert.equal(await page.locator('.nb-group .nb-card:visible:not([data-verdict="reversed"])').count(), 0);
  await page.reload();
  assert.equal(await page.locator(".nb-group .nb-card:visible").count(), kept);
  await page.goto("/notebook/surface/");
  const frame = page.locator(".st-frame iframe");
  await frame.scrollIntoViewIfNeeded();
  await page.frameLocator(".st-frame iframe").locator("h1").waitFor({ timeout: 20_000 });
  await page.locator(".st-report summary").click();
  assert((await page.locator(".st-report .nb-prose").innerText()).length > 2000);

  /* The library and the search page. */
  await page.goto("/plan/");
  assert((await page.locator('a[href^="/plan/"]').count()) >= 70);
  // The plan's Rust is coloured at build time.
  await page.goto("/plan/8/");
  assert((await page.locator('.code[data-lang="rust"] .tk-k').count()) > 0, "the plan's Rust has no keyword colours");
  await page.goto("/search/?q=supercooling");
  const hit = page.locator("#results a").first();
  await hit.waitFor({ timeout: 20_000 });
  assert((await page.locator("#results mark").count()) > 0);
  await page.goto('/search/?q="jzqxvfjzqxvf"');
  await page.getByRole("status").filter({ hasText: /no (matching|sections)/i }).waitFor({ timeout: 20_000 });
  const missing = await page.goto("/no-such-page/");
  assert.equal(missing!.status(), 404);

  /* Headings step down one level at a time. */
  for (const path of ["/", "/notebook/", "/notebook/surface/", "/notebook/thermal-memory/", "/plan/31/", "/plan/appendix-k/"]) {
    await page.goto(path);
    const skip = await page.evaluate(() => {
      let last = 0;
      for (const h of document.querySelectorAll("main h1, main h2, main h3, main h4, main h5, main h6")) {
        if ((h as HTMLElement).closest("[hidden]")) continue;
        const n = Number(h.tagName[1]);
        if (last && n > last + 1) return `h${last} to h${n}: ${h.textContent}`;
        last = n;
      }
      return "";
    });
    assert.equal(skip, "", `${path} skips a heading level, ${skip}`);
  }

  /* Share cards. */
  for (const path of ["/", "/notebook/", "/notebook/surface/", "/plan/", "/search/", "/plan/31/", "/plan/appendix-k/"]) {
    await page.goto(path);
    const meta = await page.evaluate(() =>
      Object.fromEntries(
        [...document.querySelectorAll<HTMLMetaElement>('meta[property^="og:"],meta[name^="twitter:"]')].map((m) => [
          m.getAttribute("property") ?? m.name,
          m.content,
        ]),
      ),
    );
    for (const key of ["og:title", "og:description", "og:image:alt", "twitter:title", "twitter:image:alt"])
      assert(meta[key], `${path} has no ${key}`);
    for (const [key, height] of [
      ["og:image", 630],
      ["twitter:image", 600],
    ] as const) {
      const at = new URL(meta[key]!);
      assert(at.searchParams.get("v"), `${path} ${key} has no content hash`);
      const image = await page.evaluate(async (src) => {
        const r = await fetch(src);
        const blob = await r.blob();
        const bitmap = await createImageBitmap(blob);
        return { type: r.headers.get("content-type"), bytes: blob.size, w: bitmap.width, h: bitmap.height };
      }, at.pathname + at.search);
      assert.equal(image.type, "image/jpeg");
      assert(image.bytes > 20_000, `${path} ${key} is ${image.bytes} bytes`);
      assert.deepEqual([image.w, image.h], [1200, height], `${path} ${key}`);
    }
  }

  /* Phones: no sideways scrolling anywhere, and the menu opens. */
  const phone = watch(await browser.newPage({ baseURL: base, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }));
  for (const path of ["/", "/notebook/", "/notebook/coating-mechanics/", "/plan/", "/plan/31/", "/search/"]) {
    await phone.goto(path);
    await phone.evaluate(() => document.fonts.ready);
    const end = await phone.evaluate(() => document.documentElement.scrollHeight);
    for (let y = 0; y < Math.min(end, 40_000); y += 2500) {
      await phone.evaluate((to) => scrollTo({ top: to, behavior: "instant" }), y);
      await phone.waitForTimeout(60);
    }
    assert((await overflow(phone)) <= 0, `${path} scrolls sideways by ${await overflow(phone)} px`);
    // A phone widens its layout viewport to fit content that will not shrink, which hides the overflow from scrollWidth.
    const vw = await phone.evaluate(() => innerWidth);
    assert(vw === 390, `${path} lays out ${vw} px wide on a 390 px phone`);
    await phone.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
    await phone.locator(".menu summary").click();
    assert(await phone.locator(".menu nav").isVisible());
  }

  /* Without JavaScript the text is all there. */
  const plain = await browser.newContext({ javaScriptEnabled: false, baseURL: base });
  const text = await plain.newPage();
  await text.goto("/");
  assert((await text.locator("main").innerText()).length > 8000);
  assert.match(await text.locator("#fig-hero [data-n=iso]").innerText(), /^\d+\.\d–\u2060?\d+\.\d$/);
  await text.goto("/notebook/");
  assert((await text.locator(".nb-card:visible").count()) >= 20);
  await text.goto("/plan/31/");
  assert((await text.locator("main").innerText()).length > 10_000);
  await plain.close();

  assert.deepEqual(errors, []);
  console.log(`Verified ${ids.length} figures, the notebook, the palette, search, share cards, headings and phone layout at ${base}`);
} finally {
  await browser.close();
}
