/** Exercise the exact module that would be installed, without modifying the package. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { type Engine, wrap } from "./figures/engine";
import { massChecks } from "./figures/receipt";
import { checkRingDirections } from "./identity-closure";
import { ADMIT_SUBMIT, admitText, weighingStrip } from "./figures/shared";

const repo = resolve(import.meta.dir, "../..");
const decoder = new TextDecoder("utf-8", { fatal: true });

export interface WasmManifest {
  schema: string;
  closure_b3: string;
  crates: string[];
  file_count: number;
  wasm_sha256?: string;
}

export function validManifest(value: unknown): value is WasmManifest {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  const m = value as WasmManifest;
  return m.schema === "fchem.wasm-manifest.v1" &&
    Object.keys(m).every(key => ["schema", "closure_b3", "crates", "file_count", "wasm_sha256"].includes(key)) &&
    (!Object.hasOwn(m, "wasm_sha256") || (typeof m.wasm_sha256 === "string" && /^[0-9a-f]{64}$/.test(m.wasm_sha256))) &&
    typeof m.closure_b3 === "string" && /^b3:[0-9a-f]{64}$/.test(m.closure_b3) &&
    Number.isSafeInteger(m.file_count) && m.file_count > 0 &&
    Array.isArray(m.crates) && m.crates[0] === "fchem-web" &&
    m.crates.every(c => typeof c === "string" && /^fchem-[a-z0-9-]+$/.test(c)) &&
    new Set(m.crates).size === m.crates.length;
}

/** Both records are flat objects. JSON.parse alone silently keeps the last spelling of a repeated key. */
function parseRecord(bytes: Uint8Array, path: string): Record<string, unknown> {
  let value: unknown;
  let text: string;
  try {
    text = decoder.decode(bytes);
    value = JSON.parse(text);
  }
  catch (cause) { throw Error(`Invalid JSON in ${path}`, { cause }); }
  if (!value || typeof value !== "object" || Array.isArray(value)) throw Error(`Expected a JSON object in ${path}`);
  // Consume entire JSON strings, including escaped quotes. Count only strings followed by a colon.
  // JSON.parse has already checked the grammar and decoded key aliases such as "\u0061" and "a".
  let fields = 0;
  for (const token of text.matchAll(/"(?:[^"\\]|\\.)*"(\s*:)?/g)) if (token[1]) fields++;
  if (fields !== Object.keys(value).length) throw Error(`Duplicate or nested field in ${path}`);
  return value as Record<string, unknown>;
}

export function readReviewRecord(path: string) {
  return parseRecord(readFileSync(path), path);
}

export function readPinnedManifest(root: string) {
  const path = join(root, "web/src/wasm-manifest.json");
  const record = readReviewRecord(path);
  if (typeof record.wasm_sha256 !== "string" || !/^[0-9a-f]{64}$/.test(record.wasm_sha256))
    throw Error(`Conflicting or missing engine digest in ${path}`);
  if (!validManifest(record)) throw Error(`Invalid manifest in ${path}`);
  return record;
}

/** Read the raw zero-import `fc_build_manifest()` export from an instantiated WASM module. */
export function readBuildManifest(instance: WebAssembly.Instance): WasmManifest | null {
  const ex = instance.exports as Record<string, unknown>;
  if (
    typeof ex.fc_build_manifest !== "function" ||
    typeof ex.fc_output_ptr !== "function" ||
    typeof ex.fc_output_len !== "function" ||
    !(ex.memory instanceof WebAssembly.Memory)
  ) {
    return null;
  }
  try {
    if (ex.fc_build_manifest() !== 0) return null;
    const ptr = ex.fc_output_ptr(), len = ex.fc_output_len();
    if (!Number.isSafeInteger(ptr) || ptr < 0 || !Number.isSafeInteger(len) || len <= 0 ||
        ptr > ex.memory.buffer.byteLength - len) return null;
    const parsed = parseRecord(new Uint8Array(ex.memory.buffer, ptr, len), "fc_build_manifest()");
    // The enclosing file has a digest only after the module has been built.
    return validManifest(parsed) && !Object.hasOwn(parsed, "wasm_sha256") ? parsed : null;
  } catch {
    return null;
  }
}

/** Validate `fc_build_manifest()` against an expected `wasm-manifest.json` record. */
export function manifestProblem(
  got: WasmManifest | null,
  expected: WasmManifest,
): string | null {
  if (!validManifest(expected)) return "wasm-manifest mismatch: invalid web/src/wasm-manifest.json";
  let reason: string;
  if (!validManifest(got)) reason = "engine.wasm does not export a valid fc_build_manifest()";
  else if (got.closure_b3 !== expected.closure_b3) reason = `closure ${got.closure_b3} != expected ${expected.closure_b3}`;
  else if (got.file_count !== expected.file_count) reason = `file count ${got.file_count} != expected ${expected.file_count}`;
  else if (got.crates.join() !== expected.crates.join()) reason = `crates ${got.crates} != expected ${expected.crates}`;
  else return null;
  return `wasm-manifest mismatch: ${reason}.\n${recovery}`;
}

export const recovery = [
  "  Find a reviewed local copy: cd web && bun run wasm:restore",
  "  Or supply a file: cd web && bun run wasm:restore /path/to/reviewed.wasm",
  "  To build from the current Rust: cd web && bun run wasm",
  "  A new digest requires a separate review of the claims that use it.",
].join("\n");
const fixture = (dir: string) =>
  Bun.file(join(repo, "crates/fchem-formulation/tests/data", dir, "illustrative-2k-pu-a.toml")).text();

/** Exercise raw exports before installation. Refusal, disagreement and an unsupported
 * input all have different meanings. Neither an old module nor a constant badge qualifies. */
export function checkMassReceipts(engine: Engine) {
  const ids = new Set<string>();
  for (const formula of ["C9H6N2O2", "H2O", "C6H12O6", "C2H6O2", "CuSO4·5H2O"]) {
    const { status, json } = engine.admit(admitText(formula, "honest"));
    const checks = massChecks(json);
    if (status !== 0 || checks?.count !== 2 || !checks.primary.toolchain.endsWith(" wasm32-unknown-unknown"))
      throw Error(`Missing independent endpoint checks for ${formula}`);
    if (ids.has(String(json.receipt))) throw Error(`Repeated admission receipt for ${formula}`);
    ids.add(String(json.receipt));
  }
  const isotope = engine.admit(admitText("[2]H2O", "honest"));
  const checks = massChecks(isotope.json);
  if (isotope.status !== 0 || checks?.count !== 1 || checks.other.outcome !== "xcheck/isotope-label")
    throw Error("Isotope comparison must be reported as unavailable");
  for (const [mode] of ADMIT_SUBMIT.slice(1)) {
    const { status, json } = engine.admit(admitText("H2O", mode));
    if (status !== 2 || json.code !== "FCHEM-CLM-VERIFIER-DENY" ||
        ["receipt", "independent_checks", "effective_passes"].some(key => Object.hasOwn(json, key)))
      throw Error(`Expected a denial without a receipt for ${mode}`);
  }
}

export async function checkCandidate(
  candidate: string,
  expected?: string,
  expectedManifest?: WasmManifest,
): Promise<ArrayBuffer> {
  const path = resolve(candidate);
  const bytes = await Bun.file(path).arrayBuffer();
  const sha = Bun.SHA256.hash(bytes, "hex");
  if (expected !== undefined && sha !== expected) throw Error(`candidate SHA-256 mismatch: expected ${expected}, found ${sha}`);
  const mod = new WebAssembly.Module(bytes);
  const imports = WebAssembly.Module.imports(mod);
  if (imports.length) throw Error("the engine must import nothing, but imports " + JSON.stringify(imports));
  // Validate fc_build_manifest() FIRST so stale builds fail with one actionable wasm-manifest message.
  const builtManifest = readBuildManifest(new WebAssembly.Instance(mod));
  if (!builtManifest) {
    throw Error("wasm-manifest mismatch: candidate does not export valid fc_build_manifest()");
  }
  const wantManifest = expectedManifest ?? (expected !== undefined ? readPinnedManifest(repo) : undefined);
  if (wantManifest) {
    const problem = manifestProblem(builtManifest, wantManifest);
    if (problem) throw Error(problem);
  }
  const env = { ...process.env, FCHEM_CENSUS_WASM: path, FCHEM_CENSUS_SHA256: sha };
  const problems: string[] = [];
  console.log("Checking WebAssembly " + sha);
  // Run independent checks even after a failure. No bytes reach the installer
  // unless every selected check on this same digest has succeeded.
  async function check(name: string, run: () => unknown) {
    try {
      await run();
      console.log("PASS " + name);
    } catch (error) {
      problems.push(name);
      console.error("FAIL " + name, error instanceof Error ? error.message : error);
    }
  }
  async function run(cmd: string[], cwd = repo) {
    const child = Bun.spawn(cmd, { cwd, env, stdout: "inherit", stderr: "inherit" });
    const code = await child.exited;
    if (code !== 0) throw Error(cmd[0] + " exited with " + code);
  }

  const engine = () => wrap(new WebAssembly.Instance(mod), "candidate");
  await check("independent molar-mass receipts", () => checkMassReceipts(engine()));
  await check("weighing certificates", async () =>
    weighingStrip(engine(), await fixture("recipes"), await fixture("weighings"), true));
  await check("ring and conjugated stereo", () => checkRingDirections(engine()));
  await check("censuses and input boundaries", () =>
    run(["bun", "test", "src/alkane-census.test.ts", "src/balance-census.test.ts", "src/edges.test.ts",
      "src/hill-census.test.ts", "src/identity-discovery.test.ts"], join(repo, "web")));
  await check("identity witnesses", () => run(["bun", "web/src/identity-witnesses.ts", "--candidate"]));
  const source = process.env.FCHEM_OPENSMILES_DIR;
  if (source === undefined) {
    console.log("OpenSMILES external examples were not run. Set FCHEM_OPENSMILES_DIR to supply the pinned sources.");
  } else {
    await check("OpenSMILES examples", () => {
      if (!source.trim()) throw Error("empty FCHEM_OPENSMILES_DIR");
      return run(["python3", "-IB", "planning/tools/check_opensmiles.py", "--source", resolve(source),
        "--candidate", path, "--sha256", sha]);
    });
  }
  if (problems.length) throw Error("Candidate rejected by " + problems.join(", "));
  return bytes;
}

if (import.meta.main) {
  const [path, expected] = process.argv.slice(2);
  if (process.argv.length !== 4 || !path || !expected) throw Error("Usage: bun run check:wasm MODULE SHA256");
  await checkCandidate(path, expected);
}
