/**
 * `bun run wasm`: builds web/wasm (the bridge to FrankenChemistry's own Rust: the formula, pu and recipe examples and the SMILES reader) for wasm32-unknown-unknown,
 * shrinks it with `wasm-opt -Oz` and writes web/wasm/pkg/engine.wasm, which src/build.ts fingerprints into
 * out/assets/.
 *
 * The plain cargo command goes through the RCH shim. RCH may run it
 * on a worker and copy the artefact back, so the script checks that the .wasm it reads was written by this build.
 * The target directory follows AGENTS.md: under ${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}, never a bare /tmp.
 *
 *   bun run wasm            build, optimise, write pkg/engine.wasm
 *   bun run wasm --no-opt   skip wasm-opt (copies the raw module)
 */
import { existsSync, mkdirSync, mkdtempSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { wrap } from "./figures/engine";
import { checkRingDirections } from "./identity-closure";
import { weighingStrip } from "./figures/shared";

const web = resolve(import.meta.dir, "..");
const repo = resolve(web, "..");
const crate = join(web, "wasm");
const manifest = join("web", "wasm", "Cargo.toml");
const pkg = join(crate, "pkg");
const out = join(pkg, "engine.wasm");
const base = process.env.RCH_TARGET_BASE || (process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "build/rch-target") : "") || process.env.TMPDIR || tmpdir();
const targetDir = join(base, "fchem_web_wasm");
const built = join(targetDir, "wasm32-unknown-unknown", "release", "fchem_web.wasm");

const which = (name: string) => Bun.which(name);
const wasmOpt = ["/opt/homebrew/bin/wasm-opt", which("wasm-opt")].find((p): p is string => !!p && existsSync(p));

async function sh(cmd: string[], cwd: string, env: Record<string, string> = {}) {
  console.log("$ " + cmd.join(" "));
  const p = Bun.spawn(cmd, { cwd, env: { ...process.env, ...env }, stdout: "inherit", stderr: "inherit" });
  const code = await p.exited;
  if (code !== 0) throw Error(`${cmd[0]} exited with ${code}`);
}

const kb = (bytes: number) => (bytes / 1024).toFixed(1) + " KB";

const started = Date.now();
const cargo = [
  "cargo",
  "build",
  "--locked",
  "--release",
  "-j",
  "1",
  "--target",
  "wasm32-unknown-unknown",
  "--manifest-path",
  manifest,
];
// Run from the repo root so the shim syncs crates/fchem-* alongside the bridge.
await sh(cargo, repo, { RCH_SYNC_TIMEOUT_MS: "400000", CARGO_TARGET_DIR: targetDir });
if (!existsSync(built)) throw Error(`the build reported success but ${built} is missing (did RCH copy it back?)`);
// A no-op rebuild leaves an older file in place; that is fine when the sources are older still.
const age = statSync(built).mtimeMs;
if (age < started - 1000) {
  const newest = (dir: string): number =>
    Math.max(...[...new Bun.Glob("**/*.{rs,toml}").scanSync({ cwd: dir, absolute: true })].map((f) => statSync(f).mtimeMs));
  const src = Math.max(newest(join(crate, "src")), statSync(join(crate, "Cargo.toml")).mtimeMs);
  if (src > age) throw Error(`${built} is older than the bridge sources; the build did not refresh it`);
  console.log("(cargo had nothing to rebuild)");
}

mkdirSync(pkg, { recursive: true });
const raw = statSync(built).size;
// rustc's wasm32-unknown-unknown defaults, every one in all current browsers. Named one by one rather than
// --all-features, so wasm-opt cannot introduce an instruction the input did not already need.
const features = [
  "--enable-bulk-memory",
  "--enable-bulk-memory-opt",
  "--enable-multivalue",
  "--enable-mutable-globals",
  "--enable-nontrapping-float-to-int",
  "--enable-reference-types",
  "--enable-sign-ext",
];
let candidate = built;
if (wasmOpt && !process.argv.includes("--no-opt")) {
  candidate = join(mkdtempSync(join(targetDir, "optimized-")), "engine.wasm");
  await sh([wasmOpt, "-Oz", ...features, "--strip-debug", "--strip-producers", built, "-o", candidate], crate);
} else {
  if (!process.argv.includes("--no-opt")) console.warn("wasm-opt not found; writing the unoptimised module");
}
const bytes = await Bun.file(candidate).arrayBuffer();
const mod = new WebAssembly.Module(bytes);
const imports = WebAssembly.Module.imports(mod);
if (imports.length) throw Error("the engine must import nothing, but imports " + JSON.stringify(imports));
// Test the actual shipping bytes before replacing the last working module. A new build cannot
// rely on the diagram's explanation for older engines that returned no certificate.
const fixture = (dir: string) =>
  Bun.file(join(repo, "crates/fchem-formulation/tests/data", dir, "illustrative-2k-pu-a.toml")).text();
const engine = wrap(new WebAssembly.Instance(mod), "candidate");
weighingStrip(engine, await fixture("recipes"), await fixture("weighings"), true);
checkRingDirections(engine);
// Exercise the optimized module before installation. Bind the tests to the
// bytes already in memory, even if the build path is reused concurrently.
const selected = {
  FCHEM_CENSUS_WASM: resolve(candidate),
  FCHEM_CENSUS_SHA256: Bun.SHA256.hash(bytes, "hex"),
};
await sh(["bun", "test", "src/alkane-census.test.ts", "src/balance-census.test.ts", "src/edges.test.ts",
  "src/identity-discovery.test.ts"], web, selected);
await sh(["bun", "web/src/identity-witnesses.ts", "--candidate"], repo, selected);
await Bun.write(out, bytes);
const gz = Bun.gzipSync(new Uint8Array(bytes)).length;
console.log(`engine.wasm: ${kb(raw)} raw, ${kb(bytes.byteLength)} packaged, ${kb(gz)} gzipped -> ${out}`);
