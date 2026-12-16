/** Exercise the exact module that would be installed, without modifying the package. */
import { join, resolve } from "node:path";
import { wrap } from "./figures/engine";
import { checkRingDirections } from "./identity-closure";
import { weighingStrip } from "./figures/shared";

const repo = resolve(import.meta.dir, "../..");
const fixture = (dir: string) =>
  Bun.file(join(repo, "crates/fchem-formulation/tests/data", dir, "illustrative-2k-pu-a.toml")).text();

export async function checkCandidate(candidate: string, expected?: string): Promise<ArrayBuffer> {
  const path = resolve(candidate);
  const bytes = await Bun.file(path).arrayBuffer();
  const sha = Bun.SHA256.hash(bytes, "hex");
  if (expected !== undefined && sha !== expected) throw Error("candidate SHA-256 mismatch");
  const mod = new WebAssembly.Module(bytes);
  const imports = WebAssembly.Module.imports(mod);
  if (imports.length) throw Error("the engine must import nothing, but imports " + JSON.stringify(imports));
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
