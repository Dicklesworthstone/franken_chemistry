/**
 * Unit, property, metamorphic, historical-witness, and loopback HTTP tests for fc-bd-001-glhim (`release-check.ts`).
 */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import {
  APPROVAL_SCHEMA,
  HISTORICAL_PUBLIC_DEC23_WITNESS,
  evaluateReleaseObservation,
  hasDuplicateJsonKeys,
  loadApprovalFromRepo,
  observeHttpReadOnly,
  parseApprovalRecord,
  probeWasmModule,
  sha256Hex,
  type EngineProbeSummary,
  type ObservedDeliveryInput,
} from "./release-check";
import { hash as siteAssetHash } from "./site-assets";

const repo = resolve(import.meta.dir, "../..");
const localWasmPath = join(repo, "web/wasm/pkg/engine.wasm");
const localWasmBytes = readFileSync(localWasmPath);
const localAssetHash = siteAssetHash(localWasmBytes);
const localProbe = probeWasmModule(localWasmBytes);

function approval() {
  return loadApprovalFromRepo(repo, { releaseId: "c2fe160a-preview", sourceRev: "c2fe160ab97b2c9269f9cd597e2097f9c2371da0" });
}

function goodHtml(enginePath = `/assets/engine-${localAssetHash}.wasm`, passesAttr = "2"): string {
  return `<!doctype html><html><head><meta name="fchem-engine" content="${enginePath}"></head><body>` +
    `<main><details class="mass-checks" data-passes="${passesAttr}"><summary><b>${passesAttr} passes</b></summary></details></main></body></html>`;
}

function baseObs(overrides: Partial<ObservedDeliveryInput> = {}): ObservedDeliveryInput {
  return {
    mode: "offline",
    observed_at: "2026-12-23T04:00:00Z",
    origin: "https://preview.local",
    requested_url: "https://preview.local/",
    final_page_url: "https://preview.local/",
    page_redirect_chain: [],
    page_html: goodHtml(),
    resolved_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
    final_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
    module_redirect_chain: [],
    module_bytes: localWasmBytes,
    ...overrides,
  };
}

function cloneProbe(p: EngineProbeSummary): EngineProbeSummary {
  return JSON.parse(JSON.stringify(p)) as EngineProbeSummary;
}

describe("fc-bd-001-glhim release-check", () => {
  test("honest preview matches its approved identity, arithmetic, evidence, and display (exit 0)", () => {
    const app = approval();
    const res = evaluateReleaseObservation(baseObs(), app);
    expect(res.decision).toBe("match");
    expect(res.exit_code).toBe(0);
    expect(res.identity.status).toBe("match");
    expect(res.arithmetic.status).toBe("match");
    expect(res.evidence.status).toBe("match");
    expect(res.display.status).toBe("match");
    expect(res.evidence.h2o_effective_passes).toBe(2);
    expect(res.evidence.isotope_effective_passes).toBe(1);
    expect(res.evidence.isotope_xcheck_outcome).toBe("xcheck/isotope-label");
    expect(res.evidence.unique_receipt_count).toBe(6);
    expect(res.evidence.denials_clean).toBe(true);
    expect(res.evidence.invalid_refusals_clean).toBe(true);
    expect(res.display.rendered_h2o_receipt_html).toContain('data-passes="2"');
  });

  test("historical 23 Dec public discrepancy: equal water bounds without manifest/checkers -> identifiable_other_release", () => {
    const app = approval();
    const oldProbe = cloneProbe(localProbe);
    oldProbe.build_manifest = null;
    oldProbe.build_manifest_raw_valid = false;
    delete oldProbe.h2o_admit.json.independent_checks;
    delete oldProbe.h2o_admit.json.effective_passes;
    delete oldProbe.isotope_admit.json.independent_checks;
    delete oldProbe.isotope_admit.json.effective_passes;
    for (const ans of Object.values(oldProbe.extra_admits)) {
      delete ans.json.independent_checks;
      delete ans.json.effective_passes;
    }

    const oldHtml = `<!doctype html><html><head><meta name="fchem-engine" content="/assets/engine-990a9c1a8c.wasm"></head><body><main>older page</main></body></html>`;
    const res = evaluateReleaseObservation(
      {
        mode: "saved_fields",
        observed_at: "2026-12-23T00:15:00Z",
        origin: "https://frankenchemistry.com",
        requested_url: "https://frankenchemistry.com/",
        final_page_url: "https://frankenchemistry.com/",
        page_redirect_chain: [],
        page_html: oldHtml,
        resolved_module_url: "https://frankenchemistry.com/assets/engine-990a9c1a8c.wasm",
        final_module_url: "https://frankenchemistry.com/assets/engine-990a9c1a8c.wasm",
        module_sha256: HISTORICAL_PUBLIC_DEC23_WITNESS.wasm_sha256,
        module_asset_hash_computed: "990a9c1a8c",
        saved_probe: oldProbe,
      },
      app,
    );
    expect(res.decision).toBe("identifiable_other_release");
    expect(res.exit_code).toBe(1);
    expect(res.matched_release_id).toBe(HISTORICAL_PUBLIC_DEC23_WITNESS.release_id);
    // Arithmetic STILL matches while evidence stays explicitly unknown_in_older_release!
    expect(res.arithmetic.status).toBe("match");
    expect(res.evidence.status).toBe("unknown_in_older_release");
    expect(res.identity.unknown_fields).toContain("build_manifest");
    expect(res.identity.unknown_fields).toContain("independent_checks");

    // Pairing a NEWER page (data-passes="2") with that older valid binary -> incoherent_page_and_module!
    const badMix = evaluateReleaseObservation(
      {
        mode: "saved_fields",
        observed_at: "2026-12-23T00:15:00Z",
        origin: "https://frankenchemistry.com",
        requested_url: "https://frankenchemistry.com/",
        final_page_url: "https://frankenchemistry.com/",
        page_redirect_chain: [],
        page_html: goodHtml("/assets/engine-990a9c1a8c.wasm", "2"),
        resolved_module_url: "https://frankenchemistry.com/assets/engine-990a9c1a8c.wasm",
        final_module_url: "https://frankenchemistry.com/assets/engine-990a9c1a8c.wasm",
        module_sha256: HISTORICAL_PUBLIC_DEC23_WITNESS.wasm_sha256,
        module_asset_hash_computed: "990a9c1a8c",
        saved_probe: oldProbe,
      },
      app,
    );
    expect(badMix.decision).toBe("incoherent_page_and_module");
    expect(badMix.exit_code).toBe(1);
  });

  test("strict approval JSON parser rejects duplicate keys and missing fields", () => {
    const app = approval();
    const raw = JSON.stringify(app);
    expect(hasDuplicateJsonKeys(raw)).toBe(false);
    expect(parseApprovalRecord(Buffer.from(raw, "utf8"), "ok.json").schema).toBe(APPROVAL_SCHEMA);

    const dup = `{"schema":"${APPROVAL_SCHEMA}","release_id":"a","release_id":"b"}`;
    expect(hasDuplicateJsonKeys(dup)).toBe(true);
    expect(() => parseApprovalRecord(Buffer.from(dup, "utf8"), "dup.json")).toThrow(/Duplicate JSON key/);

    // Duplicate key AFTER a nested object, plus escaped Unicode key alias!
    const dupAfterNested = `{"schema":"${APPROVAL_SCHEMA}","expected_manifest":{"a":1},"\\u0073chema":"evil"}`;
    expect(hasDuplicateJsonKeys(dupAfterNested)).toBe(true);
    expect(() => parseApprovalRecord(Buffer.from(dupAfterNested, "utf8"), "dup-nested.json")).toThrow(/Duplicate JSON key/);
    const dupInsideNested = `{"schema":"${APPROVAL_SCHEMA}","expected_manifest":{"a":1,"a":2}}`;
    expect(hasDuplicateJsonKeys(dupInsideNested)).toBe(true);
  });

  test("missing approval leaves a real module indeterminate", () => {
    const noApp = evaluateReleaseObservation(baseObs(), null);
    expect(noApp.decision).toBe("indeterminate");
    expect(noApp.exit_code).toBe(2);
    expect(noApp.first_difference).toContain("no release-specific approval");
  });

  // Each page case still probes the real engine. Check why the page was
  // rejected so an unrelated display error cannot make the test pass.
  test("duplicate engine metadata is rejected even when the receipts are present", () => {
    const html = goodHtml().replace("</head>", '<meta name="fchem-engine" content="/assets/engine-990a9c1a8c.wasm"></head>');
    const res = evaluateReleaseObservation(baseObs({ page_html: html }), approval());
    expect(res.decision).toBe("incoherent_page_and_module");
    expect(res.first_difference).toContain('duplicate <meta name="fchem-engine">');
    expect(res.display.status).toBe("match");
  });

  test("the approved bytes still require a versioned module path", () => {
    const res = evaluateReleaseObservation(baseObs({
      page_html: goodHtml("/engine.wasm"),
      resolved_module_url: "https://preview.local/engine.wasm",
      final_module_url: "https://preview.local/engine.wasm",
    }), approval());
    expect(res.decision).toBe("incoherent_page_and_module");
    expect(res.first_difference).toContain("non-versioned module path");
    expect(res.identity.module_sha256_match).toBeTrue();
  });

  test("a cross-origin engine reference fails even with a local final URL", () => {
    const url = `https://evil.example/assets/engine-${localAssetHash}.wasm`;
    const res = evaluateReleaseObservation(baseObs({
      page_html: goodHtml(url),
      resolved_module_url: url,
    }), approval());
    expect(res.decision).toBe("incoherent_page_and_module");
    expect(res.first_difference).toContain("cross-origin module URL");
    expect(res.observation.same_origin_module).toBeFalse();
  });

  test("renaming unidentified bytes changes the inconsistency but cannot establish a match", () => {
    const app = approval();
    const unknownBytesSha = sha256Hex("unknown-older-wasm-bytes");
    const unknownHash = siteAssetHash("unknown-older-wasm-bytes");
    const renamed = evaluateReleaseObservation(
      {
        mode: "saved_fields",
        observed_at: "2026-12-23T04:00:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        // Even if renamed to the approved filename hash, filename != computed bytes hash -> incoherent!
        page_html: goodHtml(`/assets/engine-${localAssetHash}.wasm`),
        resolved_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        module_sha256: unknownBytesSha,
        module_asset_hash_computed: unknownHash,
        saved_probe: cloneProbe(localProbe),
      },
      app,
    );
    expect(renamed.decision).toBe("incoherent_page_and_module");
    expect(renamed.first_difference).toContain("module filename hash");

    // Even when filename matches the unknown bytes' own Bun.hash, full SHA-256 is unidentified -> indeterminate!
    const unid = evaluateReleaseObservation(
      {
        mode: "saved_fields",
        observed_at: "2026-12-23T04:00:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        page_html: goodHtml(`/assets/engine-${unknownHash}.wasm`),
        resolved_module_url: `https://preview.local/assets/engine-${unknownHash}.wasm`,
        module_sha256: unknownBytesSha,
        module_asset_hash_computed: unknownHash,
        saved_probe: cloneProbe(localProbe),
      },
      app,
    );
    expect(unid.decision).toBe("indeterminate");
    expect(unid.exit_code).toBe(2);
    expect(unid.identity.unknown_fields).toContain("release_identity");
  });

  test("connection refusal makes the observation indeterminate", () => {
    const netFail = evaluateReleaseObservation(
      baseObs({ mode: "http_readonly", network_error: "ECONNREFUSED", module_bytes: null }),
      approval(),
    );
    expect(netFail.decision).toBe("indeterminate");
    expect(netFail.exit_code).toBe(2);
    expect(netFail.first_difference).toContain("ECONNREFUSED");
  });

  test("planted defects on known release: altered manifest, placeholder receipt, wrong table, repeated checker, refusal badge leak", () => {
    const app = approval();

    // 1. Altered manifest only -> changed_behavior_at_known_release (identity=incoherent, manifest_match=false, evidence=match)
    const pMan = cloneProbe(localProbe);
    pMan.build_manifest = { ...pMan.build_manifest!, file_count: 999 };
    const rMan = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pMan }), app);
    expect(rMan.decision).toBe("changed_behavior_at_known_release");
    expect(rMan.identity.status).toBe("incoherent");
    expect(rMan.identity.manifest_match).toBe(false);
    expect(rMan.evidence.status).toBe("match");

    // 2. Placeholder all-zero receipt ONLY -> changed_behavior_at_known_release (identity=match, arithmetic=match, evidence=mismatch)
    const pZero = cloneProbe(localProbe);
    pZero.h2o_admit.json.receipt = "fchem:admission-receipt:" + "0".repeat(64);
    const rZero = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pZero }), app);
    expect(rZero.decision).toBe("changed_behavior_at_known_release");
    expect(rZero.identity.status).toBe("match");
    expect(rZero.identity.manifest_match).toBe(true);
    expect(rZero.arithmetic.status).toBe("match");
    expect(rZero.evidence.status).toBe("mismatch");

    // 2b. Page-supplied version label CANNOT excuse a missing required manifest or checker field!
    const pDrop = cloneProbe(localProbe);
    pDrop.build_manifest = null;
    delete pDrop.h2o_admit.json.independent_checks;
    const labeledHtml = goodHtml().replace("<head>", `<head><meta name="fchem-release" content="${HISTORICAL_PUBLIC_DEC23_WITNESS.release_id}">`);
    const rLabeled = evaluateReleaseObservation(
      baseObs({ page_html: labeledHtml, module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pDrop }),
      app,
    );
    expect(rLabeled.decision).toBe("changed_behavior_at_known_release");
    expect(rLabeled.identity.manifest_match).toBe(false);
    expect(rLabeled.evidence.status).toBe("mismatch");

    // 2c. Dry-foam water refusal leaking a positive badge/receipt -> caught cleanly!
    const pDryLeak = cloneProbe(localProbe);
    pDryLeak.aux_replies.pu_dry_refusal.json.receipt = pDryLeak.h2o_admit.json.receipt;
    const rDryLeak = evaluateReleaseObservation(
      baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pDryLeak }),
      app,
    );
    expect(rDryLeak.decision).toBe("changed_behavior_at_known_release");
    expect(rDryLeak.evidence.denials_clean).toBe(false);

    // 3. Repeated checker (K-VER listed twice) -> changed_behavior_at_known_release
    const pRep = cloneProbe(localProbe);
    const checks = pRep.h2o_admit.json.independent_checks as Record<string, unknown>[];
    checks[1] = structuredClone(checks[0]!);
    const rRep = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pRep }), app);
    expect(rRep.decision).toBe("changed_behavior_at_known_release");
    expect(rRep.evidence.reasons.some((s) => s.includes("repeated checker"))).toBe(true);

    // 4. Wrong table digest (table suffix disagrees with primary ciaaw-2024.tsv) -> changed_behavior_at_known_release
    const pTbl = cloneProbe(localProbe);
    pTbl.h2o_admit.json.table = "ciaaw-2024.tsv@" + "a".repeat(64);
    const rTbl = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pTbl }), app);
    expect(rTbl.decision).toBe("changed_behavior_at_known_release");
    expect(rTbl.evidence.status).toBe("mismatch");

    // 5. Forged water denial leaking a receipt -> changed_behavior_at_known_release
    const pLeak = cloneProbe(localProbe);
    pLeak.denials.wide!.json.receipt = pLeak.h2o_admit.json.receipt;
    const rLeak = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pLeak }), app);
    expect(rLeak.decision).toBe("changed_behavior_at_known_release");
    expect(rLeak.evidence.denials_clean).toBe(false);

    // 6. Isotope [2]H2O falsely claiming effective_passes=2 -> changed_behavior_at_known_release
    const pIso = cloneProbe(localProbe);
    pIso.isotope_admit.json.effective_passes = 2;
    const rIso = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pIso }), app);
    expect(rIso.decision).toBe("changed_behavior_at_known_release");
    expect(rIso.evidence.status).toBe("mismatch");

    // 7. Downgraded admission colour ONLY on 2-pass H2O or 1-pass [2]H2O -> changed_behavior_at_known_release
    for (const [key, passes] of [["h2o_admit", 2], ["isotope_admit", 1]] as const) {
      const pCol = cloneProbe(localProbe);
      expect(pCol[key].json.colour).toBe("Verified");
      expect(pCol[key].json.effective_passes).toBe(passes);
      pCol[key].json.colour = "Estimated";
      const rCol = evaluateReleaseObservation(baseObs({ module_bytes: null, module_sha256: app.expected_wasm_sha256, module_asset_hash_computed: localAssetHash, saved_probe: pCol }), app);
      expect(rCol.decision).toBe("changed_behavior_at_known_release");
      expect(rCol.identity.status).toBe("match");
      expect(rCol.arithmetic.status).toBe("match");
      expect(rCol.evidence.status).toBe("mismatch");
    }
  });

  test("saved-probe completeness and schema defects fail evidence while arithmetic matches", () => {
    const app = approval();
    expect(localProbe.invalid_refusals.leading_zero?.json.code).not.toBe("FCHEM-WK-UNAVAILABLE");
    const cases: [string, (p: EngineProbeSummary) => void][] = [
      ["null checker row", (p) => { (p.h2o_admit.json.independent_checks as unknown[])[1] = null; }],
      ["missing extra admit", (p) => { delete p.extra_admits["C9H6N2O2"]; }],
      ["missing wide denial", (p) => { delete p.denials.wide; }],
      ["empty invalid_refusals", (p) => { p.invalid_refusals = {}; }],
      ["wrong leading_zero code", (p) => { p.invalid_refusals.leading_zero!.json.code = "FCHEM-WK-UNAVAILABLE"; }],
      ["missing pu_dry_refusal", (p) => { delete (p.aux_replies as Partial<EngineProbeSummary["aux_replies"]>).pu_dry_refusal; }],
    ];
    for (const [label, mutate] of cases) {
      const probe = cloneProbe(localProbe);
      mutate(probe);
      const res = evaluateReleaseObservation(
        baseObs({
          module_bytes: null,
          module_sha256: app.expected_wasm_sha256,
          module_asset_hash_computed: localAssetHash,
          saved_probe: probe,
        }),
        app,
      );
      expect(res.decision, label).toBe("changed_behavior_at_known_release");
      expect(res.evidence.status, label).toBe("mismatch");
      expect(res.arithmetic.status, label).toBe("match");
    }
  });

  test("cold and warm loopback HTTP fetch captures cache metadata and proves parity", async () => {
    const app = approval();
    let hits = 0;
    const html = goodHtml();
    const server = Bun.serve({
      port: 0,
      hostname: "127.0.0.1",
      fetch(req) {
        const path = new URL(req.url).pathname;
        hits++;
        const cacheState = hits <= 2 ? "MISS" : "HIT";
        if (path === "/") {
          return new Response(html, {
            headers: {
              "content-type": "text/html; charset=utf-8",
              "cache-control": "public, max-age=60",
              "etag": `"page-${localAssetHash}"`,
              "cf-cache-status": cacheState,
            },
          });
        }
        if (path === `/assets/engine-${localAssetHash}.wasm`) {
          return new Response(localWasmBytes, {
            headers: {
              "content-type": "application/wasm",
              "cache-control": "public, max-age=31536000, immutable",
              "etag": `"wasm-${localAssetHash}"`,
              "cf-cache-status": cacheState,
            },
          });
        }
        return new Response("Not Found", { status: 404 });
      },
    });
    try {
      const baseUrl = `http://127.0.0.1:${server.port}/`;
      const cold = evaluateReleaseObservation(await observeHttpReadOnly(baseUrl), app);
      const warm = evaluateReleaseObservation(await observeHttpReadOnly(baseUrl), app);
      expect(cold.decision).toBe("match");
      expect(warm.decision).toBe("match");
      expect(cold.observation.page_cache.cf_cache_status).toBe("MISS");
      expect(warm.observation.page_cache.cf_cache_status).toBe("HIT");
      expect(cold.observation.module_cache.etag).toBe(`"wasm-${localAssetHash}"`);
    } finally {
      server.stop(true);
    }
  });

  test("loopback HTTP redirect chain binding: same-origin redirect captured, versioned->unversioned redirect refused", async () => {
    const app = approval();
    const html = goodHtml();
    const server = Bun.serve({
      port: 0,
      hostname: "127.0.0.1",
      fetch(req: Request): Response {
        const u = new URL(req.url);
        const path = u.pathname;
        if (path === "/entry") return Response.redirect(`${u.origin}/`, 302);
        if (path === "/") return new Response(html, { headers: { "content-type": "text/html" } });
        if (path === `/assets/engine-${localAssetHash}.wasm`) {
          return Response.redirect(`${u.origin}/unversioned/engine.wasm`, 302);
        }
        if (path === "/unversioned/engine.wasm") {
          return new Response(localWasmBytes, { headers: { "content-type": "application/wasm" } });
        }
        return new Response("Not Found", { status: 404 });
      },
    });
    try {
      const obs = await observeHttpReadOnly(`http://127.0.0.1:${server.port}/entry`);
      expect(obs.page_redirect_chain).toEqual([`http://127.0.0.1:${server.port}/entry`]);
      expect(obs.module_redirect_chain).toEqual([`http://127.0.0.1:${server.port}/assets/engine-${localAssetHash}.wasm`]);
      expect(obs.final_module_url).toBe(`http://127.0.0.1:${server.port}/unversioned/engine.wasm`);
      const rep = evaluateReleaseObservation(obs, app);
      expect(rep.decision).toBe("incoherent_page_and_module");
      expect(rep.observation.versioned_asset_path).toBe(false);
    } finally {
      server.stop(true);
    }
  });
});
