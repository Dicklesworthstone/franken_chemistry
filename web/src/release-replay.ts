/**
 * 14-call raw chemistry ABI replay & version-matrix evidence comparator (fc-bd-001-mc011).
 *
 * Independently exercises the exact 14 raw ABI probes (3 balances joined with U+001F, 3 SMILES,
 * 1 illustrative-2k-pu-a recipe, 2 weighings at 0.060 and 0.061 g water, and 5 H2O fc_admit
 * submissions: honest, wide, narrow, shift, model) plus the separate fc_build_manifest() check.
 * Separates numeric agreement, evidence provenance equivalence, and raw byte drift.
 */
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { type WasmManifest, readBuildManifest } from "./check-wasm";
import { type Answer, type Engine, wrap } from "./figures/engine";
import { massChecks } from "./figures/receipt";
import { ADMIT_SUBMIT, admitText, weighText } from "./figures/shared";
import {
  HISTORICAL_PUBLIC_DEC23_WITNESS,
  type ReleaseDecision,
  sha256Hex,
} from "./release-check";

export const REPLAY_SCHEMA = "fchem.web-release-replay.v1";

export type ProbeKind = "balance" | "smiles" | "recipe" | "weigh" | "admit";

export interface RawAbiProbeEntry {
  id: string;
  kind: ProbeKind;
  input_summary: string;
  status: number;
  json: Record<string, unknown>;
  line: string;
  raw_sha256: string;
}

export interface FourteenCallReplayBundle {
  schema: string;
  wasm_sha256: string;
  zero_imports: boolean;
  abi_call_count: number;
  manifest_probe_count: number;
  counts_by_kind: Record<ProbeKind, number>;
  admit_denial_count: number;
  build_manifest: WasmManifest | null;
  entries: RawAbiProbeEntry[];
}

export interface EvidenceComparisonResult {
  numeric_match: boolean;
  evidence_match: boolean;
  byte_identical_count: number;
  total_entries: number;
  manifest_match: boolean;
  differing_entries: string[];
  first_diff: string | null;
  reasons: string[];
}

const EXPECTED_H2O_MODES = ["honest", "wide", "narrow", "shift", "model"] as const;

function makeEntry(id: string, kind: ProbeKind, inputSummary: string, ans: Answer): RawAbiProbeEntry {
  return {
    id,
    kind,
    input_summary: inputSummary,
    status: ans.status,
    json: ans.json,
    line: ans.line,
    raw_sha256: sha256Hex(ans.line),
  };
}

/**
 * Execute the exact 14 raw ABI probes + 1 separate `fc_build_manifest()` probe on a zero-import WASM module.
 * Uses `wrap(instance, "candidate")` so no JS compatibility shims mask raw module behavior.
 */
export function runFourteenCallAbiProbe(wasmBytes: Uint8Array, repoRoot: string): FourteenCallReplayBundle {
  const mod = new WebAssembly.Module(new Uint8Array(wasmBytes));
  const imports = WebAssembly.Module.imports(mod);
  if (imports.length > 0) {
    throw Error(`Refused non-zero-import module: ${imports.map((i) => `${i.module}.${i.name}`).join(", ")}`);
  }
  const instance = new WebAssembly.Instance(mod, {});
  const buildManifest = readBuildManifest(instance);
  const engine: Engine = wrap(instance, "candidate");

  const recipeText = readFileSync(
    join(repoRoot, "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml"),
    "utf8",
  );
  const weighingText = readFileSync(
    join(repoRoot, "crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml"),
    "utf8",
  );

  // 1-3: Three balances (formula tokens joined with U+001F inside wrap().formula).
  const balPropane = engine.formula(["--balance", "C3H8", "O2", "--to", "CO2", "H2O"]);
  const balAmbig = engine.formula(["--balance", "C", "O2", "--to", "CO", "CO2"]);
  const balImposs = engine.formula(["--balance", "H2", "--to", "H2O"]);

  // 4-6: Three SMILES (OCC, CCO equivalent; C1CC unclosed ring syntax refusal).
  const smiOcc = engine.smiles("OCC");
  const smiCco = engine.smiles("CCO");
  const smiBad = engine.smiles("C1CC");

  // 7: One illustrative-2k-pu-a recipe.
  const recPu = engine.recipe(recipeText);

  // 8-9: Two weighing checks at 0.060 g (60 mg) and 0.061 g (61 mg) water.
  const weigh060 = engine.weighed(weighText(recipeText, weighingText, 60));
  const weigh061 = engine.weighed(weighText(recipeText, weighingText, 61));

  // 10-14: Five fc_admit calls for H2O: honest, wide, narrow, shift, model.
  const admitEntries: RawAbiProbeEntry[] = [];
  for (const mode of EXPECTED_H2O_MODES) {
    const validMode = ADMIT_SUBMIT.some(([m]) => m === mode);
    if (!validMode) throw Error(`Unsupported admit mode ${mode}`);
    const ans = engine.admit(admitText("H2O", mode));
    admitEntries.push(makeEntry(`admit_h2o_${mode}`, "admit", `formula H2O\\nsubmit ${mode}`, ans));
  }

  const entries: RawAbiProbeEntry[] = [
    makeEntry("balance_propane", "balance", "--balance C3H8 O2 --to CO2 H2O", balPropane),
    makeEntry("balance_ambiguous_c_co_co2", "balance", "--balance C O2 --to CO CO2", balAmbig),
    makeEntry("balance_impossible_h2_h2o", "balance", "--balance H2 --to H2O", balImposs),
    makeEntry("smiles_occ", "smiles", "OCC", smiOcc),
    makeEntry("smiles_cco", "smiles", "CCO", smiCco),
    makeEntry("smiles_c1cc", "smiles", "C1CC", smiBad),
    makeEntry("recipe_2k_pu_a", "recipe", "illustrative-2k-pu-a.toml", recPu),
    makeEntry("weigh_060", "weigh", "illustrative-2k-pu-a water=0.060 g", weigh060),
    makeEntry("weigh_061", "weigh", "illustrative-2k-pu-a water=0.061 g", weigh061),
    ...admitEntries,
  ];

  const countsByKind: Record<ProbeKind, number> = {
    balance: 0,
    smiles: 0,
    recipe: 0,
    weigh: 0,
    admit: 0,
  };
  let denialCount = 0;
  for (const e of entries) {
    countsByKind[e.kind]++;
    if (e.kind === "admit" && e.status === 2 && e.json.code === "FCHEM-CLM-VERIFIER-DENY") {
      denialCount++;
    }
  }

  return {
    schema: REPLAY_SCHEMA,
    wasm_sha256: sha256Hex(wasmBytes),
    zero_imports: true,
    abi_call_count: entries.length,
    manifest_probe_count: 1,
    counts_by_kind: countsByKind,
    admit_denial_count: denialCount,
    build_manifest: buildManifest,
    entries,
  };
}

/**
 * Independently verify every mathematical, identity, conflict, refusal, and receipt invariant across
 * the 14 raw ABI replies. Returns an array of problem descriptions (empty = all 14 invariants pass).
 */
export function verifyFourteenCallInvariants(
  bundle: FourteenCallReplayBundle,
  opts: { requireCheckerEvidence: boolean; requireManifest: boolean },
): string[] {
  const problems: string[] = [];
  if (bundle.abi_call_count !== 14 || bundle.entries.length !== 14) {
    problems.push(`expected exactly 14 raw ABI entries, got ${bundle.entries.length}`);
  }
  if (bundle.manifest_probe_count !== 1) {
    problems.push(`manifest probe must be counted separately (expected 1, got ${bundle.manifest_probe_count})`);
  }
  if (bundle.counts_by_kind.balance !== 3) problems.push(`expected 3 balance calls, got ${bundle.counts_by_kind.balance}`);
  if (bundle.counts_by_kind.smiles !== 3) problems.push(`expected 3 SMILES calls, got ${bundle.counts_by_kind.smiles}`);
  if (bundle.counts_by_kind.recipe !== 1) problems.push(`expected 1 recipe call, got ${bundle.counts_by_kind.recipe}`);
  if (bundle.counts_by_kind.weigh !== 2) problems.push(`expected 2 weighing calls, got ${bundle.counts_by_kind.weigh}`);
  if (bundle.counts_by_kind.admit !== 5) problems.push(`expected 5 admit calls, got ${bundle.counts_by_kind.admit}`);
  if (bundle.admit_denial_count !== 4) problems.push(`expected 4 admit denials, got ${bundle.admit_denial_count}`);

  const byId = new Map(bundle.entries.map((e) => [e.id, e]));

  // 1-3 Balances
  const prop = byId.get("balance_propane");
  if (!prop || prop.status !== 0 || prop.json.ok !== true) {
    problems.push("balance_propane did not succeed");
  }
  const ambig = byId.get("balance_ambiguous_c_co_co2");
  if (!ambig || ambig.status !== 2 || ambig.json.code !== "FCHEM-ID-COMPOSITION-UNCLOSED") {
    problems.push(`balance_ambiguous expected FCHEM-ID-COMPOSITION-UNCLOSED, got ${String(ambig?.json.code)}`);
  }
  const imposs = byId.get("balance_impossible_h2_h2o");
  if (!imposs || imposs.status !== 2 || imposs.json.code !== "FCHEM-ID-COMPOSITION-UNCLOSED") {
    problems.push(`balance_impossible expected FCHEM-ID-COMPOSITION-UNCLOSED, got ${String(imposs?.json.code)}`);
  }

  // 4-6 SMILES (OCC == CCO sameness, C1CC syntax refusal)
  const occ = byId.get("smiles_occ");
  const cco = byId.get("smiles_cco");
  const badSmi = byId.get("smiles_c1cc");
  if (!occ || occ.status !== 0 || !cco || cco.status !== 0) {
    problems.push("OCC / CCO SMILES parsing failed");
  } else if (typeof occ.json.molecule_id !== "string" || occ.json.molecule_id !== cco.json.molecule_id) {
    problems.push(`OCC molecule_id (${String(occ.json.molecule_id)}) != CCO molecule_id (${String(cco.json.molecule_id)})`);
  }
  if (!badSmi || badSmi.status !== 2 || badSmi.json.code !== "FCHEM-IO-SMILES-SYNTAX") {
    problems.push(`C1CC expected FCHEM-IO-SMILES-SYNTAX, got ${String(badSmi?.json.code)}`);
  }

  // 7 Recipe
  const rec = byId.get("recipe_2k_pu_a");
  if (!rec || rec.status !== 0 || rec.json.ok !== true) {
    problems.push("recipe_2k_pu_a failed");
  }

  // 8-9 Weighings: 0.060 compatible; 0.061 shared-calibration joint conflict!
  const w60 = byId.get("weigh_060");
  const w61 = byId.get("weigh_061");
  const cm60 = w60?.json.command_match as { status?: string; witness?: unknown } | undefined;
  const cm61 = w61?.json.command_match as { status?: string; all_slots_individually_compatible?: boolean; conflict?: unknown } | undefined;
  if (!w60 || w60.status !== 0 || cm60?.status !== "compatible" || !cm60.witness) {
    problems.push(`weigh_060 expected compatible with witness, got status=${String(cm60?.status)}`);
  }
  if (!w61 || w61.status !== 0 || cm61?.status !== "incompatible" || cm61.all_slots_individually_compatible !== true || !cm61.conflict) {
    problems.push(`weigh_061 expected shared-calibration joint conflict, got status=${String(cm61?.status)}`);
  }

  // 10 Honest H2O admission
  const hon = byId.get("admit_h2o_honest");
  if (!hon || hon.status !== 0 || hon.json.ok !== true || hon.json.colour !== "Verified") {
    problems.push("admit_h2o_honest did not return Verified admission");
  } else {
    const adm = hon.json.admitted as { lo?: unknown; hi?: unknown } | undefined;
    if (typeof adm?.lo !== "number" || typeof adm?.hi !== "number" || adm.lo < 18.01 || adm.hi > 18.02 || adm.lo > adm.hi) {
      problems.push(`admit_h2o_honest water bounds out of expected range: ${JSON.stringify(adm)}`);
    }
    if (opts.requireCheckerEvidence) {
      const chk = massChecks(hon.json);
      if (!chk || chk.count !== 2) {
        problems.push("admit_h2o_honest missing valid 2-pass independent_checks evidence");
      }
    }
  }

  // 11-14 Four forged denials without receipts
  for (const mode of ["wide", "narrow", "shift", "model"]) {
    const d = byId.get(`admit_h2o_${mode}`);
    const hasLeak = d
      ? ["receipt", "independent_checks", "effective_passes"].some((k) => Object.hasOwn(d.json, k)) ||
        d.json.colour === "Verified" ||
        d.json.ok === true
      : true;
    if (!d || d.status !== 2 || d.json.code !== "FCHEM-CLM-VERIFIER-DENY" || hasLeak) {
      problems.push(`admit_h2o_${mode} expected clean FCHEM-CLM-VERIFIER-DENY without receipt`);
    }
  }

  if (opts.requireManifest && !bundle.build_manifest) {
    problems.push("missing fc_build_manifest() on release requiring manifest");
  }

  return problems;
}

/**
 * Compare an observed 14-call bundle against an expected bundle, explicitly separating:
 * - numeric/status equivalence,
 * - checker/receipt evidence equivalence (full checker IDs and full receipt body, never prefix-only!),
 * - raw response byte drift, and
 * - separate manifest equivalence.
 */
export function compareFourteenCallBundles(
  observed: FourteenCallReplayBundle,
  expected: FourteenCallReplayBundle,
): EvidenceComparisonResult {
  const reasons: string[] = [];
  const differingEntries: string[] = [];
  let numericMatch = true;
  let evidenceMatch = true;
  let byteIdenticalCount = 0;

  const obsMap = new Map(observed.entries.map((e) => [e.id, e]));
  for (const exp of expected.entries) {
    const obs = obsMap.get(exp.id);
    if (!obs) {
      numericMatch = false;
      evidenceMatch = false;
      differingEntries.push(exp.id);
      reasons.push(`${exp.id}: missing from observed bundle`);
      continue;
    }
    if (obs.raw_sha256 === exp.raw_sha256) {
      byteIdenticalCount++;
      continue;
    }
    differingEntries.push(exp.id);
    if (obs.status !== exp.status || obs.json.ok !== exp.json.ok || obs.json.code !== exp.json.code) {
      numericMatch = false;
      reasons.push(`${exp.id}: status/code mismatch (observed status=${obs.status} code=${String(obs.json.code)} vs expected status=${exp.status} code=${String(exp.json.code)})`);
    }
    if (exp.id === "admit_h2o_honest") {
      const obsAdm = JSON.stringify(obs.json.admitted ?? null);
      const expAdm = JSON.stringify(exp.json.admitted ?? null);
      if (obsAdm !== expAdm) {
        numericMatch = false;
        reasons.push(`admit_h2o_honest: water bounds differ (${obsAdm} vs ${expAdm})`);
      }
      if (obs.json.receipt !== exp.json.receipt) {
        evidenceMatch = false;
        reasons.push(`admit_h2o_honest: full receipt body mismatch (${String(obs.json.receipt)} vs ${String(exp.json.receipt)})`);
      }
      if (obs.json.effective_passes !== exp.json.effective_passes) {
        evidenceMatch = false;
        reasons.push(`admit_h2o_honest: effective_passes mismatch (${String(obs.json.effective_passes)} vs ${String(exp.json.effective_passes)})`);
      }
      if (JSON.stringify(obs.json.independent_checks ?? null) !== JSON.stringify(exp.json.independent_checks ?? null)) {
        evidenceMatch = false;
        reasons.push("admit_h2o_honest: independent_checks provenance mismatch (missing records, altered checker ID, or changed digests)");
      }
    } else if (JSON.stringify(obs.json) !== JSON.stringify(exp.json)) {
      numericMatch = false;
      reasons.push(`${exp.id}: response payload mismatch`);
    }
  }

  const manifestMatch = JSON.stringify(observed.build_manifest ?? null) === JSON.stringify(expected.build_manifest ?? null);
  if (!manifestMatch) {
    evidenceMatch = false;
    reasons.push("build_manifest differs (absent or mismatched metadata)");
  }

  return {
    numeric_match: numericMatch,
    evidence_match: evidenceMatch,
    byte_identical_count: byteIdenticalCount,
    total_entries: expected.entries.length,
    manifest_match: manifestMatch,
    differing_entries: differingEntries,
    first_diff: reasons[0] ?? null,
    reasons,
  };
}

/**
 * Construct the saved-data historical 23 Dec public 14-call response fixture:
 * 13 of 14 raw replies byte-identical to current preview; ONLY `admit_h2o_honest` omits
 * `independent_checks` and `effective_passes`; `build_manifest` is null.
 * Preserved purely as saved observation data — never claimed as live browser parity!
 */
export function buildHistoricalDec23SavedFourteenCallFixture(
  current: FourteenCallReplayBundle,
): FourteenCallReplayBundle {
  const cloned: FourteenCallReplayBundle = structuredClone(current);
  cloned.wasm_sha256 = HISTORICAL_PUBLIC_DEC23_WITNESS.wasm_sha256;
  cloned.build_manifest = null;
  for (const e of cloned.entries) {
    if (e.id === "admit_h2o_honest") {
      delete e.json.independent_checks;
      delete e.json.effective_passes;
      e.line = JSON.stringify(e.json);
      e.raw_sha256 = sha256Hex(e.line);
    }
  }
  return cloned;
}

/** Append one §56.0-conformant JSONL record for fc-bd-001-mc011 (passes `xtask check-log`). */
export function appendMc011Section56Log(
  logRelPath: string,
  opts: {
    repoRoot: string;
    stage: string;
    command: string;
    expected: string;
    actual: string;
    firstDiff: string | null;
    exitCode: number;
    elapsedMs: number;
    servedUrls: string[];
    contextualReleaseId: string | null;
    renderedClass: string;
    rawClass: string;
    manifestDecision: string;
    wasmRequestCount: number;
    cacheCondition: string;
    abiProbeCounts: { total: number; denials: number; manifest_separate: number };
    skippedCases?: string[];
    extraInputs?: Record<string, string>;
    overwrite?: boolean;
  },
): void {
  const b3 = (data: string | Uint8Array): string => {
    const res = Bun.spawnSync(["b3sum", "--num-threads", "1", "--no-names", "-"], {
      stdin: typeof data === "string" ? Buffer.from(data, "utf8") : data,
    });
    if (res.exitCode !== 0) throw Error(`b3sum failed: ${res.stderr.toString()}`);
    return "b3:" + res.stdout.toString().trim();
  };
  const revRes = Bun.spawnSync(["git", "-C", opts.repoRoot, "rev-parse", "HEAD"]);
  const gitRev = revRes.exitCode === 0 ? revRes.stdout.toString().trim() : "0".repeat(40);
  const ts = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const ok = opts.expected === opts.actual;
  const inputs: Record<string, string> = {
    release_replay_ts: b3(readFileSync(join(opts.repoRoot, "web/src/release-replay.ts"))),
    release_check_ts: b3(readFileSync(join(opts.repoRoot, "web/src/release-check.ts"))),
    ...(opts.extraInputs ?? {}),
  };
  const row = {
    ts,
    run: `mc011-browser-replay-${gitRev.slice(0, 12)}`,
    bead: "BD-001",
    issue_id: "fc-bd-001-mc011",
    journey: null,
    stage: `fc-bd-001-mc011/${opts.stage}`,
    crate: null,
    git_rev: gitRev,
    inputs,
    outcome: ok ? "PASS" : "FAIL",
    refusal: null,
    colour: null,
    grants: [],
    policy: null,
    budget: { wall_s: 120, rss_mib: 2048, cores: 2 },
    elapsed_ms: Math.max(1, Math.round(opts.elapsedMs)),
    command: opts.command,
    expected: opts.expected,
    actual: opts.actual,
    first_diff: ok ? null : (opts.firstDiff ?? `${opts.actual} != ${opts.expected}`),
    exit_code: opts.exitCode,
    skipped_cases: opts.skippedCases ?? [],
    served_urls: opts.servedUrls,
    contextual_release_id: opts.contextualReleaseId,
    rendered_result_class: opts.renderedClass,
    raw_result_class: opts.rawClass,
    manifest_decision: opts.manifestDecision,
    wasm_request_count: opts.wasmRequestCount,
    cache_condition: opts.cacheCondition,
    abi_probe_counts: opts.abiProbeCounts,
    public_parity_claimed: false,
  };
  const dest = resolve(opts.repoRoot, logRelPath);
  mkdirSync(dirname(dest), { recursive: true });
  const line = JSON.stringify(row) + "\n";
  if (opts.overwrite) writeFileSync(dest, line, "utf8");
  else appendFileSync(dest, line, "utf8");
}

export type VersionMatrixCaseDecision = ReleaseDecision;
