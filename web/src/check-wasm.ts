/** Exercise the exact module that would be installed, without modifying the package. */
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { type Engine, wrap } from "./figures/engine";
import { massChecks } from "./figures/receipt";
import { checkRingDirections } from "./identity-closure";
import { ADMIT_SUBMIT, admitText, weighingStrip } from "./figures/shared";

const repo = resolve(import.meta.dir, "../..");
const decoder = new TextDecoder();

export interface WasmManifest {
  schema: string;
  closure_b3: string;
  crates: string[];
  file_count: number;
  wasm_sha256?: string;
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
  const status = (ex.fc_build_manifest as () => number)();
  if (status !== 0) return null;
  const ptr = (ex.fc_output_ptr as () => number)();
  const len = (ex.fc_output_len as () => number)();
  const text = decoder.decode(new Uint8Array(ex.memory.buffer, ptr, len));
  const parsed = JSON.parse(text) as WasmManifest;
  if (
    parsed.schema !== "fchem.wasm-manifest.v1" ||
    typeof parsed.closure_b3 !== "string" ||
    !parsed.closure_b3.startsWith("b3:") ||
    !Array.isArray(parsed.crates)
  ) {
    return null;
  }
  return parsed;
}

/** Validate `fc_build_manifest()` against an expected `wasm-manifest.json` record. */
export function manifestProblem(
  got: WasmManifest | null,
  expected: WasmManifest,
): string | null {
  if (!got) {
    return [
      `wasm-manifest mismatch: engine.wasm does not export fc_build_manifest() (expected closure ${expected.closure_b3.slice(0, 15)}).`,
      "  Rebuild the WebAssembly bridge: cd web && bun run wasm",
    ].join("\n");
  }
  if (got.closure_b3 !== expected.closure_b3) {
    return [
      `wasm-manifest mismatch: engine.wasm closure ${got.closure_b3.slice(0, 15)} != expected ${expected.closure_b3.slice(0, 15)}.`,
      "  Rebuild the WebAssembly bridge: cd web && bun run wasm",
    ].join("\n");
  }
  return null;
}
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
  const manifestPath = join(repo, "web/src/wasm-manifest.json");
  const wantManifest =
    expectedManifest ??
    (expected !== undefined && existsSync(manifestPath)
      ? (JSON.parse(readFileSync(manifestPath, "utf8")) as WasmManifest)
      : undefined);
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
