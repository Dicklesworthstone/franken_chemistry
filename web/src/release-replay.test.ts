/**
 * Unit and metamorphic tests for fc-bd-001-mc011 (`web/src/release-replay.ts`):
 * 14-call raw ABI inventory, evidence-only drift (checker ID & receipt body with shared prefix),
 * 23 Dec saved-field historical fixture (13/14 byte-identical, honest H2O + manifest absent),
 * and full 2x2 coherent / cross-pair / altered-bytes / missing-approval version matrix.
 */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import {
  HISTORICAL_PUBLIC_DEC23_WITNESS,
  evaluateReleaseObservation,
  loadApprovalFromRepo,
  probeWasmModule,
  sha256Hex,
  type EngineProbeSummary,
} from "./release-check";
import {
  buildHistoricalDec23SavedFourteenCallFixture,
  compareFourteenCallBundles,
  runFourteenCallAbiProbe,
  verifyFourteenCallInvariants,
} from "./release-replay";
import { hash as siteAssetHash } from "./site-assets";

const repo = resolve(import.meta.dir, "../..");
const localWasmBytes = readFileSync(join(repo, "web/wasm/pkg/engine.wasm"));
const localAssetHash = siteAssetHash(localWasmBytes);
const localApproval = loadApprovalFromRepo(repo, {
  releaseId: "c2fe160a-preview",
  sourceRev: "c2fe160ab97b2c9269f9cd597e2097f9c2371da0",
});
const currentBundle = runFourteenCallAbiProbe(localWasmBytes, repo);
const historicalSavedBundle = buildHistoricalDec23SavedFourteenCallFixture(currentBundle);
const localProbe = probeWasmModule(localWasmBytes);

describe("fc-bd-001-mc011 14-call ABI replay and evidence matrix", () => {
  test("14 raw ABI entries include 3 balances, 3 SMILES, 1 recipe, 2 weighings, 5 admits (4 denials) plus 1 separate manifest probe", () => {
    expect(currentBundle.zero_imports).toBe(true);
    expect(currentBundle.abi_call_count).toBe(14);
    expect(currentBundle.manifest_probe_count).toBe(1);
    expect(currentBundle.counts_by_kind).toEqual({
      balance: 3,
      smiles: 3,
      recipe: 1,
      weigh: 2,
      admit: 5,
    });
    expect(currentBundle.admit_denial_count).toBe(4);
    expect(currentBundle.build_manifest).not.toBeNull();

    const problems = verifyFourteenCallInvariants(currentBundle, {
      requireCheckerEvidence: true,
      requireManifest: true,
    });
    expect(problems).toEqual([]);

    const selfCmp = compareFourteenCallBundles(currentBundle, currentBundle);
    expect(selfCmp.numeric_match).toBe(true);
    expect(selfCmp.evidence_match).toBe(true);
    expect(selfCmp.manifest_match).toBe(true);
    expect(selfCmp.byte_identical_count).toBe(14);
    expect(selfCmp.first_diff).toBeNull();
  });

  test("historical 23 Dec saved-field fixture: 13 of 14 replies byte-identical, only honest H2O & manifest differ", () => {
    // Passes relative to its OWN older declaration (manifest/checkers not required)!
    const oldProblems = verifyFourteenCallInvariants(historicalSavedBundle, {
      requireCheckerEvidence: false,
      requireManifest: false,
    });
    expect(oldProblems).toEqual([]);

    // Fails relative to the CURRENT declaration requiring 2-pass evidence + manifest!
    const asCurrentProblems = verifyFourteenCallInvariants(historicalSavedBundle, {
      requireCheckerEvidence: true,
      requireManifest: true,
    });
    expect(asCurrentProblems.length).toBeGreaterThanOrEqual(2);

    // Direct 14-call comparison proves 13/14 byte-identical, numeric_match=true, evidence_match=false, manifest_match=false!
    const cmp = compareFourteenCallBundles(historicalSavedBundle, currentBundle);
    expect(cmp.byte_identical_count).toBe(13);
    expect(cmp.differing_entries).toEqual(["admit_h2o_honest"]);
    expect(cmp.numeric_match).toBe(true);
    expect(cmp.evidence_match).toBe(false);
    expect(cmp.manifest_match).toBe(false);
  });

  test("evidence-only mutations: changing only checker ID or only receipt body (same prefix) fails evidence while keeping numeric match", () => {
    // 1. Change ONLY secondary checker ID ("fchem-xcheck" -> "fchem-xcheck-other")
    const alteredChecker = structuredClone(currentBundle);
    const honA = alteredChecker.entries.find((e) => e.id === "admit_h2o_honest");
    expect(honA).toBeDefined();
    if (honA) {
      const checks = honA.json.independent_checks as Record<string, unknown>[];
      const second = checks[1];
      if (second) second.checker = "fchem-xcheck-other";
      honA.line = JSON.stringify(honA.json);
      honA.raw_sha256 = sha256Hex(honA.line);
    }
    const cmpChecker = compareFourteenCallBundles(alteredChecker, currentBundle);
    expect(cmpChecker.numeric_match).toBe(true);
    expect(cmpChecker.evidence_match).toBe(false);
    expect(cmpChecker.byte_identical_count).toBe(13);
    expect(cmpChecker.first_diff).toContain("independent_checks");

    // 2. Change ONLY the receipt body AFTER the `fchem:admission-receipt:` prefix (prefix still matches!)
    const alteredReceipt = structuredClone(currentBundle);
    const honB = alteredReceipt.entries.find((e) => e.id === "admit_h2o_honest");
    expect(honB).toBeDefined();
    if (honB) {
      const origReceipt = String(honB.json.receipt);
      const flipped = origReceipt.slice(0, -1) + (origReceipt.endsWith("0") ? "1" : "0");
      expect(flipped.startsWith("fchem:admission-receipt:")).toBe(true);
      honB.json.receipt = flipped;
      honB.line = JSON.stringify(honB.json);
      honB.raw_sha256 = sha256Hex(honB.line);
    }
    const cmpReceipt = compareFourteenCallBundles(alteredReceipt, currentBundle);
    expect(cmpReceipt.numeric_match).toBe(true);
    expect(cmpReceipt.evidence_match).toBe(false);
    expect(cmpReceipt.first_diff).toContain("full receipt body mismatch");
  });

  test("version matrix: coherent current, coherent old, both cross-pairs, matching filename with altered bytes, missing approval", () => {
    const oldProbe: EngineProbeSummary = structuredClone(localProbe);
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

    const currHtml = `<!doctype html><html><head><meta name="fchem-engine" content="/assets/engine-${localAssetHash}.wasm"></head><body><main><details class="mass-checks" data-passes="2"></details></main></body></html>`;
    const oldHtml = `<!doctype html><html><head><meta name="fchem-engine" content="/assets/engine-990a9c1a8c.wasm"></head><body><main>old</main></body></html>`;

    // Pair A: coherent current -> match (exit 0)
    const rCurr = evaluateReleaseObservation(
      {
        mode: "offline",
        observed_at: "2026-12-23T04:40:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        page_html: currHtml,
        resolved_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        final_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        module_bytes: localWasmBytes,
      },
      localApproval,
    );
    expect(rCurr.decision).toBe("match");
    expect(rCurr.exit_code).toBe(0);

    // Pair B: coherent old saved fixture -> identifiable_other_release (exit 1) against current approval
    const rOld = evaluateReleaseObservation(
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
      localApproval,
    );
    expect(rOld.decision).toBe("identifiable_other_release");
    expect(rOld.exit_code).toBe(1);
    expect(rOld.arithmetic.status).toBe("match");
    expect(rOld.evidence.status).toBe("unknown_in_older_release");

    // Cross-pair 1: old page paired with current binary -> incoherent_page_and_module (exit 1)
    const rCross1 = evaluateReleaseObservation(
      {
        mode: "offline",
        observed_at: "2026-12-23T04:40:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        page_html: oldHtml,
        resolved_module_url: "https://preview.local/assets/engine-990a9c1a8c.wasm",
        final_module_url: "https://preview.local/assets/engine-990a9c1a8c.wasm",
        module_bytes: localWasmBytes,
      },
      localApproval,
    );
    expect(rCross1.decision).toBe("incoherent_page_and_module");
    expect(rCross1.exit_code).toBe(1);

    // Cross-pair 2: current page (2-pass details) paired with old binary -> incoherent_page_and_module (exit 1)
    const rCross2 = evaluateReleaseObservation(
      {
        mode: "saved_fields",
        observed_at: "2026-12-23T04:40:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        page_html: currHtml.replace(localAssetHash, "990a9c1a8c"),
        resolved_module_url: "https://preview.local/assets/engine-990a9c1a8c.wasm",
        final_module_url: "https://preview.local/assets/engine-990a9c1a8c.wasm",
        module_sha256: HISTORICAL_PUBLIC_DEC23_WITNESS.wasm_sha256,
        module_asset_hash_computed: "990a9c1a8c",
        saved_probe: oldProbe,
      },
      localApproval,
    );
    expect(rCross2.decision).toBe("incoherent_page_and_module");
    expect(rCross2.exit_code).toBe(1);

    // Same filename, different valid WASM bytes (valid 7-byte custom section appended) -> incoherent_page_and_module (exit 1)!
    const customSection = new Uint8Array([0x00, 0x05, 0x04, 0x74, 0x65, 0x73, 0x74]);
    const alteredValidWasm = new Uint8Array(localWasmBytes.byteLength + customSection.byteLength);
    alteredValidWasm.set(localWasmBytes);
    alteredValidWasm.set(customSection, localWasmBytes.byteLength);
    const rSameName = evaluateReleaseObservation(
      {
        mode: "offline",
        observed_at: "2026-12-23T04:40:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        page_html: currHtml,
        resolved_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        final_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        module_bytes: alteredValidWasm,
      },
      localApproval,
    );
    expect(rSameName.decision).toBe("incoherent_page_and_module");
    expect(rSameName.exit_code).toBe(1);
    expect(rSameName.identity.asset_hash_match).toBe(false);

    // Missing approval -> indeterminate (exit 2), separated cleanly from incoherence!
    const rNoApp = evaluateReleaseObservation(
      {
        mode: "offline",
        observed_at: "2026-12-23T04:40:00Z",
        origin: "https://preview.local",
        requested_url: "https://preview.local/",
        final_page_url: "https://preview.local/",
        page_redirect_chain: [],
        page_html: currHtml,
        resolved_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        final_module_url: `https://preview.local/assets/engine-${localAssetHash}.wasm`,
        module_bytes: localWasmBytes,
      },
      null,
    );
    expect(rNoApp.decision).toBe("indeterminate");
    expect(rNoApp.exit_code).toBe(2);
  });
});
