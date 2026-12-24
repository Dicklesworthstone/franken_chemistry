/**
 * The first step of `bun run test`: the installed engine must be the build the site's claims were reviewed against.
 * web/wasm/pkg/ is gitignored, so a checkout can hold an older engine or none. Many tests then fail without saying why.
 */
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { type WasmManifest, manifestProblem, readBuildManifest, readPinnedManifest, readReviewRecord, recovery } from "./check-wasm";
import { localCrates, sourceLag } from "./wasm-source";

export { localCrates, sourceLag };

const name = "web/wasm/pkg/engine.wasm";
const repo = resolve(import.meta.dir, "../..");
const conflictingPins = (reviewed: unknown, manifest: WasmManifest) =>
  `Conflicting engine pins for ${name}: claim-review.json ${reviewed}, wasm-manifest.json ${manifest.wasm_sha256}`;

/** A missing manifest or conflicting pins must stop both preflight and recovery. */
export function enginePins(root = repo, reviewPath = join(root, "web/src/claim-review.json")) {
  const reviewed = readReviewRecord(reviewPath)[name];
  const manifest = readPinnedManifest(root);
  if (typeof reviewed !== "string" || !/^[0-9a-f]{64}$/.test(reviewed) || reviewed !== manifest.wasm_sha256)
    throw Error(conflictingPins(reviewed, manifest));
  return { path: join(root, name), reviewed, manifest };
}

/** What is wrong with the installed engine, or null. */
export function engineProblem(
  bytes: Uint8Array | null,
  reviewed: string,
  expectedManifest?: WasmManifest,
): string | null {
  const found = bytes && Bun.SHA256.hash(bytes, "hex");
  if (!bytes || found !== reviewed) {
    return [
      bytes ? `${name} is not the build the site was reviewed against.` : `${name} is missing.`,
      `  expected SHA-256 ${reviewed}`,
      ...(found ? [`  found SHA-256    ${found}`] : []),
      recovery,
    ].join("\n");
  }
  if (expectedManifest) {
    if (expectedManifest.wasm_sha256 !== undefined && expectedManifest.wasm_sha256 !== reviewed)
      return conflictingPins(reviewed, expectedManifest);
    let actual: WasmManifest | null = null;
    try {
      actual = readBuildManifest(new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(bytes))));
    } catch {
      actual = null;
    }
    const mp = manifestProblem(actual, expectedManifest);
    if (mp) return mp;
  }
  return null;
}

// Usage: bun src/engine-pin.ts [--require-fresh-source] [--root PATH] [REVIEW_JSON]
if (import.meta.main) {
  try {
    let requireFreshSource = false;
    let checkRoot = repo;
    let reviewPath: string | undefined;
    const args = process.argv.slice(2);
    for (let i = 0; i < args.length; i++) {
      const arg = args[i]!;
      if (arg === "--require-fresh-source") {
        requireFreshSource = true;
      } else if (arg === "--root") {
        const next = args[++i];
        if (!next) throw Error("--root requires a path");
        checkRoot = resolve(next);
      } else if (!reviewPath) {
        reviewPath = arg;
      } else {
        throw Error(`Unexpected argument: ${arg}`);
      }
    }
    const { path, reviewed, manifest } = enginePins(checkRoot, reviewPath);
    const problem = engineProblem(existsSync(path) ? readFileSync(path) : null, reviewed, manifest);
    if (problem) throw Error(problem);
    const lag = sourceLag(checkRoot, manifest);
    if (lag) {
      if (requireFreshSource) throw Error(lag.message);
      console.warn("WARNING: " + lag.message);
    }
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
  }
}
