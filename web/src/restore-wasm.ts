/** Preserve previous engines on publication and restore the exact reviewed one from a local copy. */
import { linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { type WasmManifest, checkCandidate, manifestProblem, readBuildManifest } from "./check-wasm";
import { enginePins, engineProblem } from "./engine-pin";

const repo = resolve(import.meta.dir, "../..");
const digest = (b: Uint8Array) => Bun.SHA256.hash(b, "hex");

function directory(path: string) {
  const d = lstatSync(path, { throwIfNoEntry: false });
  if (!d) return null;
  if (!d.isDirectory()) throw Error(`Expected a directory at ${path}`);
  return `${d.dev}:${d.ino}`;
}

function snapshot(path: string) {
  const file = lstatSync(path, { throwIfNoEntry: false });
  if (!file) return null;
  if (!file.isFile()) throw Error(`Refusing to move a non-regular file at ${path}`);
  return { id: `${file.dev}:${file.ino}`, sha: digest(readFileSync(path)) };
}

/** Capture the checkout before any asynchronous work. Builds and repairs share the same publication path. */
function planPackage(root: string) {
  const web = join(root, "web"), src = join(web, "src"), wasm = join(web, "wasm"), pkg = join(wasm, "pkg");
  const folders = [web, src, wasm, pkg].map(path => ({ path, id: directory(path) }));
  const claim = join(src, "claim-review.json");
  const beforeClaim = snapshot(claim);
  function target(path: string) {
    const before = snapshot(path);
    return { path, before, unchanged: (file = path) => JSON.stringify(snapshot(file)) === JSON.stringify(before) };
  }
  const module = target(join(pkg, "engine.wasm"));
  const manifest = target(join(src, "wasm-manifest.json"));

  return (bytes: ArrayBuffer, record?: string) => {
    if (folders.some(({ path, id }) => directory(path) !== id))
      throw Error("Engine directory changed during checks");
    if (JSON.stringify(snapshot(claim)) !== JSON.stringify(beforeClaim) || !manifest.unchanged())
      throw Error("Engine pins changed during checks");
    if (!module.unchanged()) throw Error("Installed engine changed during checks");
    const changes = [{ file: module, data: new Uint8Array(bytes), name: "qualified.wasm", ext: "wasm" }];
    if (record !== undefined)
      changes.push({ file: manifest, data: new TextEncoder().encode(record), name: "manifest.json", ext: "json" });
    const writes = changes.filter(({ file, data }) => file.before?.sha !== digest(data));
    if (!writes.length) return { changed: false, previous: null };
    if (folders.some(({ path, id }) => path === pkg && id === null)) mkdirSync(pkg);

    // Keep all staged and displaced files in a fresh private directory. In particular, never
    // truncate an engine in place: it can share an inode with a previously checked copy.
    const dir = mkdtempSync(join(pkg, "restore-"));
    const staged = writes.map(({ file, data, name, ext }) => {
      // linkSync publishes atomically without clobbering another writer. Give the recovery
      // copy its own inode so an in-place edit to the installed file cannot change it.
      const copy = join(dir, name), stage = join(dir, "install-" + ext);
      writeFileSync(copy, data, { flag: "wx" });
      writeFileSync(stage, data, { flag: "wx" });
      const stagedFile = snapshot(stage);
      if (!stagedFile || stagedFile.sha !== digest(data) || snapshot(copy)?.sha !== stagedFile.sha)
        throw Error(`Staging failed at ${stage}`);
      const previous = file.before && join(dir, `previous-${file.before.sha}.${ext}`);
      return { file, stage, stagedFile, previous, published: false, moved: false };
    });
    try {
      for (const item of staged) {
        const { file, previous, stage } = item;
        if (!file.unchanged()) throw Error(`${file.path} changed during publication`);
        if (previous) {
          renameSync(file.path, previous);
          item.moved = true;
          if (!file.unchanged(previous)) throw Error(`${file.path} changed during publication`);
        }
        linkSync(stage, file.path); // exclusive even if a writer races the rename
        item.published = true;
      }
    } catch (cause) {
      const conflicts: string[] = [];
      for (const { file, previous, stagedFile, moved, published } of staged.reverse()) {
        try {
          if (published && JSON.stringify(snapshot(file.path)) === JSON.stringify(stagedFile))
            renameSync(file.path, join(dir, "interrupted-" + basename(file.path)));
          if (previous && moved) linkSync(previous, file.path);
        } catch {
          // A competing manifest must not prevent us from restoring the old module.
          conflicts.push(file.path);
        }
      }
      if (conflicts.length) throw Error(`Check ${conflicts.join(", ")} before retrying. Preserved files in ${dir}`, { cause });
      throw cause;
    }
    return { changed: true, previous: staged.find(item => item.file === module)?.previous ?? null };
  };
}

/** A new build updates its generated manifest, never claim-review.json. Call after candidate and native tests. */
export function planBuild(root = repo) {
  const publish = planPackage(root);
  return (bytes: ArrayBuffer, source: WasmManifest) => {
    const manifest = readBuildManifest(new WebAssembly.Instance(new WebAssembly.Module(bytes)));
    if (!manifest) throw Error("built engine.wasm did not emit a valid fc_build_manifest()");
    const mismatch = manifestProblem(manifest, source);
    if (mismatch) throw Error(mismatch);
    const wasm_sha256 = digest(new Uint8Array(bytes));
    const result = publish(bytes, JSON.stringify({ ...manifest, wasm_sha256 }, null, 2) + "\n");
    return { ...result, manifest, wasm_sha256 };
  };
}

export function planRestore(root = repo) {
  const publish = planPackage(root);
  const { reviewed, manifest } = enginePins(root);
  function install(bytes: ArrayBuffer) {
    const problem = engineProblem(new Uint8Array(bytes), reviewed, manifest);
    if (problem) throw Error(problem);
    return publish(bytes);
  }
  // Keep the original comparison private, including the ordered list of crates.
  return { reviewed, manifest: structuredClone(manifest), install };
}

/** Look only in the package, its recovery folders and the local site assets. A name is never evidence. */
export function reviewedCopy(reviewed: string, root = repo, out = join(root, "web/out")) {
  const pkg = join(root, "web/wasm/pkg");
  const assets = join(out, "assets");
  const entries = (dir: string) => lstatSync(dir, { throwIfNoEntry: false })?.isDirectory()
    ? readdirSync(dir, { withFileTypes: true }) : [];
  function match(dir: string) {
    for (const entry of entries(dir)) {
      if (!entry.isFile() || !entry.name.endsWith(".wasm")) continue;
      const path = join(dir, entry.name);
      if (snapshot(path)?.sha === reviewed) return path;
    }
  }
  const direct = match(pkg) ?? match(assets);
  if (direct) return direct;
  for (const entry of entries(pkg)) {
    if (!entry.isDirectory() || !entry.name.startsWith("restore-")) continue;
    const copy = match(join(pkg, entry.name));
    if (copy) return copy;
  }
  throw Error(`No local module matches ${reviewed}. Pass an existing reviewed copy to bun run wasm:restore MODULE.`);
}

if (import.meta.main) {
  try {
    const [candidate] = process.argv.slice(2);
    if (process.argv.length > 3 || candidate === "") throw Error("Usage: bun run wasm:restore [MODULE]");
    const plan = planRestore();
    const source = candidate ?? reviewedCopy(plan.reviewed, repo, process.env.OUT_DIR || undefined);
    console.log("Checking local copy " + source);
    const bytes = await checkCandidate(source, plan.reviewed, plan.manifest);
    const result = plan.install(bytes);
    if (result.previous) console.log("Previous module preserved at " + result.previous);
    console.log(`${result.changed ? "Restored" : "Already installed"} reviewed engine ${plan.reviewed}`);
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
  }
}
