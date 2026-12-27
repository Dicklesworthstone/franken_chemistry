/**
 * Read-only chemistry engine & receipt release-parity checker (fc-bd-001-glhim).
 *
 * Compares an observed web page + referenced WebAssembly module (offline directory/files or read-only HTTP)
 * against a named approval record, keeping identity, arithmetic, checker evidence, raw replies, and display
 * strictly separate. Never mutates approved digests, never publishes, never infers checker execution from
 * equal numbers, and never synthesizes an approval record from the artifact under test.
 */
import { existsSync, readFileSync, appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { type WasmManifest, manifestProblem, readBuildManifest, readReviewRecord, validManifest } from "./check-wasm";
import { enginePins } from "./engine-pin";
import { type Answer, type Engine, wrap } from "./figures/engine";
import { massChecks, receiptHtml } from "./figures/receipt";
import { ADMIT_SUBMIT, admitText, FOAM, foamArgs } from "./figures/shared";
import { hash as siteAssetHash } from "./site-assets";

export const RELEASE_CHECK_SCHEMA = "fchem.web-release-check.v1";
export const APPROVAL_SCHEMA = "fchem.web-release-approval.v1";

/** Historical 23 Dec 2026 public witness (recorded for identifying older deliveries, never an approval for new releases). */
export const HISTORICAL_PUBLIC_DEC23_WITNESS: KnownReleaseWitness = {
  release_id: "historical-public-2026-12-23",
  description: "Public 23 Dec UTC delivery observed without fc_build_manifest() or independent_checks",
  wasm_sha256: "70059fcbe5823a91d501a853611c121ab531722dee06472a4cbee611f02a6c1c",
  expected_asset_hash: "990a9c1a8c",
  require_manifest: false,
  require_checker_evidence: false,
  unknown_older_fields: ["build_manifest", "independent_checks", "effective_passes"],
};

export interface KnownReleaseWitness {
  release_id: string;
  description: string;
  wasm_sha256: string;
  expected_asset_hash?: string;
  expected_manifest?: WasmManifest;
  require_manifest: boolean;
  require_checker_evidence: boolean;
  unknown_older_fields: string[];
}

export interface ExpectedScope {
  h2o_effective_passes: number;
  isotope_effective_passes: number;
  isotope_xcheck_outcome: string;
  primary_checker: string;
  secondary_checker: string;
  primary_crates: string[];
  secondary_crates: string[];
  primary_tables: string[];
  secondary_tables: string[];
  expected_code_b3?: Record<string, string>;
  expected_tables_b3?: Record<string, string>;
  toolchain_suffix: string;
  require_manifest: boolean;
  require_versioned_asset_path: boolean;
}

export interface ReleaseApproval {
  schema: string;
  release_id: string;
  source_rev: string;
  review_path: string;
  review_sha256: string;
  manifest_path: string;
  manifest_sha256: string;
  expected_wasm_sha256: string;
  expected_asset_hash?: string;
  expected_manifest: WasmManifest;
  expected_scope: ExpectedScope;
  known_other_releases?: KnownReleaseWitness[];
}

export type ReleaseDecision =
  | "match"
  | "identifiable_other_release"
  | "incoherent_page_and_module"
  | "changed_behavior_at_known_release"
  | "indeterminate";

export interface CacheMetadata {
  status?: number;
  cache_control?: string | null;
  etag?: string | null;
  cf_cache_status?: string | null;
  age?: string | null;
  last_modified?: string | null;
  content_type?: string | null;
}

export interface ObservedDeliveryInput {
  mode: "offline" | "http_readonly" | "saved_fields";
  observed_at: string;
  origin: string;
  requested_url: string;
  final_page_url: string;
  page_redirect_chain: string[];
  page_html: string;
  page_sha256?: string;
  page_cache?: CacheMetadata;
  resolved_module_url?: string | null;
  final_module_url?: string | null;
  module_redirect_chain?: string[];
  module_bytes?: Uint8Array | null;
  module_sha256?: string | null;
  module_asset_hash_computed?: string | null;
  module_cache?: CacheMetadata;
  /** Optional saved-field probe results when no executable binary is supplied (e.g. historical discrepancy fixture). */
  saved_probe?: EngineProbeSummary;
  network_error?: string | null;
}

export interface EngineProbeSummary {
  zero_imports: boolean;
  imports: string[];
  abi_exports: string[];
  build_manifest: WasmManifest | null;
  build_manifest_raw_valid: boolean;
  h2o_admit: Answer;
  isotope_admit: Answer;
  extra_admits: Record<string, Answer>;
  denials: Record<string, Answer>;
  invalid_refusals: Record<string, Answer>;
  aux_replies: {
    pu_default: Answer;
    pu_dry_refusal: Answer;
    smiles_ibuprofen: Answer;
    balance_octane: Answer;
  };
}

export interface ReleaseCheckReport {
  schema: string;
  decision: ReleaseDecision;
  exit_code: number;
  requested_release_id: string | null;
  matched_release_id: string | null;
  preview_or_live: "offline" | "http_readonly" | "saved_fields";
  observation: {
    observed_at: string;
    origin: string;
    requested_url: string;
    final_page_url: string;
    page_redirect_chain: string[];
    page_sha256: string;
    page_bytes: number;
    page_cache: CacheMetadata;
    module_meta_tags: string[];
    resolved_module_url: string | null;
    final_module_url: string | null;
    module_redirect_chain: string[];
    module_sha256: string | null;
    module_bytes: number | null;
    module_asset_hash_computed: string | null;
    module_asset_hash_in_url: string | null;
    module_cache: CacheMetadata;
    same_origin_module: boolean;
    versioned_asset_path: boolean;
    abi_exports: string[];
    embedded_manifest: WasmManifest | null;
  };
  identity: {
    status: "match" | "identifiable_other_release" | "incoherent" | "indeterminate";
    module_sha256_match: boolean;
    manifest_match: boolean;
    asset_hash_match: boolean;
    page_coherent: boolean;
    unknown_fields: string[];
    reasons: string[];
  };
  arithmetic: {
    status: "match" | "mismatch" | "unavailable";
    water_bounds: { lo: number; hi: number } | null;
    isotope_bounds: { lo: number; hi: number } | null;
    reasons: string[];
  };
  evidence: {
    status: "match" | "mismatch" | "unknown_in_older_release" | "unavailable";
    h2o_effective_passes: number | null;
    isotope_effective_passes: number | null;
    isotope_xcheck_outcome: string | null;
    unique_receipt_count: number;
    h2o_receipt_id: string | null;
    isotope_receipt_id: string | null;
    denials_clean: boolean;
    invalid_refusals_clean: boolean;
    reasons: string[];
  };
  display: {
    status: "match" | "mismatch" | "unavailable";
    page_has_receipt_details: boolean;
    page_passes_attrs: string[];
    rendered_h2o_receipt_html: string | null;
    reasons: string[];
  };
  raw_replies: {
    h2o_admit_sha256: string | null;
    isotope_admit_sha256: string | null;
    pu_default_sha256: string | null;
    smiles_ibuprofen_sha256: string | null;
    balance_octane_sha256: string | null;
  };
  reasons: string[];
  first_difference: string | null;
}

const HEX64_RE = /^[0-9a-f]{64}$/;
const B3_RE = /^b3:[0-9a-f]{64}$/;
const RECEIPT_RE = /^fchem:admission-receipt:[0-9a-f]{64}$/;
const PLACEHOLDER_RECEIPT_RE = /^fchem:admission-receipt:(0{64}|f{64}|([0-9a-f]{2})\2{31})$/;
const VERSIONED_ENGINE_PATH_RE = /^\/assets\/engine-([0-9a-f]{10})\.wasm$/;

export function sha256Hex(data: string | Uint8Array): string {
  return Bun.SHA256.hash(data, "hex");
}

/** Strict duplicate-key rejecting JSON parser for approval records. */
export function parseApprovalRecord(bytes: Uint8Array, pathLabel: string): ReleaseApproval {
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let text: string;
  let parsed: unknown;
  try {
    text = decoder.decode(bytes);
    parsed = JSON.parse(text);
  } catch (cause) {
    throw Error(`Invalid approval JSON in ${pathLabel}`, { cause });
  }
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw Error(`Approval record must be a JSON object in ${pathLabel}`);
  }
  // Check top-level duplicate keys explicitly (and nested object duplicate keys via scanner).
  if (hasDuplicateJsonKeys(text)) {
    throw Error(`Duplicate JSON key in approval record ${pathLabel}`);
  }
  const a = parsed as Partial<ReleaseApproval>;
  if (a.schema !== APPROVAL_SCHEMA) {
    throw Error(`Unsupported approval schema ${String(a.schema)} in ${pathLabel}`);
  }
  if (!a.release_id || typeof a.release_id !== "string" || !a.release_id.trim()) {
    throw Error(`Missing release_id in ${pathLabel}`);
  }
  if (!a.source_rev || typeof a.source_rev !== "string" || !/^[0-9a-f]{40}$/.test(a.source_rev)) {
    throw Error(`Invalid 40-hex source_rev in ${pathLabel}`);
  }
  if (!a.expected_wasm_sha256 || !HEX64_RE.test(a.expected_wasm_sha256)) {
    throw Error(`Invalid expected_wasm_sha256 in ${pathLabel}`);
  }
  if (!a.review_sha256 || !HEX64_RE.test(a.review_sha256) || !a.manifest_sha256 || !HEX64_RE.test(a.manifest_sha256)) {
    throw Error(`Missing or invalid review_sha256 / manifest_sha256 in ${pathLabel}`);
  }
  if (!validManifest(a.expected_manifest)) {
    throw Error(`Invalid expected_manifest in ${pathLabel}`);
  }
  if (a.expected_manifest.wasm_sha256 && a.expected_manifest.wasm_sha256 !== a.expected_wasm_sha256) {
    throw Error(`Conflicting expected_wasm_sha256 vs expected_manifest.wasm_sha256 in ${pathLabel}`);
  }
  if (!a.expected_scope || typeof a.expected_scope !== "object") {
    throw Error(`Missing expected_scope in ${pathLabel}`);
  }
  return a as ReleaseApproval;
}

/** Detect duplicate keys at any nesting level of valid JSON text (including escaped Unicode aliases). */
export function hasDuplicateJsonKeys(text: string): boolean {
  let i = 0;
  const n = text.length;
  const skipWs = () => {
    while (i < n && (text[i] === " " || text[i] === "\t" || text[i] === "\n" || text[i] === "\r")) i++;
  };
  const readString = (): string => {
    const start = i;
    i++; // opening "
    while (i < n) {
      const ch = text[i];
      if (ch === "\\") {
        i += 2;
      } else if (ch === '"') {
        i++;
        try {
          return JSON.parse(text.slice(start, i)) as string;
        } catch {
          return "";
        }
      } else {
        i++;
      }
    }
    return "";
  };
  const scanValue = (): boolean => {
    skipWs();
    if (i >= n) return false;
    const ch = text[i];
    if (ch === "{") {
      i++;
      const keys = new Set<string>();
      skipWs();
      if (text[i] === "}") {
        i++;
        return false;
      }
      while (i < n) {
        skipWs();
        if (text[i] !== '"') break;
        const key = readString();
        if (keys.has(key)) return true;
        keys.add(key);
        skipWs();
        if (text[i] === ":") i++;
        if (scanValue()) return true;
        skipWs();
        if (text[i] === ",") {
          i++;
          continue;
        }
        if (text[i] === "}") {
          i++;
          return false;
        }
        break;
      }
      return false;
    }
    if (ch === "[") {
      i++;
      skipWs();
      if (text[i] === "]") {
        i++;
        return false;
      }
      while (i < n) {
        if (scanValue()) return true;
        skipWs();
        if (text[i] === ",") {
          i++;
          continue;
        }
        if (text[i] === "]") {
          i++;
          return false;
        }
        break;
      }
      return false;
    }
    if (ch === '"') {
      readString();
      return false;
    }
    while (i < n && text[i] !== "," && text[i] !== "}" && text[i] !== "]" &&
           text[i] !== " " && text[i] !== "\t" && text[i] !== "\n" && text[i] !== "\r") {
      i++;
    }
    return false;
  };
  return scanValue();
}

/** Build a named approval record from the repository's reviewed `claim-review.json` + `wasm-manifest.json`. */
export function loadApprovalFromRepo(
  repoRoot: string,
  opts: { releaseId: string; sourceRev?: string; includeHistoricalWitness?: boolean },
): ReleaseApproval {
  const { reviewed, manifest } = enginePins(repoRoot);
  const reviewPath = join(repoRoot, "web/src/claim-review.json");
  const manifestPath = join(repoRoot, "web/src/wasm-manifest.json");
  const reviewBytes = readFileSync(reviewPath);
  const manifestBytes = readFileSync(manifestPath);
  // Also enforce duplicate-key checks via readReviewRecord.
  readReviewRecord(reviewPath);
  readReviewRecord(manifestPath);
  let sourceRev = opts.sourceRev ?? "";
  if (!sourceRev) {
    const res = Bun.spawnSync(["git", "-C", repoRoot, "rev-parse", "HEAD"]);
    sourceRev = res.exitCode === 0 ? res.stdout.toString().trim() : "0".repeat(40);
  }
  const wasmPath = join(repoRoot, "web/wasm/pkg/engine.wasm");
  let expectedAssetHash: string | undefined;
  if (existsSync(wasmPath)) {
    const localBytes = readFileSync(wasmPath);
    if (sha256Hex(localBytes) === reviewed) {
      expectedAssetHash = siteAssetHash(localBytes);
    }
  }
  return {
    schema: APPROVAL_SCHEMA,
    release_id: opts.releaseId,
    source_rev: sourceRev,
    review_path: "web/src/claim-review.json",
    review_sha256: sha256Hex(reviewBytes),
    manifest_path: "web/src/wasm-manifest.json",
    manifest_sha256: sha256Hex(manifestBytes),
    expected_wasm_sha256: reviewed,
    expected_asset_hash: expectedAssetHash,
    expected_manifest: manifest,
    expected_scope: {
      h2o_effective_passes: 2,
      isotope_effective_passes: 1,
      isotope_xcheck_outcome: "xcheck/isotope-label",
      primary_checker: "K-VER",
      secondary_checker: "fchem-xcheck",
      primary_crates: ["fchem-admit", "fchem-elements", "fchem-formula"],
      secondary_crates: ["fchem-xcheck"],
      primary_tables: ["ciaaw-2024.tsv"],
      secondary_tables: ["ciaaw-2024-second.tsv", "codata-2022-mu.tsv"],
      toolchain_suffix: " wasm32-unknown-unknown",
      require_manifest: true,
      require_versioned_asset_path: true,
    },
    known_other_releases: opts.includeHistoricalWitness === false ? [] : [HISTORICAL_PUBLIC_DEC23_WITNESS],
  };
}

/** Extract every `<meta name="fchem-engine" content="...">` value from HTML (catches missing and duplicate metadata). */
export function extractEngineMetaTags(html: string): string[] {
  const tags: string[] = [];
  const metaRe = /<meta\b[^>]*>/gi;
  for (const match of html.matchAll(metaRe)) {
    const tag = match[0];
    const nameMatch = /\bname\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/i.exec(tag);
    const nameVal = nameMatch ? (nameMatch[1] ?? nameMatch[2] ?? nameMatch[3] ?? "") : "";
    if (nameVal.toLowerCase() !== "fchem-engine") continue;
    const contentMatch = /\bcontent\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/i.exec(tag);
    tags.push(contentMatch ? (contentMatch[1] ?? contentMatch[2] ?? contentMatch[3] ?? "") : "");
  }
  return tags;
}

/** Extract rendered `<details class="mass-checks" data-passes="...">` counts from observed HTML. */
export function extractPagePassesAttrs(html: string): string[] {
  const out: string[] = [];
  const re = /<details\b[^>]*class="[^"]*\bmass-checks\b[^"]*"[^>]*>/gi;
  for (const m of html.matchAll(re)) {
    const p = /\bdata-passes="([^"]*)"/i.exec(m[0]);
    if (p && p[1] !== undefined) out.push(p[1]);
  }
  return out;
}

const EXTRA_FORMULAS = ["C9H6N2O2", "C6H12O6", "C2H6O2", "CuSO4·5H2O"];
const DENIAL_MODES = ADMIT_SUBMIT.slice(1).map(([mode]) => mode);
const INVALID_FORMULAS = {
  unknown_element: ["Xx2O", "FCHEM-ID-UNKNOWN-ELEMENT"],
  leading_zero: ["C02", "FCHEM-ID-FORMULA-SYNTAX"],
} as const;

/** Run a bounded, zero-import probe of raw WebAssembly exports (no JS compatibility shims). */
export function probeWasmModule(bytes: Uint8Array): EngineProbeSummary {
  const mod = new WebAssembly.Module(new Uint8Array(bytes));
  const imports = WebAssembly.Module.imports(mod).map((imp) => `${imp.module}.${imp.name}`);
  const abiExports = WebAssembly.Module.exports(mod)
    .map((ex) => `${ex.name}:${ex.kind}`)
    .sort();
  if (imports.length > 0) {
    throw Error(`Refused non-zero-import module: ${imports.join(", ")}`);
  }
  const instance = new WebAssembly.Instance(mod, {});
  const buildManifest = readBuildManifest(instance);
  const engine: Engine = wrap(instance, "candidate");

  const h2oAdmit = engine.admit(admitText("H2O", "honest"));
  const isotopeAdmit = engine.admit(admitText("[2]H2O", "honest"));
  const extraAdmits: Record<string, Answer> = {};
  for (const formula of EXTRA_FORMULAS) {
    extraAdmits[formula] = engine.admit(admitText(formula, "honest"));
  }
  const denials: Record<string, Answer> = {};
  for (const mode of DENIAL_MODES) {
    denials[mode] = engine.admit(admitText("H2O", mode));
  }
  const invalidRefusals: Record<string, Answer> = {};
  for (const [kind, [formula]] of Object.entries(INVALID_FORMULAS)) {
    invalidRefusals[kind] = engine.admit(admitText(formula, "honest"));
  }
  const auxReplies = {
    pu_default: engine.pu(foamArgs(FOAM.water, FOAM.index, "tdi")),
    pu_dry_refusal: engine.pu(foamArgs(null, FOAM.index, "tdi")),
    smiles_ibuprofen: engine.smiles("CC(C)Cc1ccc(cc1)C(C)C(=O)O"),
    balance_octane: engine.formula(["--balance", "C8H18", "O2", "--to", "CO2", "H2O"]),
  };

  return {
    zero_imports: true,
    imports,
    abi_exports: abiExports,
    build_manifest: buildManifest,
    build_manifest_raw_valid: buildManifest !== null,
    h2o_admit: h2oAdmit,
    isotope_admit: isotopeAdmit,
    extra_admits: extraAdmits,
    denials,
    invalid_refusals: invalidRefusals,
    aux_replies: auxReplies,
  };
}

function hasReply(answer: Answer | undefined): answer is Answer {
  return !!answer && !!answer.json && typeof answer.json === "object" && !Array.isArray(answer.json);
}

function cleanRefusal(answer: Answer | undefined, code: string): boolean {
  return hasReply(answer) && answer.status === 2 && answer.json.ok === false && answer.json.code === code &&
    answer.json.colour !== "Verified" &&
    !["receipt", "independent_checks", "effective_passes"].some((k) => Object.hasOwn(answer.json, k));
}

function checkNumericBounds(answer: Answer, minLo: number, maxHi: number): { ok: boolean; bounds: { lo: number; hi: number } | null; reason?: string } {
  if (!hasReply(answer)) return { ok: false, bounds: null, reason: "missing or malformed reply" };
  if (answer.status !== 0 || answer.json.ok !== true) {
    return { ok: false, bounds: null, reason: `status=${answer.status}, ok=${String(answer.json.ok)}` };
  }
  const adm = answer.json.admitted as { lo?: unknown; hi?: unknown } | undefined;
  if (!adm || typeof adm.lo !== "number" || typeof adm.hi !== "number" || !Number.isFinite(adm.lo) || !Number.isFinite(adm.hi)) {
    return { ok: false, bounds: null, reason: "missing finite admitted.{lo,hi}" };
  }
  if (adm.lo > adm.hi || adm.lo < minLo || adm.hi > maxHi) {
    return { ok: false, bounds: { lo: adm.lo, hi: adm.hi }, reason: `bounds [${adm.lo}, ${adm.hi}] outside expected [${minLo}, ${maxHi}]` };
  }
  return { ok: true, bounds: { lo: adm.lo, hi: adm.hi } };
}

function isRealReceiptId(value: unknown): value is string {
  return typeof value === "string" && RECEIPT_RE.test(value) && !PLACEHOLDER_RECEIPT_RE.test(value);
}

function validateScopeCheckers(
  answer: Answer,
  scope: ExpectedScope,
  opts: { isIsotope: boolean },
): { ok: boolean; passes: number | null; xcheckOutcome: string | null; receiptId: string | null; reasons: string[] } {
  const reasons: string[] = [];
  if (!hasReply(answer)) {
    return { ok: false, passes: null, xcheckOutcome: null, receiptId: null, reasons: ["missing or malformed reply"] };
  }
  if (answer.status !== 0 || answer.json.ok !== true) {
    return { ok: false, passes: null, xcheckOutcome: null, receiptId: null, reasons: [`admission did not succeed (status=${answer.status})`] };
  }
  const receiptRaw = answer.json.receipt;
  if (!isRealReceiptId(receiptRaw)) {
    reasons.push(`missing or placeholder receipt ID (${String(receiptRaw)})`);
  }
  const rows = answer.json.independent_checks;
  if (!Array.isArray(rows) || rows.length !== 2 ||
      !rows[0] || typeof rows[0] !== "object" || Array.isArray(rows[0]) ||
      !rows[1] || typeof rows[1] !== "object" || Array.isArray(rows[1])) {
    reasons.push("independent_checks must contain two checker records");
    return {
      ok: false,
      passes: typeof answer.json.effective_passes === "number" ? answer.json.effective_passes : null,
      xcheckOutcome: null,
      receiptId: typeof receiptRaw === "string" ? receiptRaw : null,
      reasons,
    };
  }
  const [pRow, sRow] = rows as [Record<string, unknown>, Record<string, unknown>];
  if (pRow.checker === sRow.checker) {
    reasons.push(`repeated checker identity (${String(pRow.checker)})`);
  }
  if (pRow.checker !== scope.primary_checker) {
    reasons.push(`primary checker ${String(pRow.checker)} != expected ${scope.primary_checker}`);
  }
  if (sRow.checker !== scope.secondary_checker) {
    reasons.push(`secondary checker ${String(sRow.checker)} != expected ${scope.secondary_checker}`);
  }

  const parsed = massChecks(answer.json);
  if (!parsed) {
    reasons.push("massChecks() rejected provenance-bearing checker record (wrong table, code hash, duplicate checker, or inconsistent effective_passes)");
    return {
      ok: false,
      passes: typeof answer.json.effective_passes === "number" ? answer.json.effective_passes : null,
      xcheckOutcome: typeof sRow.outcome === "string" ? sRow.outcome : null,
      receiptId: typeof receiptRaw === "string" ? receiptRaw : null,
      reasons,
    };
  }
  if (!parsed.primary.toolchain.endsWith(scope.toolchain_suffix)) {
    reasons.push(`primary toolchain ${parsed.primary.toolchain} missing expected suffix ${scope.toolchain_suffix}`);
  }
  if (!parsed.other.toolchain.endsWith(scope.toolchain_suffix)) {
    reasons.push(`secondary toolchain ${parsed.other.toolchain} missing expected suffix ${scope.toolchain_suffix}`);
  }
  for (const crateName of scope.primary_crates) {
    if (!B3_RE.test(parsed.primary.code[crateName] ?? "")) {
      reasons.push(`primary checker missing valid b3 code digest for ${crateName}`);
    }
    if (scope.expected_code_b3?.[crateName] && parsed.primary.code[crateName] !== scope.expected_code_b3[crateName]) {
      reasons.push(`primary crate ${crateName} digest mismatch`);
    }
  }
  for (const crateName of scope.secondary_crates) {
    if (!B3_RE.test(parsed.other.code[crateName] ?? "")) {
      reasons.push(`secondary checker missing valid b3 code digest for ${crateName}`);
    }
    if (scope.expected_code_b3?.[crateName] && parsed.other.code[crateName] !== scope.expected_code_b3[crateName]) {
      reasons.push(`secondary crate ${crateName} digest mismatch`);
    }
  }
  const wantPrimaryTables = opts.isIsotope ? [...scope.primary_tables, "nuclide-masses-ame2020.tsv"] : scope.primary_tables;
  for (const tbl of wantPrimaryTables) {
    if (!B3_RE.test(parsed.primary.tables[tbl] ?? "")) {
      reasons.push(`primary checker missing valid b3 table digest for ${tbl}`);
    }
    if (scope.expected_tables_b3?.[tbl] && parsed.primary.tables[tbl] !== scope.expected_tables_b3[tbl]) {
      reasons.push(`primary table ${tbl} digest mismatch`);
    }
  }
  for (const tbl of scope.secondary_tables) {
    if (!B3_RE.test(parsed.other.tables[tbl] ?? "")) {
      reasons.push(`secondary checker missing valid b3 table digest for ${tbl}`);
    }
    if (scope.expected_tables_b3?.[tbl] && parsed.other.tables[tbl] !== scope.expected_tables_b3[tbl]) {
      reasons.push(`secondary table ${tbl} digest mismatch`);
    }
  }
  const wantPasses = opts.isIsotope ? scope.isotope_effective_passes : scope.h2o_effective_passes;
  if (parsed.count !== wantPasses) {
    reasons.push(`effective_passes=${parsed.count} != expected ${wantPasses}`);
  }
  if (opts.isIsotope) {
    if (parsed.other.outcome !== scope.isotope_xcheck_outcome) {
      reasons.push(`isotope secondary outcome ${parsed.other.outcome} != expected ${scope.isotope_xcheck_outcome}`);
    }
  } else if (parsed.other.outcome !== "passed") {
    reasons.push(`ordinary H2O secondary outcome ${parsed.other.outcome} != passed`);
  }

  return {
    ok: reasons.length === 0,
    passes: typeof parsed.count === "number" ? parsed.count : null,
    xcheckOutcome: parsed.other.outcome,
    receiptId: typeof receiptRaw === "string" ? receiptRaw : null,
    reasons,
  };
}

/**
 * Evaluate an observed page + module (or saved-field fixture) against a named approval record.
 * Never fabricates an approval; when `approval` is null, always returns `indeterminate` (exit 2).
 */
export function evaluateReleaseObservation(
  obs: ObservedDeliveryInput,
  approval: ReleaseApproval | null,
): ReleaseCheckReport {
  const pageSha = obs.page_sha256 ?? sha256Hex(obs.page_html);
  const pageBytes = Buffer.byteLength(obs.page_html, "utf8");
  const metaTags = extractEngineMetaTags(obs.page_html);
  const pagePassesAttrs = extractPagePassesAttrs(obs.page_html);
  const pageHasReceiptDetails = pagePassesAttrs.length > 0;

  let resolvedModuleUrl: string | null = obs.resolved_module_url ?? null;
  let sameOrigin = false;
  let versionedPath = false;
  let assetHashInUrl: string | null = null;
  const pageCoherenceReasons: string[] = [];

  if (obs.network_error) {
    pageCoherenceReasons.push(`observation failed: ${obs.network_error}`);
  } else if (metaTags.length === 0) {
    pageCoherenceReasons.push("page is missing <meta name=\"fchem-engine\">");
  } else if (metaTags.length > 1) {
    pageCoherenceReasons.push(`duplicate <meta name="fchem-engine"> tags (${metaTags.length})`);
  } else {
    const rawHref = metaTags[0]!;
    if (!rawHref.trim()) {
      pageCoherenceReasons.push("empty <meta name=\"fchem-engine\"> content");
    } else {
      try {
        const pageUrl = new URL(obs.final_page_url);
        const modUrl = new URL(rawHref, pageUrl);
        resolvedModuleUrl = resolvedModuleUrl ?? modUrl.href;
        sameOrigin = modUrl.origin === pageUrl.origin;
        if (!sameOrigin) {
          pageCoherenceReasons.push(`cross-origin module URL ${modUrl.href} != page origin ${pageUrl.origin}`);
        }
        const m = VERSIONED_ENGINE_PATH_RE.exec(modUrl.pathname);
        if (m && m[1]) {
          versionedPath = true;
          assetHashInUrl = m[1];
        }
        if (obs.final_module_url) {
          const finalMod = new URL(obs.final_module_url);
          if (finalMod.origin !== pageUrl.origin) {
            sameOrigin = false;
            pageCoherenceReasons.push(`module redirected cross-origin to ${finalMod.href}`);
          }
          const fm = VERSIONED_ENGINE_PATH_RE.exec(finalMod.pathname);
          if (fm && fm[1]) {
            assetHashInUrl = fm[1];
            versionedPath = true;
          } else {
            versionedPath = false;
            assetHashInUrl = null;
          }
        }
      } catch (e) {
        pageCoherenceReasons.push(`invalid page or module URL: ${e instanceof Error ? e.message : String(e)}`);
      }
    }
  }

  const moduleBytes = obs.module_bytes ?? null;
  const moduleSha = obs.module_sha256 ?? (moduleBytes ? sha256Hex(moduleBytes) : null);
  const moduleAssetHash = obs.module_asset_hash_computed ?? (moduleBytes ? siteAssetHash(moduleBytes) : null);

  let assetHashMatch = false;
  if (assetHashInUrl && moduleAssetHash) {
    assetHashMatch = assetHashInUrl === moduleAssetHash;
    if (!assetHashMatch) {
      pageCoherenceReasons.push(
        `module filename hash ${assetHashInUrl} disagrees with observed module bytes hash ${moduleAssetHash}`,
      );
    }
  } else if (!versionedPath && approval?.expected_scope.require_versioned_asset_path) {
    pageCoherenceReasons.push(`non-versioned module path (${resolvedModuleUrl ?? "missing"}); expected /assets/engine-<10hex>.wasm`);
  }

  // Probe executable module (bounded zero-import) or consume saved-field fixture.
  let probe: EngineProbeSummary | null = obs.saved_probe ?? null;
  let probeError: string | null = null;
  if (!probe && moduleBytes && !obs.network_error) {
    try {
      probe = probeWasmModule(moduleBytes);
    } catch (e) {
      probeError = e instanceof Error ? e.message : String(e);
    }
  }

  const baseObservation = {
    observed_at: obs.observed_at,
    origin: obs.origin,
    requested_url: obs.requested_url,
    final_page_url: obs.final_page_url,
    page_redirect_chain: obs.page_redirect_chain,
    page_sha256: pageSha,
    page_bytes: pageBytes,
    page_cache: obs.page_cache ?? {},
    module_meta_tags: metaTags,
    resolved_module_url: resolvedModuleUrl,
    final_module_url: obs.final_module_url ?? resolvedModuleUrl,
    module_redirect_chain: obs.module_redirect_chain ?? [],
    module_sha256: moduleSha,
    module_bytes: moduleBytes ? moduleBytes.byteLength : null,
    module_asset_hash_computed: moduleAssetHash,
    module_asset_hash_in_url: assetHashInUrl,
    module_cache: obs.module_cache ?? {},
    same_origin_module: sameOrigin,
    versioned_asset_path: versionedPath,
    abi_exports: probe?.abi_exports ?? [],
    embedded_manifest: probe?.build_manifest ?? null,
  };

  // If no named approval exists or observation failed with a network/load error -> INDETERMINATE!
  if (!approval || obs.network_error || (!moduleBytes && !obs.saved_probe) || probeError) {
    const indetReasons: string[] = [];
    if (!approval) indetReasons.push("no release-specific approval record supplied; never synthesize approval from artifact under test");
    if (obs.network_error) indetReasons.push(`network or fetch failure: ${obs.network_error}`);
    if (!moduleBytes && !obs.saved_probe) indetReasons.push("observed module bytes unavailable");
    if (probeError) indetReasons.push(`module probe failed: ${probeError}`);
    return {
      schema: RELEASE_CHECK_SCHEMA,
      decision: "indeterminate",
      exit_code: 2,
      requested_release_id: approval?.release_id ?? null,
      matched_release_id: null,
      preview_or_live: obs.mode,
      observation: baseObservation,
      identity: {
        status: "indeterminate",
        module_sha256_match: false,
        manifest_match: false,
        asset_hash_match: assetHashMatch,
        page_coherent: pageCoherenceReasons.length === 0,
        unknown_fields: ["release_identity"],
        reasons: [...indetReasons, ...pageCoherenceReasons],
      },
      arithmetic: { status: "unavailable", water_bounds: null, isotope_bounds: null, reasons: indetReasons },
      evidence: {
        status: "unavailable",
        h2o_effective_passes: null,
        isotope_effective_passes: null,
        isotope_xcheck_outcome: null,
        unique_receipt_count: 0,
        h2o_receipt_id: null,
        isotope_receipt_id: null,
        denials_clean: false,
        invalid_refusals_clean: false,
        reasons: indetReasons,
      },
      display: {
        status: "unavailable",
        page_has_receipt_details: pageHasReceiptDetails,
        page_passes_attrs: pagePassesAttrs,
        rendered_h2o_receipt_html: null,
        reasons: indetReasons,
      },
      raw_replies: {
        h2o_admit_sha256: null,
        isotope_admit_sha256: null,
        pu_default_sha256: null,
        smiles_ibuprofen_sha256: null,
        balance_octane_sha256: null,
      },
      reasons: [...indetReasons, ...pageCoherenceReasons],
      first_difference: indetReasons[0] ?? pageCoherenceReasons[0] ?? "indeterminate",
    };
  }

  // 1. Identity & manifest comparison against requested approval and known historical witnesses.
  const moduleShaMatch = moduleSha === approval.expected_wasm_sha256;
  const manifestErr = probe ? manifestProblem(probe.build_manifest, approval.expected_manifest) : "no probe";
  const manifestMatch = manifestErr === null;

  const knownWitness = !moduleShaMatch
    ? (approval.known_other_releases ?? []).find((w) => w.wasm_sha256 === moduleSha)
    : undefined;

  // 2. Arithmetic evaluation (STRICTLY separate from evidence & identity!).
  const arithReasons: string[] = [];
  let waterBounds: { lo: number; hi: number } | null = null;
  let isotopeBounds: { lo: number; hi: number } | null = null;
  if (probe) {
    const wChk = checkNumericBounds(probe.h2o_admit, 18.01, 18.02);
    waterBounds = wChk.bounds;
    if (!wChk.ok) arithReasons.push(`H2O arithmetic: ${wChk.reason}`);
    const iChk = checkNumericBounds(probe.isotope_admit, 20.02, 20.04);
    isotopeBounds = iChk.bounds;
    if (!iChk.ok) arithReasons.push(`[2]H2O arithmetic: ${iChk.reason}`);
  } else {
    arithReasons.push("probe unavailable");
  }
  const arithmeticStatus = !probe ? "unavailable" : (arithReasons.length === 0 ? "match" : "mismatch");

  // 3. Evidence / checker provenance evaluation (STRICTLY separate from arithmetic!).
  const evReasons: string[] = [];
  let h2oPasses: number | null = null;
  let isoPasses: number | null = null;
  let isoOutcome: string | null = null;
  let h2oReceiptId: string | null = null;
  let isoReceiptId: string | null = null;
  let uniqueReceiptCount = 0;
  let denialsClean = true;
  let invalidRefusalsClean = true;

  if (probe) {
    const h2oEv = validateScopeCheckers(probe.h2o_admit, approval.expected_scope, { isIsotope: false });
    h2oPasses = h2oEv.passes;
    h2oReceiptId = h2oEv.receiptId;
    evReasons.push(...h2oEv.reasons.map((r) => `H2O: ${r}`));

    const isoEv = validateScopeCheckers(probe.isotope_admit, approval.expected_scope, { isIsotope: true });
    isoPasses = isoEv.passes;
    isoOutcome = isoEv.xcheckOutcome;
    isoReceiptId = isoEv.receiptId;
    evReasons.push(...isoEv.reasons.map((r) => `[2]H2O: ${r}`));

    const seenReceipts = new Set<string>();
    if (isRealReceiptId(h2oReceiptId)) seenReceipts.add(h2oReceiptId);
    if (isRealReceiptId(isoReceiptId)) {
      if (seenReceipts.has(isoReceiptId)) evReasons.push("isotope control reused H2O receipt ID");
      seenReceipts.add(isoReceiptId);
    }
    // Iterate the required controls, not just whatever survived in a saved observation.
    for (const formula of Object.keys(probe.extra_admits ?? {})) {
      if (!EXTRA_FORMULAS.includes(formula)) evReasons.push(`unexpected admission control ${formula}`);
    }
    for (const formula of EXTRA_FORMULAS) {
      const ans = probe.extra_admits?.[formula];
      if (!hasReply(ans)) {
        evReasons.push(`${formula}: missing or malformed admission control`);
        continue;
      }
      const fEv = validateScopeCheckers(ans, approval.expected_scope, { isIsotope: false });
      evReasons.push(...fEv.reasons.map((r) => `${formula}: ${r}`));
      if (isRealReceiptId(fEv.receiptId)) {
        if (seenReceipts.has(fEv.receiptId)) evReasons.push(`${formula}: repeated admission receipt ID`);
        seenReceipts.add(fEv.receiptId);
      }
    }
    uniqueReceiptCount = seenReceipts.size;

    for (const mode of Object.keys(probe.denials ?? {})) {
      if (!DENIAL_MODES.includes(mode)) {
        denialsClean = false;
        evReasons.push(`unexpected denial control ${mode}`);
      }
    }
    for (const kind of Object.keys(probe.invalid_refusals ?? {})) {
      if (!Object.hasOwn(INVALID_FORMULAS, kind)) {
        invalidRefusalsClean = false;
        evReasons.push(`unexpected invalid formula control ${kind}`);
      }
    }
    for (const mode of DENIAL_MODES) {
      if (!cleanRefusal(probe.denials?.[mode], "FCHEM-CLM-VERIFIER-DENY")) {
        denialsClean = false;
        evReasons.push(`forged variant ${mode}: expected clean FCHEM-CLM-VERIFIER-DENY without receipt/badge`);
      }
    }
    for (const [kind, [, code]] of Object.entries(INVALID_FORMULAS)) {
      if (!cleanRefusal(probe.invalid_refusals?.[kind], code)) {
        invalidRefusalsClean = false;
        evReasons.push(`invalid formula ${kind}: expected clean ${code} without receipt/badge`);
      }
    }
    if (!cleanRefusal(probe.aux_replies?.pu_dry_refusal, "FCHEM-ID-MISSING-AXIS")) {
      denialsClean = false;
      evReasons.push("dry-foam water refusal failed: expected FCHEM-ID-MISSING-AXIS without receipt");
    }
  } else {
    evReasons.push("probe unavailable");
    denialsClean = false;
    invalidRefusalsClean = false;
  }

  // 4. Display / rendered-HTML coherence evaluation.
  const displayReasons: string[] = [];
  const renderedH2oHtml = probe && hasReply(probe.h2o_admit) && probe.h2o_admit.json.ok === true ? receiptHtml(probe.h2o_admit.json) : null;
  if (renderedH2oHtml && renderedH2oHtml.includes("check-missing")) {
    displayReasons.push("receiptHtml(H2O) reports unreadable checker evidence");
  }
  // Check page-level coherence with module's own evidence scope!
  if (approval.expected_scope.require_manifest && moduleShaMatch && !pageHasReceiptDetails) {
    displayReasons.push("observed page omits rendered .mass-checks[data-passes] receipt details expected for approved release");
    pageCoherenceReasons.push("page omits rendered receipt details required for the approved release");
  }
  if (knownWitness && !knownWitness.require_checker_evidence && pageHasReceiptDetails && pagePassesAttrs.includes("2")) {
    // Incompatible newer page paired to an older valid binary that lacks 2-pass checker evidence!
    pageCoherenceReasons.push(
      `incompatible page paired to older binary ${knownWitness.release_id}: page displays data-passes="2" while binary lacks independent_checks`,
    );
    displayReasons.push("page displays 2-pass receipt details contradicted by older binary");
  }
  if (pageHasReceiptDetails && !pagePassesAttrs.includes("2") && h2oPasses === 2) {
    displayReasons.push(`page data-passes=${JSON.stringify(pagePassesAttrs)} disagrees with engine H2O effective_passes=2`);
    pageCoherenceReasons.push("page data-passes disagrees with engine effective_passes=2");
  }
  // Check if page HTML embeds a placeholder receipt string directly.
  if (PLACEHOLDER_RECEIPT_RE.test(obs.page_html) || /fchem:admission-receipt:(?:0{64}|f{64})/.test(obs.page_html)) {
    displayReasons.push("page HTML contains a placeholder all-zero/all-f receipt");
    pageCoherenceReasons.push("page HTML contains a placeholder receipt");
  }

  // 5. Final verdict classification following Design steps 2 & 4 + Failure modes!
  const identityReasons: string[] = [...pageCoherenceReasons];
  let unknownFields: string[] = [];
  let decision: ReleaseDecision;
  let identityStatus: "match" | "identifiable_other_release" | "incoherent" | "indeterminate";
  let evidenceStatus: "match" | "mismatch" | "unknown_in_older_release" | "unavailable";
  let matchedReleaseId: string | null = null;

  if (!moduleShaMatch) {
    identityReasons.push(`module SHA-256 ${moduleSha} != approved ${approval.expected_wasm_sha256}`);
  }
  if (approval.expected_scope.require_manifest && !manifestMatch) {
    identityReasons.push(`manifest check failed: ${manifestErr?.split("\n")[0] ?? "missing"}`);
  }
  if (approval.expected_asset_hash && moduleAssetHash && moduleAssetHash !== approval.expected_asset_hash) {
    identityReasons.push(`computed asset hash ${moduleAssetHash} != approved ${approval.expected_asset_hash}`);
  }

  const pageCoherent = pageCoherenceReasons.length === 0;
  if (!pageCoherent) {
    // Incoherent page & module (missing/duplicate meta, cross-origin, filename-vs-bytes hash mismatch, or mismatched page+binary).
    decision = "incoherent_page_and_module";
    identityStatus = "incoherent";
    evidenceStatus = knownWitness && !knownWitness.require_checker_evidence
      ? "unknown_in_older_release"
      : (evReasons.length === 0 ? "match" : "mismatch");
    if (knownWitness) {
      matchedReleaseId = knownWitness.release_id;
      unknownFields = [...knownWitness.unknown_older_fields];
    }
  } else if (moduleShaMatch) {
    matchedReleaseId = approval.release_id;
    const manifestOk = !approval.expected_scope.require_manifest || manifestMatch;
    if (manifestOk && arithmeticStatus === "match" && evReasons.length === 0 && displayReasons.length === 0) {
      decision = "match";
      identityStatus = "match";
      evidenceStatus = "match";
    } else {
      // Same named release SHA-256, yet manifest, arithmetic, evidence, or display failed its promises!
      decision = "changed_behavior_at_known_release";
      identityStatus = manifestOk ? "match" : "incoherent";
      evidenceStatus = evReasons.length === 0 ? "match" : "mismatch";
    }
  } else if (knownWitness) {
    // Identifiable older / alternate release witness!
    matchedReleaseId = knownWitness.release_id;
    unknownFields = [...knownWitness.unknown_older_fields];
    const witnessManifestOk = !knownWitness.require_manifest || (
      knownWitness.expected_manifest !== undefined &&
      manifestProblem(probe?.build_manifest ?? null, knownWitness.expected_manifest) === null
    );
    if (!witnessManifestOk || arithmeticStatus === "mismatch") {
      decision = "changed_behavior_at_known_release";
      identityStatus = "identifiable_other_release";
      evidenceStatus = knownWitness.require_checker_evidence ? (evReasons.length === 0 ? "match" : "mismatch") : "unknown_in_older_release";
    } else {
      decision = "identifiable_other_release";
      identityStatus = "identifiable_other_release";
      evidenceStatus = knownWitness.require_checker_evidence
        ? (evReasons.length === 0 ? "match" : "mismatch")
        : "unknown_in_older_release";
    }
  } else {
    // Unidentified binary bytes: matches neither requested approval nor any known historical witness!
    decision = "indeterminate";
    identityStatus = "indeterminate";
    unknownFields = ["release_identity", ...(probe?.build_manifest ? [] : ["build_manifest"])];
    evidenceStatus = evReasons.length === 0 ? "match" : "mismatch";
    identityReasons.push(`unidentified module SHA-256 ${moduleSha} (matches neither requested approval nor any known witness)`);
  }

  const allReasons = [...identityReasons, ...arithReasons, ...evReasons, ...displayReasons];
  const exitCode = decision === "match" ? 0 : (decision === "indeterminate" ? 2 : 1);

  return {
    schema: RELEASE_CHECK_SCHEMA,
    decision,
    exit_code: exitCode,
    requested_release_id: approval.release_id,
    matched_release_id: matchedReleaseId,
    preview_or_live: obs.mode,
    observation: baseObservation,
    identity: {
      status: identityStatus,
      module_sha256_match: moduleShaMatch,
      manifest_match: manifestMatch,
      asset_hash_match: assetHashMatch,
      page_coherent: pageCoherent,
      unknown_fields: unknownFields,
      reasons: identityReasons,
    },
    arithmetic: {
      status: arithmeticStatus,
      water_bounds: waterBounds,
      isotope_bounds: isotopeBounds,
      reasons: arithReasons,
    },
    evidence: {
      status: evidenceStatus,
      h2o_effective_passes: h2oPasses,
      isotope_effective_passes: isoPasses,
      isotope_xcheck_outcome: isoOutcome,
      unique_receipt_count: uniqueReceiptCount,
      h2o_receipt_id: h2oReceiptId,
      isotope_receipt_id: isoReceiptId,
      denials_clean: denialsClean,
      invalid_refusals_clean: invalidRefusalsClean,
      reasons: evReasons,
    },
    display: {
      status: displayReasons.length === 0 ? "match" : "mismatch",
      page_has_receipt_details: pageHasReceiptDetails,
      page_passes_attrs: pagePassesAttrs,
      rendered_h2o_receipt_html: renderedH2oHtml,
      reasons: displayReasons,
    },
    raw_replies: {
      h2o_admit_sha256: probe ? sha256Hex(probe.h2o_admit.line) : null,
      isotope_admit_sha256: probe ? sha256Hex(probe.isotope_admit.line) : null,
      pu_default_sha256: probe ? sha256Hex(probe.aux_replies.pu_default.line) : null,
      smiles_ibuprofen_sha256: probe ? sha256Hex(probe.aux_replies.smiles_ibuprofen.line) : null,
      balance_octane_sha256: probe ? sha256Hex(probe.aux_replies.balance_octane.line) : null,
    },
    reasons: allReasons,
    first_difference: allReasons[0] ?? null,
  };
}

/** Observe a built site directory offline (no HTTP server, no writes, no install/restore). */
export function observeOfflineDirectory(
  siteDir: string,
  origin = "https://preview.local",
): ObservedDeliveryInput {
  const dir = resolve(siteDir);
  const indexPath = join(dir, "index.html");
  const observedAt = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  if (!existsSync(indexPath)) {
    return {
      mode: "offline",
      observed_at: observedAt,
      origin,
      requested_url: `${origin}/`,
      final_page_url: `${origin}/`,
      page_redirect_chain: [],
      page_html: "",
      network_error: `missing index.html in ${dir}`,
    };
  }
  const html = readFileSync(indexPath, "utf8");
  const tags = extractEngineMetaTags(html);
  let resolvedUrl: string | null = null;
  let moduleBytes: Uint8Array | null = null;
  let networkError: string | null = null;
  if (tags.length === 1 && tags[0]) {
    try {
      const modUrl = new URL(tags[0], `${origin}/`);
      resolvedUrl = modUrl.href;
      if (modUrl.origin === new URL(origin).origin) {
        const diskPath = resolve(dir, "." + modUrl.pathname);
        if (!diskPath.startsWith(dir + "/") && diskPath !== dir) {
          networkError = `module path escapes site directory: ${modUrl.pathname}`;
        } else if (!existsSync(diskPath)) {
          networkError = `referenced module missing on disk: ${modUrl.pathname}`;
        } else {
          moduleBytes = readFileSync(diskPath);
        }
      }
    } catch (e) {
      networkError = `invalid module URL in meta tag: ${e instanceof Error ? e.message : String(e)}`;
    }
  }
  return {
    mode: "offline",
    observed_at: observedAt,
    origin,
    requested_url: `${origin}/`,
    final_page_url: `${origin}/`,
    page_redirect_chain: [],
    page_html: html,
    resolved_module_url: resolvedUrl,
    final_module_url: resolvedUrl,
    module_redirect_chain: [],
    module_bytes: moduleBytes,
    network_error: networkError,
  };
}

/** Observe an explicit offline HTML file + WASM module file pair. */
export function observeOfflinePair(
  pagePath: string,
  modulePath: string,
  origin = "https://preview.local",
): ObservedDeliveryInput {
  const observedAt = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const html = readFileSync(resolve(pagePath), "utf8");
  const bytes = readFileSync(resolve(modulePath));
  const tags = extractEngineMetaTags(html);
  let resolvedUrl: string | null = null;
  if (tags.length === 1 && tags[0]) {
    try {
      resolvedUrl = new URL(tags[0], `${origin}/`).href;
    } catch {
      resolvedUrl = tags[0];
    }
  }
  return {
    mode: "offline",
    observed_at: observedAt,
    origin,
    requested_url: `${origin}/`,
    final_page_url: `${origin}/`,
    page_redirect_chain: [],
    page_html: html,
    resolved_module_url: resolvedUrl,
    final_module_url: resolvedUrl,
    module_redirect_chain: [],
    module_bytes: bytes,
  };
}

async function fetchBoundedWithRedirects(
  url: string,
  opts: { timeoutMs: number; maxBytes: number; maxRedirects: number; extraHeaders?: Record<string, string> },
): Promise<{ finalUrl: string; chain: string[]; status: number; headers: Headers; bytes: Uint8Array }> {
  const chain: string[] = [];
  let current = url;
  for (let hop = 0; hop <= opts.maxRedirects; hop++) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), opts.timeoutMs);
    let res: Response;
    try {
      res = await fetch(current, {
        method: "GET",
        redirect: "manual",
        headers: opts.extraHeaders,
        signal: controller.signal,
      });
    } finally {
      clearTimeout(timer);
    }
    if (res.status >= 300 && res.status < 400) {
      const loc = res.headers.get("location");
      if (!loc) throw Error(`redirect ${res.status} missing Location header at ${current}`);
      chain.push(current);
      current = new URL(loc, current).href;
      continue;
    }
    const lenHdr = res.headers.get("content-length");
    if (lenHdr && Number(lenHdr) > opts.maxBytes) {
      throw Error(`response exceeded size limit (${lenHdr} > ${opts.maxBytes}) at ${current}`);
    }
    const buf = new Uint8Array(await res.arrayBuffer());
    if (buf.byteLength > opts.maxBytes) {
      throw Error(`response body exceeded size limit (${buf.byteLength} > ${opts.maxBytes}) at ${current}`);
    }
    return { finalUrl: current, chain, status: res.status, headers: res.headers, bytes: buf };
  }
  throw Error(`exceeded max redirects (${opts.maxRedirects}) starting at ${url}`);
}

function readCacheHeaders(status: number, headers: Headers): CacheMetadata {
  return {
    status,
    cache_control: headers.get("cache-control"),
    etag: headers.get("etag"),
    cf_cache_status: headers.get("cf-cache-status"),
    age: headers.get("age"),
    last_modified: headers.get("last-modified"),
    content_type: headers.get("content-type"),
  };
}

/** Read-only bounded HTTP observation of a page and its same-origin `<meta name="fchem-engine">` module. */
export async function observeHttpReadOnly(
  url: string,
  opts: { timeoutMs?: number; maxPageBytes?: number; maxWasmBytes?: number; maxRedirects?: number; extraHeaders?: Record<string, string> } = {},
): Promise<ObservedDeliveryInput> {
  const observedAt = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const timeoutMs = opts.timeoutMs ?? 10_000;
  const maxPageBytes = opts.maxPageBytes ?? 10 * 1024 * 1024;
  const maxWasmBytes = opts.maxWasmBytes ?? 20 * 1024 * 1024;
  const maxRedirects = opts.maxRedirects ?? 5;
  let origin = "";
  try {
    origin = new URL(url).origin;
  } catch (e) {
    return {
      mode: "http_readonly",
      observed_at: observedAt,
      origin: "",
      requested_url: url,
      final_page_url: url,
      page_redirect_chain: [],
      page_html: "",
      network_error: `invalid URL ${url}: ${e instanceof Error ? e.message : String(e)}`,
    };
  }
  try {
    const pageRes = await fetchBoundedWithRedirects(url, {
      timeoutMs,
      maxBytes: maxPageBytes,
      maxRedirects,
      extraHeaders: opts.extraHeaders,
    });
    if (pageRes.status !== 200) {
      return {
        mode: "http_readonly",
        observed_at: observedAt,
        origin: new URL(pageRes.finalUrl).origin,
        requested_url: url,
        final_page_url: pageRes.finalUrl,
        page_redirect_chain: pageRes.chain,
        page_html: "",
        page_cache: readCacheHeaders(pageRes.status, pageRes.headers),
        network_error: `HTTP ${pageRes.status} fetching page ${pageRes.finalUrl}`,
      };
    }
    const html = new TextDecoder("utf-8", { fatal: true }).decode(pageRes.bytes);
    const pageOrigin = new URL(pageRes.finalUrl).origin;
    const tags = extractEngineMetaTags(html);
    let resolvedModUrl: string | null = null;
    let finalModUrl: string | null = null;
    let modChain: string[] = [];
    let modBytes: Uint8Array | null = null;
    let modCache: CacheMetadata = {};
    let modErr: string | null = null;

    if (tags.length === 1 && tags[0]) {
      const modUrl = new URL(tags[0], pageRes.finalUrl);
      resolvedModUrl = modUrl.href;
      // Never download cross-origin unexpected modules!
      if (modUrl.origin === pageOrigin) {
        const modRes = await fetchBoundedWithRedirects(modUrl.href, {
          timeoutMs,
          maxBytes: maxWasmBytes,
          maxRedirects,
          extraHeaders: opts.extraHeaders,
        });
        finalModUrl = modRes.finalUrl;
        modChain = modRes.chain;
        modCache = readCacheHeaders(modRes.status, modRes.headers);
        if (modRes.status !== 200) {
          modErr = `HTTP ${modRes.status} fetching module ${modRes.finalUrl}`;
        } else {
          modBytes = modRes.bytes;
        }
      }
    }
    return {
      mode: "http_readonly",
      observed_at: observedAt,
      origin: pageOrigin,
      requested_url: url,
      final_page_url: pageRes.finalUrl,
      page_redirect_chain: pageRes.chain,
      page_html: html,
      page_cache: readCacheHeaders(pageRes.status, pageRes.headers),
      resolved_module_url: resolvedModUrl,
      final_module_url: finalModUrl,
      module_redirect_chain: modChain,
      module_bytes: modBytes,
      module_cache: modCache,
      network_error: modErr,
    };
  } catch (e) {
    return {
      mode: "http_readonly",
      observed_at: observedAt,
      origin,
      requested_url: url,
      final_page_url: url,
      page_redirect_chain: [],
      page_html: "",
      network_error: e instanceof Error ? e.message : String(e),
    };
  }
}

/** Emit one §56.0-conformant JSONL event (passing `xtask check-log`) for a release-check case. */
export function appendSection56ReleaseLog(
  logPath: string,
  opts: {
    repoRoot: string;
    stage: string;
    command: string;
    expectedDecision: ReleaseDecision;
    report: ReleaseCheckReport;
    approvalDigest: string | null;
    elapsedMs: number;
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
  const ok = opts.report.decision === opts.expectedDecision;
  const inputs: Record<string, string> = {
    release_check_ts: b3(readFileSync(join(opts.repoRoot, "web/src/release-check.ts"))),
    page_hash: b3(opts.report.observation.page_sha256),
  };
  if (opts.approvalDigest) inputs.approval = opts.approvalDigest;
  if (opts.report.observation.module_sha256) inputs.module_hash = b3(opts.report.observation.module_sha256);

  const row = {
    ts,
    run: `glhim-release-check-${gitRev.slice(0, 12)}`,
    bead: "BD-001",
    issue_id: "fc-bd-001-glhim",
    journey: null,
    stage: `fc-bd-001-glhim/${opts.stage}`,
    crate: null,
    git_rev: gitRev,
    inputs,
    outcome: ok ? "PASS" : "FAIL",
    refusal: null,
    colour: null,
    grants: [],
    policy: null,
    budget: { wall_s: 60, rss_mib: 512, cores: 1 },
    elapsed_ms: Math.max(1, Math.round(opts.elapsedMs)),
    command: opts.command,
    expected: opts.expectedDecision,
    actual: opts.report.decision,
    first_diff: ok ? null : (opts.report.first_difference ?? `${opts.report.decision} != ${opts.expectedDecision}`),
    exit_code: opts.report.exit_code,
    skipped_cases: [],
    decision: opts.report.decision,
    identity_status: opts.report.identity.status,
    arithmetic_status: opts.report.arithmetic.status,
    evidence_status: opts.report.evidence.status,
    display_status: opts.report.display.status,
    requested_release_id: opts.report.requested_release_id,
    matched_release_id: opts.report.matched_release_id,
    module_sha256: opts.report.observation.module_sha256,
    page_sha256: opts.report.observation.page_sha256,
    h2o_receipt_id: opts.report.evidence.h2o_receipt_id,
  };
  const dest = resolve(opts.repoRoot, logPath);
  mkdirSync(dirname(dest), { recursive: true });
  const line = JSON.stringify(row) + "\n";
  if (opts.overwrite) writeFileSync(dest, line, "utf8");
  else appendFileSync(dest, line, "utf8");
}

/** CLI runner invoked by `web/src/smoke.ts --release-check ...` or directly via `bun src/release-check.ts`. */
export async function runReleaseCheckCli(argv: string[], repoRoot = resolve(import.meta.dir, "../..")): Promise<number> {
  let offlineDir: string | null = null;
  let pagePath: string | null = null;
  let modulePath: string | null = null;
  let url: string | null = null;
  let loopbackDir: string | null = null;
  let savedHistoricalDec23 = false;
  let savedHistoricalMixed = false;
  let approvalPath: string | null = null;
  let fromRepoReview = false;
  let releaseId = "reviewed-preview";
  let origin = "https://preview.local";
  let logPath: string | null = null;
  let stage = "cli";
  let expectedDecision: ReleaseDecision = "match";
  let jsonOut = false;

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i]!;
    if (arg === "--release-check") continue;
    else if (arg === "--offline-dir") offlineDir = argv[++i] ?? null;
    else if (arg === "--page") pagePath = argv[++i] ?? null;
    else if (arg === "--module") modulePath = argv[++i] ?? null;
    else if (arg === "--url") url = argv[++i] ?? null;
    else if (arg === "--loopback-dir") loopbackDir = argv[++i] ?? null;
    else if (arg === "--saved-historical-dec23") savedHistoricalDec23 = true;
    else if (arg === "--saved-historical-mixed") savedHistoricalMixed = true;
    else if (arg === "--approval") approvalPath = argv[++i] ?? null;
    else if (arg === "--from-repo-review") fromRepoReview = true;
    else if (arg === "--release-id") releaseId = argv[++i] ?? releaseId;
    else if (arg === "--origin") origin = argv[++i] ?? origin;
    else if (arg === "--log") logPath = argv[++i] ?? null;
    else if (arg === "--stage") stage = argv[++i] ?? stage;
    else if (arg === "--expect") expectedDecision = (argv[++i] as ReleaseDecision) ?? "match";
    else if (arg === "--json") jsonOut = true;
    else throw Error(`Unknown option for --release-check: ${arg}`);
  }

  const t0 = performance.now();
  let approval: ReleaseApproval | null = null;
  let approvalDigest: string | null = null;
  if (approvalPath) {
    const raw = readFileSync(resolve(approvalPath));
    approval = parseApprovalRecord(raw, approvalPath);
    const b3Res = Bun.spawnSync(["b3sum", "--num-threads", "1", "--no-names", "-"], { stdin: raw });
    approvalDigest = b3Res.exitCode === 0 ? "b3:" + b3Res.stdout.toString().trim() : null;
  } else if (fromRepoReview) {
    approval = loadApprovalFromRepo(repoRoot, { releaseId });
    const b3Res = Bun.spawnSync(["b3sum", "--num-threads", "1", "--no-names", "-"], {
      stdin: Buffer.from(JSON.stringify(approval), "utf8"),
    });
    approvalDigest = b3Res.exitCode === 0 ? "b3:" + b3Res.stdout.toString().trim() : null;
  }

  if (loopbackDir) {
    const dir = resolve(loopbackDir);
    const indexHtml = readFileSync(join(dir, "index.html"), "utf8");
    const tags = extractEngineMetaTags(indexHtml);
    const modRel = tags[0] ?? "";
    const modAbs = resolve(dir, "." + new URL(modRel, "http://127.0.0.1/").pathname);
    const wasmBytes = readFileSync(modAbs);
    const assetH = siteAssetHash(wasmBytes);
    const modPath = new URL(modRel, "http://127.0.0.1/").pathname;
    const pageEtag = `"preview-page-${assetH}"`;
    const wasmEtag = `"preview-wasm-${assetH}"`;
    let hits = 0;
    const handleLoopback = (req: Request): Response => {
      const p = new URL(req.url).pathname;
      hits++;
      const cacheState = hits <= 2 ? "MISS" : "HIT";
      if (p === "/") {
        return new Response(indexHtml, {
          headers: {
            "content-type": "text/html; charset=utf-8",
            "cache-control": "public, max-age=60",
            "etag": pageEtag,
            "cf-cache-status": cacheState,
          },
        });
      }
      if (p === modPath) {
        return new Response(wasmBytes, {
          headers: {
            "content-type": "application/wasm",
            "cache-control": "public, max-age=31536000, immutable",
            "etag": wasmEtag,
            "cf-cache-status": cacheState,
          },
        });
      }
      return new Response("Not Found", { status: 404 });
    };
    const server = Bun.serve({
      port: 0,
      hostname: "127.0.0.1",
      fetch: handleLoopback,
    });
    try {
      const target = `http://127.0.0.1:${server.port}/`;
      const tCold = performance.now();
      const coldReport = evaluateReleaseObservation(await observeHttpReadOnly(target), approval);
      const coldMs = performance.now() - tCold;
      const tWarm = performance.now();
      const warmReport = evaluateReleaseObservation(await observeHttpReadOnly(target), approval);
      const warmMs = performance.now() - tWarm;
      if (logPath) {
        appendSection56ReleaseLog(logPath, {
          repoRoot,
          stage: `${stage}-cold`,
          command: `bun src/smoke.ts --release-check ${argv.join(" ")}`.trim(),
          expectedDecision,
          report: coldReport,
          approvalDigest,
          elapsedMs: coldMs,
        });
        appendSection56ReleaseLog(logPath, {
          repoRoot,
          stage: `${stage}-warm`,
          command: `bun src/smoke.ts --release-check ${argv.join(" ")}`.trim(),
          expectedDecision,
          report: warmReport,
          approvalDigest,
          elapsedMs: warmMs,
        });
      }
      if (jsonOut) {
        console.log(JSON.stringify({ cold: coldReport, warm: warmReport }, null, 2));
      } else {
        console.log(
          `Loopback cold [${coldReport.decision}] (cf=${coldReport.observation.page_cache.cf_cache_status}) / ` +
            `warm [${warmReport.decision}] (cf=${warmReport.observation.page_cache.cf_cache_status})`,
        );
      }
      return Math.max(coldReport.exit_code, warmReport.exit_code);
    } finally {
      server.stop(true);
    }
  }

  let obs: ObservedDeliveryInput;
  if (offlineDir) {
    obs = observeOfflineDirectory(offlineDir, origin);
  } else if (pagePath && modulePath) {
    obs = observeOfflinePair(pagePath, modulePath, origin);
  } else if (url) {
    obs = await observeHttpReadOnly(url);
  } else if (savedHistoricalDec23 || savedHistoricalMixed) {
    const localWasm = readFileSync(join(repoRoot, "web/wasm/pkg/engine.wasm"));
    const baseProbe = probeWasmModule(localWasm);
    const oldProbe: EngineProbeSummary = structuredClone(baseProbe);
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
    const pageHtml = savedHistoricalMixed
      ? '<!doctype html><html><head><meta name="fchem-engine" content="/assets/engine-990a9c1a8c.wasm"></head><body><main><details class="mass-checks" data-passes="2"><summary><b>2 passes</b></summary></details></main></body></html>'
      : '<!doctype html><html><head><meta name="fchem-engine" content="/assets/engine-990a9c1a8c.wasm"></head><body><main>historical 23 Dec public page</main></body></html>';
    obs = {
      mode: "saved_fields",
      observed_at: "2026-12-23T00:15:00Z",
      origin: "https://frankenchemistry.com",
      requested_url: "https://frankenchemistry.com/",
      final_page_url: "https://frankenchemistry.com/",
      page_redirect_chain: [],
      page_html: pageHtml,
      resolved_module_url: "https://frankenchemistry.com/assets/engine-990a9c1a8c.wasm",
      final_module_url: "https://frankenchemistry.com/assets/engine-990a9c1a8c.wasm",
      module_sha256: HISTORICAL_PUBLIC_DEC23_WITNESS.wasm_sha256,
      module_asset_hash_computed: "990a9c1a8c",
      saved_probe: oldProbe,
    };
  } else {
    throw Error("Supply one of --offline-dir <DIR>, --page <HTML> --module <WASM>, --url <URL>, --loopback-dir <DIR>, --saved-historical-dec23, or --saved-historical-mixed");
  }

  const report = evaluateReleaseObservation(obs, approval);
  const elapsedMs = performance.now() - t0;
  if (logPath) {
    appendSection56ReleaseLog(logPath, {
      repoRoot,
      stage,
      command: `bun src/smoke.ts --release-check ${argv.join(" ")}`.trim(),
      expectedDecision,
      report,
      approvalDigest,
      elapsedMs,
    });
  }

  if (jsonOut) {
    console.log(JSON.stringify(report, null, 2));
  } else {
    console.log(
      `Release check [${report.decision}] (exit=${report.exit_code}): ` +
        `identity=${report.identity.status}, arithmetic=${report.arithmetic.status}, ` +
        `evidence=${report.evidence.status}, display=${report.display.status}, ` +
        `requested=${report.requested_release_id ?? "none"}, matched=${report.matched_release_id ?? "none"}`,
    );
    if (report.first_difference) console.log(`  first_difference: ${report.first_difference}`);
  }
  return report.exit_code;
}

if (import.meta.main) {
  const code = await runReleaseCheckCli(process.argv.slice(2));
  process.exit(code);
}
