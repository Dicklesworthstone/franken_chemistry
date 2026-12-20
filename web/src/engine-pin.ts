/**
 * The first step of `bun run test`: the installed engine must be the build the site's claims were reviewed against.
 * web/wasm/pkg/ is gitignored, so a checkout can hold an older engine or none. Many tests then fail without saying why.
 */
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { type WasmManifest, manifestProblem, readBuildManifest } from "./check-wasm";

const name = "web/wasm/pkg/engine.wasm";
const manifestName = "web/src/wasm-manifest.json";
const repo = resolve(import.meta.dir, "../..");

/** What is wrong with the installed engine, or null. */
export function engineProblem(
  bytes: Uint8Array | null,
  reviewed: string,
  expectedManifest?: WasmManifest,
): string | null {
  if (!bytes) {
    return [
      `${name} is missing.`,
      `  expected SHA-256 ${reviewed}`,
      "  To build it from the current Rust: cd web && bun run wasm",
      "  After a build with a new digest, review the claims that use it and record it in web/src/claim-review.json.",
      "  To run the tests on this engine anyway: cd web && bun test src",
    ].join("\n");
  }
  if (expectedManifest) {
    let actual: WasmManifest | null = null;
    try {
      actual = readBuildManifest(new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(bytes))));
    } catch {
      actual = null;
    }
    const mp = manifestProblem(actual, expectedManifest);
    if (mp) return mp;
  }
  const found = Bun.SHA256.hash(bytes, "hex");
  if (found === reviewed) return null;
  return [
    `${name} is not the build the site was reviewed against.`,
    `  expected SHA-256 ${reviewed}`,
    `  found SHA-256    ${found}`,
    "  To build it from the current Rust: cd web && bun run wasm",
    "  After a build with a new digest, review the claims that use it and record it in web/src/claim-review.json.",
    "  To run the tests on this engine anyway: cd web && bun test src",
  ].join("\n");
}

/** The repository's own crates in a Cargo.lock: the packages without a registry or Git source. */
export function localCrates(lock: string): string[] {
  return lock.split("[[package]]").slice(1).filter(p => !/^source = /m.test(p)).map(p => /^name = "(.+)"$/m.exec(p)![1]!);
}

// Usage: bun src/engine-pin.ts [REVIEW_JSON]
if (import.meta.main) {
  const path = join(repo, name);
  const review = JSON.parse(readFileSync(process.argv[2] ?? join(repo, "web/src/claim-review.json"), "utf8"));
  const manifestPath = join(repo, manifestName);
  const expectedManifest = existsSync(manifestPath)
    ? (JSON.parse(readFileSync(manifestPath, "utf8")) as WasmManifest)
    : undefined;
  const problem = engineProblem(existsSync(path) ? readFileSync(path) : null, review[name], expectedManifest);
  if (problem) {
    console.error(problem);
    process.exit(1);
  }
}
