/** Reconstruct web/wasm/build.rs's source manifest independently of Cargo's timestamps. */
import { execFileSync } from "node:child_process";
import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import type { WasmManifest } from "./check-wasm";

/** The repository's own crates in a Cargo.lock: the packages without a registry or Git source. */
export function localCrates(lock: string): string[] {
  return lock.split("[[package]]").slice(1).filter(p => !/^source = /m.test(p)).map(p => /^name = "(.+)"$/m.exec(p)![1]!);
}

export interface SourceLagReport {
  pinned: WasmManifest;
  current: WasmManifest;
  message: string;
}

/** Compare a pinned wasm-manifest against the live Rust sources in `root`. Returns null when current. */
export function sourceLag(root: string, pinned: WasmManifest): SourceLagReport | null {
  const current = wasmSource(root);
  const diffs: string[] = [];
  if (current.closure_b3 !== pinned.closure_b3)
    diffs.push(`closure_b3 pinned ${pinned.closure_b3} != tree ${current.closure_b3}`);
  if (current.file_count !== pinned.file_count)
    diffs.push(`file_count pinned ${pinned.file_count} != tree ${current.file_count}`);
  if (current.crates.join(",") !== pinned.crates.join(","))
    diffs.push(`crates pinned [${pinned.crates.join(", ")}] != tree [${current.crates.join(", ")}]`);
  if (!diffs.length) return null;
  const message = [
    "Pinned web/wasm/pkg/engine.wasm lags the Rust sources in the tree (fc-bd-001-9nll1):",
    ...diffs.map(d => `  ${d}`),
    "  Rebuild and re-pin before deploying: cd web && bun run wasm",
  ].join("\n");
  return { pinned, current, message };
}

export function wasmInputs(root: string) {
  const read = (path: string) => readFileSync(join(root, path), "utf8");
  const bridge = "web/wasm";
  const build = read(bridge + "/build.rs");
  // The doctor also reads the two lists from build.rs. Independently compare the crate list
  // to the locked local packages, including crates reached only through another dependency.
  function list(name: string) {
    const body = build.split("const " + name + ":")[1]?.split("];")[0];
    const values = Array.from(body?.matchAll(/"([^"]+)"/g) ?? [], match => match[1]!);
    if (!values.length || values.some(v => !/^[a-zA-Z0-9_./-]+$/.test(v) || v.startsWith("/") || v.split("/").includes("..")))
      throw Error("Invalid " + name + " in web/wasm/build.rs");
    return values;
  }
  const crates = ["fchem-web", ...list("CONSUMED_CRATES")];
  const packages = localCrates(read(bridge + "/Cargo.lock"));
  if (crates.slice().sort().join() !== packages.sort().join())
    throw Error("WebAssembly build inputs do not match the local packages in Cargo.lock: " + packages.join(", "));
  const files = new Set([bridge + "/Cargo.toml", bridge + "/Cargo.lock", bridge + "/build.rs", ...list("INCLUDED_EXAMPLES")]);
  function walk(dir: string, rs: boolean) {
    if (!lstatSync(join(root, dir)).isDirectory()) throw Error("Expected a directory at " + dir);
    for (const item of readdirSync(join(root, dir), { withFileTypes: true })) {
      const path = dir + "/" + item.name;
      if (item.isSymbolicLink()) throw Error("Symlink in source tree: " + path);
      if (item.isDirectory()) walk(path, rs);
      else if (item.isFile() && (!rs || path.endsWith(".rs"))) files.add(path);
    }
  }
  walk(bridge + "/src", true);
  for (const name of crates.slice(1)) {
    const base = "crates/" + name;
    files.add(base + "/Cargo.toml");
    // Cargo implicitly runs a local build.rs, even if the manifest never names it.
    const script = base + "/build.rs";
    if (lstatSync(join(root, script), { throwIfNoEntry: false }) && !files.has(script))
      throw Error("Unlisted build script in the WebAssembly source tree: " + script);
    walk(base + "/src", true);
    if (lstatSync(join(root, base, "data"), { throwIfNoEntry: false })) walk(base + "/data", false);
  }
  for (const path of files)
    if (!lstatSync(join(root, path)).isFile()) throw Error("Expected a regular build input at " + path);
  return { crates, files: [...files].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))) };
}

export function wasmSource(root: string): WasmManifest {
  const { crates, files } = wasmInputs(root);
  const flags = ["--num-threads", "1", "--no-names"];
  const hashes = execFileSync("b3sum", [...flags, "--", ...files], { cwd: root, encoding: "utf8" }).trim().split("\n");
  if (hashes.length !== files.length || hashes.some(h => !/^[\da-f]{64}$/.test(h)))
    throw Error("Incomplete b3sum output for the WebAssembly source files");
  const input = "org.franken-chemistry.web.wasm-closure.v1\n" + files.map((f, i) => f + "\0" + hashes[i] + "\n").join("");
  const hash = execFileSync("b3sum", flags, { input, encoding: "utf8" }).trim();
  return { schema: "fchem.wasm-manifest.v1", crates, file_count: files.length, closure_b3: "b3:" + hash };
}
