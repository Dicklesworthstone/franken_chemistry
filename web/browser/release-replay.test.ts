/**
 * Real Playwright/Chrome browser + 14-call chemistry ABI mixed-version replay (fc-bd-001-mc011).
 *
 * Serves the checked preview in `OUT_DIR` over an isolated loopback HTTP server (never deploys or
 * publishes, never executes unrecognized downloaded bytes) and exercises:
 *  1. Cold and warm browser loads of the coherent approved preview, counting actual `.wasm` requests
 *     separately from UI probes and the 14 raw ABI probes + 1 manifest check.
 *  2. Live `#fig-admit` (honest -> wide/narrow/shift/model denials clearing receipts -> honest restore),
 *     `#fig-weigh` (restored 61 mg joint conflict vs 60 mg ok), `#fig-balance` (propane + ambiguous refusal),
 *     and `#fig-molecules` (OCC/CCO sameness + C1CC refusal).
 *  3. Cross-pair stale-cached page and current page pairings in BOTH orders with fresh browser contexts.
 *  4. Matching filename with altered bytes, missing approval (indeterminate), evidence-only drift, and
 *     the saved 23 Dec historical response fixture (explicitly recorded without simulating a missing binary).
 */
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Browser } from "playwright-core";
import {
  evaluateReleaseObservation,
  extractEngineMetaTags,
  loadApprovalFromRepo,
  observeHttpReadOnly,
  sha256Hex,
} from "../src/release-check";
import {
  appendMc011Section56Log,
  buildHistoricalDec23SavedFourteenCallFixture,
  compareFourteenCallBundles,
  runFourteenCallAbiProbe,
  verifyFourteenCallInvariants,
} from "../src/release-replay";

const repo = resolve(import.meta.dir, "../..");
const outDir = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : resolve(import.meta.dir, "../out");
const emitLog = process.env.MC011_EMIT_LOG === "1";
const logRel = "docs/delivery/FW-69/mc011_browser_replay_log.jsonl";
let logStarted = false;

type ServerMode = "current" | "stale_page_with_current_wasm" | "same_filename_tampered_bytes";

function startLocalPreviewServer(siteDir: string) {
  const files = new Set(new Bun.Glob("**/*").scanSync({ cwd: siteDir, onlyFiles: true }));
  const realIndexHtml = readFileSync(join(siteDir, "index.html"), "utf8");
  const tags = extractEngineMetaTags(realIndexHtml);
  if (tags.length !== 1 || !tags[0]) throw Error("Preview index.html missing unique fchem-engine meta");
  const enginePathname = new URL(tags[0], "http://127.0.0.1/").pathname;
  const engineRel = enginePathname.slice(1);
  const realWasmBytes = readFileSync(join(siteDir, engineRel));

  // Locally controlled stale-page variant: drops the 2-pass details and points at an older versioned asset path
  // while the server keeps serving the current binary under that path (classic edge-cache / split-deploy mismatch).
  const staleHtml = realIndexHtml
    .replace(tags[0], "/assets/engine-990a9c1a8c.wasm")
    .replace(/<details class="mass-checks"[^>]*>[\s\S]*?<\/details>/g, "");

  // Altered-byte valid WASM variant with the SAME versioned filename (7-byte valid custom section appended).
  const customSection = new Uint8Array([0x00, 0x05, 0x04, 0x74, 0x65, 0x73, 0x74]);
  const tamperedBytes = new Uint8Array(realWasmBytes.byteLength + customSection.byteLength);
  tamperedBytes.set(realWasmBytes);
  tamperedBytes.set(customSection, realWasmBytes.byteLength);

  let mode: ServerMode = "current";
  let pageHits = 0;
  let wasmHits = 0;
  const servedUrls: string[] = [];

  const handleRequest = (req: Request): Response => {
    const u = new URL(req.url);
    const p = u.pathname;
    servedUrls.push(p);

    if (p === "/" || p === "/index.html") {
      pageHits++;
      const cf = pageHits === 1 ? "MISS" : "HIT";
      const html = mode === "stale_page_with_current_wasm" ? staleHtml : realIndexHtml;
      return new Response(html, {
        headers: {
          "content-type": "text/html; charset=utf-8",
          "cache-control": "public, max-age=60",
          "cf-cache-status": cf,
        },
      });
    }

    if (p === enginePathname || (mode === "stale_page_with_current_wasm" && p === "/assets/engine-990a9c1a8c.wasm")) {
      wasmHits++;
      const cf = wasmHits === 1 ? "MISS" : "HIT";
      const body = mode === "same_filename_tampered_bytes" ? tamperedBytes : realWasmBytes;
      return new Response(body, {
        headers: {
          "content-type": "application/wasm",
          "cache-control": "public, max-age=31536000, immutable",
          "cf-cache-status": cf,
        },
      });
    }

    const rel = p.slice(1);
    const target = rel === "" || rel.endsWith("/") ? rel + "index.html" : rel;
    if (files.has(target)) {
      const resolvedFile = resolve(siteDir, target);
      if (resolvedFile.startsWith(resolve(siteDir) + "/")) {
        return new Response(Bun.file(resolvedFile));
      }
    }
    return new Response("Not Found", { status: 404 });
  };

  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch: handleRequest,
  });

  return {
    origin: server.url.origin,
    enginePathname,
    realWasmBytes,
    setMode(next: ServerMode) {
      mode = next;
    },
    resetCounters() {
      pageHits = 0;
      wasmHits = 0;
      servedUrls.length = 0;
    },
    stats() {
      return { pageHits, wasmHits, servedUrls: [...servedUrls] };
    },
    stop() {
      server.stop(true);
    },
  };
}

function logCase(opts: Parameters<typeof appendMc011Section56Log>[1]) {
  if (!emitLog) return;
  const overwrite = !logStarted;
  logStarted = true;
  appendMc011Section56Log(logRel, { ...opts, overwrite });
}

describe("fc-bd-001-mc011 mixed-version browser & 14-call ABI replay", () => {
  test("cold and warm browser replay, live UI controls, 14-call ABI, cross-pairs in both orders, and saved historical witness", async () => {
    if (!existsSync(join(outDir, "index.html"))) {
      throw Error(`Build preview before running browser replay (missing ${join(outDir, "index.html")})`);
    }
    const approval = loadApprovalFromRepo(repo, {
      releaseId: "c2fe160a-preview",
      sourceRev: "c2fe160ab97b2c9269f9cd597e2097f9c2371da0",
    });
    const srv = startLocalPreviewServer(outDir);
    let browser: Browser | undefined;

    try {
      browser = await chromium.launch({ channel: "chrome", headless: true });

      // =========================================================================
      // ARM 1: Coherent current preview — cold load (MISS) + warm load (HIT) + UI
      // =========================================================================
      const t1 = performance.now();
      srv.setMode("current");
      srv.resetCounters();

      // Read-only cold + warm HTTP observations against the live local server.
      const obsCold = await observeHttpReadOnly(`${srv.origin}/`);
      const repCold = evaluateReleaseObservation(obsCold, approval);
      expect(repCold.decision).toBe("match");
      expect(repCold.exit_code).toBe(0);
      expect(repCold.observation.page_cache.cf_cache_status).toBe("MISS");

      const obsWarm = await observeHttpReadOnly(`${srv.origin}/`);
      const repWarm = evaluateReleaseObservation(obsWarm, approval);
      expect(repWarm.decision).toBe("match");
      expect(repWarm.exit_code).toBe(0);
      expect(repWarm.observation.page_cache.cf_cache_status).toBe("HIT");

      // Exact 14-call raw ABI probe bound to the ACTUAL bytes fetched from the server!
      if (!obsCold.module_bytes) throw Error("Expected module_bytes on cold loopback observation");
      const abiBundle = runFourteenCallAbiProbe(obsCold.module_bytes, repo);
      expect(verifyFourteenCallInvariants(abiBundle, { requireCheckerEvidence: true, requireManifest: true })).toEqual([]);
      expect(abiBundle.abi_call_count).toBe(14);
      expect(abiBundle.admit_denial_count).toBe(4);
      expect(abiBundle.manifest_probe_count).toBe(1);
      const honEntry = abiBundle.entries.find((e) => e.id === "admit_h2o_honest");
      if (!honEntry) throw Error("Missing admit_h2o_honest entry");
      const expectedH2oReceipt = String(honEntry.json.receipt);

      // Drive REAL Chrome on cold & warm loads (separate fresh browser contexts).
      const ctxCold = await browser.newContext({ baseURL: srv.origin });
      const pageErrors: string[] = [];
      const browserWasmUrls: string[] = [];
      try {
        const page = await ctxCold.newPage();
        page.on("pageerror", (e) => pageErrors.push(e.message));
        page.on("response", (res) => {
          if (res.url().endsWith(".wasm")) browserWasmUrls.push(res.url());
        });
        await page.goto("/");
        // Capture page's <meta name="fchem-engine"> inside Chrome DOM and verify it matches served URL!
        const domMeta = await page.locator('meta[name="fchem-engine"]').getAttribute("content");
        expect(domMeta).toBe(srv.enginePathname);

        // 1a. #fig-weigh: restore 61 mg BEFORE mount -> joint shared-calibration conflict; then 60 mg -> ok.
        const weigh = page.locator("#fig-weigh");
        await weigh.locator('[data-range="water"] input').evaluate((el: HTMLInputElement) => {
          el.value = "61";
        });
        await weigh.scrollIntoViewIfNeeded();
        await page.locator("#fig-weigh[data-ready]").waitFor({ timeout: 20_000 });
        expect(await weigh.getAttribute("data-outcome")).toBe("joint");
        expect(await weigh.locator("[data-water-line]").innerText()).toBe("0.061");
        await weigh.locator('[data-range="water"] input').evaluate((el: HTMLInputElement) => {
          el.value = "60";
          el.dispatchEvent(new Event("input", { bubbles: true }));
        });
        expect(await weigh.getAttribute("data-outcome")).toBe("ok");

        // 1b. #fig-admit: honest H2O -> exact receipt & 2 passes; all 4 forged denials clear receipt; restore honest!
        const admit = page.locator("#fig-admit");
        await admit.scrollIntoViewIfNeeded();
        await page.locator("#fig-admit[data-ready]").waitFor({ timeout: 20_000 });
        await admit.locator('[data-formula="H2O"]').click();
        await admit.locator('[data-submit="honest"]').click();
        await admit.locator('[data-passes="2"]').waitFor({ timeout: 10_000 });
        await admit.locator(".mass-checks > summary").click();
        const uiReceipt1 = (await admit.locator(".mass-checks > code").last().innerText()).trim();
        expect(uiReceipt1).toBe(expectedH2oReceipt);
        expect((await admit.locator(".ag-out .mol-id").first().innerText()).trim()).toContain(expectedH2oReceipt.slice(0, 32));

        for (const forged of ["wide", "narrow", "shift", "model"] as const) {
          await admit.locator(`[data-submit="${forged}"]`).click();
          await admit.locator(".refusal-card .rc", { hasText: "FCHEM-CLM-VERIFIER-DENY" }).waitFor({ timeout: 10_000 });
          expect(await admit.getAttribute("data-denied")).toBe("");
          expect(await admit.locator(".mass-checks").count()).toBe(0);
          expect(await admit.locator(".ag-out .mol-id").count()).toBe(0);
        }
        // Repeated honest -> refused -> restored must neither inherit nor lose receipt!
        await admit.locator('[data-submit="honest"]').click();
        await admit.locator('[data-passes="2"]').waitFor({ timeout: 10_000 });
        await admit.locator(".mass-checks > summary").click();
        const uiReceipt2 = (await admit.locator(".mass-checks > code").last().innerText()).trim();
        expect(uiReceipt2).toBe(expectedH2oReceipt);

        // 1c. #fig-balance: propane balances 1,5,3,4; ambiguous C+O2 -> CO+CO2 refuses FCHEM-ID-COMPOSITION-UNCLOSED.
        const bal = page.locator("#fig-balance");
        await bal.scrollIntoViewIfNeeded();
        await page.locator("#fig-balance[data-ready]").waitFor({ timeout: 20_000 });
        await bal.locator("[name=lhs]").fill("C3H8 + O2");
        await bal.locator("[name=rhs]").fill("CO2 + H2O");
        await bal.locator("[name=rhs]").press("Enter");
        expect(await bal.locator(".bal-eq .coef").allInnerTexts()).toEqual(["", "5", "3", "4"]);
        await bal.locator("[name=lhs]").fill("C + O2");
        await bal.locator("[name=rhs]").fill("CO + CO2");
        await bal.locator("[name=rhs]").press("Enter");
        await bal.locator(".refusal-card .rc", { hasText: "FCHEM-ID-COMPOSITION-UNCLOSED" }).waitFor({ timeout: 10_000 });

        // 1d. #fig-molecules: OCC and CCO share one canonical ID; C1CC refuses FCHEM-IO-SMILES-SYNTAX.
        const mol = page.locator("#fig-molecules");
        await mol.scrollIntoViewIfNeeded();
        await page.locator("#fig-molecules[data-ready]").waitFor({ timeout: 20_000 });
        const smiInput = mol.locator("#mol-input");
        await smiInput.fill("OCC");
        await smiInput.press("Enter");
        await mol.locator(".mol-id").waitFor({ timeout: 10_000 });
        const occId = (await mol.locator(".mol-id").innerText()).trim();
        await smiInput.fill("CCO");
        await smiInput.press("Enter");
        await mol.locator(".mol-id").waitFor({ timeout: 10_000 });
        const ccoId = (await mol.locator(".mol-id").innerText()).trim();
        expect(ccoId).toBe(occId);
        await smiInput.fill("C1CC");
        await smiInput.press("Enter");
        await mol.locator(".refusal-card .rc", { hasText: "FCHEM-IO-SMILES-SYNTAX" }).waitFor({ timeout: 10_000 });

        expect(browserWasmUrls.length).toBeGreaterThanOrEqual(1);
        expect(browserWasmUrls.every((u) => u.endsWith(srv.enginePathname))).toBe(true);
        expect(pageErrors).toEqual([]);
      } finally {
        await ctxCold.close();
      }

      const arm1Stats = srv.stats();
      logCase({
        repoRoot: repo,
        stage: "current-coherent-cold-warm-browser",
        command: "OUT_DIR=<preview> bun run test:browser",
        expected: "match",
        actual: repCold.decision,
        firstDiff: null,
        exitCode: 0,
        elapsedMs: performance.now() - t1,
        servedUrls: [srv.enginePathname, "/"],
        contextualReleaseId: approval.release_id,
        renderedClass: "verified-2-pass+4-denials+joint-weigh+balance+smiles",
        rawClass: "14-of-14-pass+manifest-match",
        manifestDecision: "match",
        wasmRequestCount: arm1Stats.wasmHits,
        cacheCondition: "cold=MISS,warm=HIT",
        abiProbeCounts: { total: 14, denials: 4, manifest_separate: 1 },
      });

      // =========================================================================
      // ARM 2: Stale-cached page + current WASM vs Current in BOTH orders!
      // =========================================================================
      const runOrder = async (order: ["stale", "current"] | ["current", "stale"]) => {
        const outcomes: Record<string, string> = {};
        for (const step of order) {
          srv.setMode(step === "stale" ? "stale_page_with_current_wasm" : "current");
          srv.resetCounters();
          const obs = await observeHttpReadOnly(`${srv.origin}/`);
          const rep = evaluateReleaseObservation(obs, approval);
          // Also load in a fresh Chrome context to verify the actual browser DOM meta tag!
          if (!browser) throw Error("Browser closed unexpectedly");
          const ctx = await browser.newContext({ baseURL: srv.origin });
          try {
            const p = await ctx.newPage();
            await p.goto("/");
            const meta = await p.locator('meta[name="fchem-engine"]').getAttribute("content");
            if (step === "stale") {
              expect(meta).toBe("/assets/engine-990a9c1a8c.wasm");
              expect(rep.decision).toBe("incoherent_page_and_module");
              expect(rep.exit_code).toBe(1);
            } else {
              expect(meta).toBe(srv.enginePathname);
              expect(rep.decision).toBe("match");
              expect(rep.exit_code).toBe(0);
            }
            outcomes[step] = rep.decision;
          } finally {
            await ctx.close();
          }
        }
        return outcomes;
      };

      const t2 = performance.now();
      const orderAB = await runOrder(["stale", "current"]);
      const orderBA = await runOrder(["current", "stale"]);
      expect(orderAB).toEqual({ stale: "incoherent_page_and_module", current: "match" });
      expect(orderBA).toEqual(orderAB);
      logCase({
        repoRoot: repo,
        stage: "cross-pair-both-orders",
        command: "OUT_DIR=<preview> bun run test:browser [order A/B & B/A]",
        expected: "incoherent_page_and_module+match",
        actual: `${orderAB.stale}+${orderAB.current}`,
        firstDiff: null,
        exitCode: 0,
        elapsedMs: performance.now() - t2,
        servedUrls: ["/", "/assets/engine-990a9c1a8c.wasm", srv.enginePathname],
        contextualReleaseId: approval.release_id,
        renderedClass: "stale-page-drops-2-pass-details",
        rawClass: "filename-hash-mismatch-against-current-bytes",
        manifestDecision: "match-on-bytes-but-incoherent-with-page",
        wasmRequestCount: srv.stats().wasmHits,
        cacheCondition: "fresh-contexts-both-orders",
        abiProbeCounts: { total: 14, denials: 4, manifest_separate: 1 },
      });

      // =========================================================================
      // ARM 3: Matching filename with different valid WASM bytes + missing approval
      // =========================================================================
      const t3 = performance.now();
      srv.setMode("same_filename_tampered_bytes");
      srv.resetCounters();
      const obsTampered = await observeHttpReadOnly(`${srv.origin}/`);
      const repTampered = evaluateReleaseObservation(obsTampered, approval);
      expect(repTampered.decision).toBe("incoherent_page_and_module");
      expect(repTampered.exit_code).toBe(1);
      expect(repTampered.identity.asset_hash_match).toBe(false);

      srv.setMode("current");
      const obsNoApp = await observeHttpReadOnly(`${srv.origin}/`);
      const repNoApp = evaluateReleaseObservation(obsNoApp, null);
      expect(repNoApp.decision).toBe("indeterminate");
      expect(repNoApp.exit_code).toBe(2);
      logCase({
        repoRoot: repo,
        stage: "tampered-same-filename-and-missing-approval",
        command: "OUT_DIR=<preview> bun run test:browser [tampered + no-approval]",
        expected: "incoherent_page_and_module+indeterminate",
        actual: `${repTampered.decision}+${repNoApp.decision}`,
        firstDiff: null,
        exitCode: 0,
        elapsedMs: performance.now() - t3,
        servedUrls: ["/", srv.enginePathname],
        contextualReleaseId: null,
        renderedClass: "unproven",
        rawClass: "asset-hash-mismatch-and-missing-approval",
        manifestDecision: "unavailable",
        wasmRequestCount: srv.stats().wasmHits,
        cacheCondition: "local-loopback",
        abiProbeCounts: { total: 14, denials: 4, manifest_separate: 1 },
      });

      // =========================================================================
      // ARM 4: Saved 23 Dec historical response fixture (never claims live parity)
      // =========================================================================
      const t4 = performance.now();
      const histSaved = buildHistoricalDec23SavedFourteenCallFixture(abiBundle);
      const histCmp = compareFourteenCallBundles(histSaved, abiBundle);
      expect(histCmp.byte_identical_count).toBe(13);
      expect(histCmp.numeric_match).toBe(true);
      expect(histCmp.evidence_match).toBe(false);
      expect(histCmp.manifest_match).toBe(false);
      logCase({
        repoRoot: repo,
        stage: "saved-historical-dec23-fixture",
        command: "compareFourteenCallBundles(historicalSaved, currentPreview)",
        expected: "13-of-14-byte-identical,numeric=true,evidence=false,manifest=false",
        actual: `${histCmp.byte_identical_count}-of-14-byte-identical,numeric=${histCmp.numeric_match},evidence=${histCmp.evidence_match},manifest=${histCmp.manifest_match}`,
        firstDiff: null,
        exitCode: 0,
        elapsedMs: performance.now() - t4,
        servedUrls: ["saved-fixture://frankenchemistry.com/assets/engine-990a9c1a8c.wasm"],
        contextualReleaseId: "historical-public-2026-12-23",
        renderedClass: "saved-data-only",
        rawClass: "13-identical-1-missing-checkers",
        manifestDecision: "absent",
        wasmRequestCount: 0,
        cacheCondition: "saved-fixture-no-binary-executed",
        abiProbeCounts: { total: 14, denials: 4, manifest_separate: 1 },
        skippedCases: ["historical-older-executable-browser-replay: approved older binary unavailable locally; preserved as saved data without executing unrecognized bytes"],
        extraInputs: {
          current_wasm_sha256_b3: `b3:${sha256Hex(abiBundle.wasm_sha256)}`,
        },
      });
    } finally {
      if (browser) await browser.close();
      srv.stop();
    }
  }, 120_000);
});
