import { expect, test } from "bun:test";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { manifestProblem, readReviewRecord } from "./check-wasm";
import { enginePins, engineProblem } from "./engine-pin";
import { planBuild, planRestore, reviewedCopy } from "./restore-wasm";

const { path, reviewed, manifest } = enginePins();
const bytes = await Bun.file(path).arrayBuffer();
const stale = "earlier build";

function fixture(pin: unknown = reviewed, build: unknown = manifest) {
  const base = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  const root = mkdtempSync(join(base, "fchem-restore-"));
  const src = join(root, "web/src");
  const pkg = join(root, "web/wasm/pkg");
  const file = join(pkg, "engine.wasm");
  mkdirSync(src, { recursive: true });
  mkdirSync(join(root, "web/wasm"));
  writeFileSync(join(src, "claim-review.json"), JSON.stringify({ "web/wasm/pkg/engine.wasm": pin }), { flag: "wx" });
  if (build) writeFileSync(join(src, "wasm-manifest.json"), JSON.stringify(build), { flag: "wx" });
  return { root, pkg, file, src };
}

test("a clean checkout can recover the reviewed module, and a repeat leaves it alone", () => {
  const { root, pkg, file } = fixture();
  expect(planRestore(root).install(bytes)).toEqual({ changed: true, previous: null });
  const inode = lstatSync(file).ino, entries = readdirSync(pkg);
  expect(engineProblem(readFileSync(file), reviewed, manifest)).toBeNull();
  expect(planRestore(root).install(bytes)).toEqual({ changed: false, previous: null });
  expect(lstatSync(file).ino).toBe(inode);
  expect(readdirSync(pkg)).toEqual(entries);
});

test("editing the active inode cannot corrupt the only reviewed recovery copy", async () => {
  const { root, file } = fixture();
  planRestore(root).install(bytes);
  writeFileSync(file, "append", { flag: "a" });
  const copy = reviewedCopy(reviewed, root);
  expect(lstatSync(copy).ino).not.toBe(lstatSync(file).ino);
  expect(readFileSync(copy)).toEqual(Buffer.from(bytes));
  const { previous } = planRestore(root).install(await Bun.file(copy).arrayBuffer());
  expect(readFileSync(previous!).subarray(-6).toString()).toBe("append");
  expect(readFileSync(file)).toEqual(Buffer.from(bytes));
});

test("a rejected candidate leaves the old file in place, a successful repair preserves it", () => {
  const { root, pkg, file } = fixture();
  mkdirSync(pkg);
  writeFileSync(file, stale, { flag: "wx" });
  const inode = lstatSync(file).ino;
  const plan = planRestore(root);
  expect(() => plan.install(bytes.slice(1))).toThrow("wasm:restore");
  expect(readFileSync(file, "utf8")).toBe(stale);
  expect(readdirSync(pkg)).toEqual(["engine.wasm"]);
  const { previous } = plan.install(bytes);
  expect(lstatSync(previous!).ino).toBe(inode);
  expect(readFileSync(previous!, "utf8")).toBe(stale);
  expect(engineProblem(readFileSync(file), reviewed, manifest)).toBeNull();
});

test("recovery refuses to replace a concurrent install or move a symlink", () => {
  const { root, pkg, file } = fixture();
  mkdirSync(pkg);
  const plan = planRestore(root);
  writeFileSync(file, stale, { flag: "wx" });
  expect(() => plan.install(bytes)).toThrow("changed during checks");
  expect(readFileSync(file, "utf8")).toBe(stale);
  const other = fixture();
  mkdirSync(other.pkg);
  symlinkSync(file, other.file);
  expect(() => planRestore(other.root)).toThrow("non-regular");
  expect(lstatSync(other.file).isSymbolicLink()).toBeTrue();
});

test("recovery rechecks file identity, content and package directory after qualification", () => {
  for (const change of ["inode", "content", "directory"]) {
    const { root, pkg, file } = fixture();
    mkdirSync(pkg);
    if (change !== "directory") writeFileSync(file, stale, { flag: "wx" });
    const plan = planRestore(root);
    if (change === "directory") {
      renameSync(pkg, join(root, "old-pkg"));
      mkdirSync(pkg);
    } else if (change === "inode") {
      renameSync(file, join(root, "old-engine"));
      writeFileSync(file, stale, { flag: "wx" });
    } else {
      writeFileSync(file, " in progress", { flag: "a" });
    }
    expect(() => plan.install(bytes)).toThrow("changed during checks");
    if (change === "directory") expect(readdirSync(pkg)).toEqual([]);
    else expect(readFileSync(file, "utf8")).toBe(change === "inode" ? stale : stale + " in progress");
  }
});

test("truncated and non-object pin files fail before installation and identify their source", () => {
  for (const name of ["claim-review.json", "wasm-manifest.json"]) {
    const { root, src } = fixture();
    const path = join(src, name);
    renameSync(path, join(src, "complete.json"));
    writeFileSync(path, "{", { flag: "wx" });
    expect(() => planRestore(root)).toThrow(`Invalid JSON in ${path}`);
    renameSync(path, join(src, "partial.json"));
    writeFileSync(path, "null", { flag: "wx" });
    expect(() => planRestore(root)).toThrow(`Expected a JSON object in ${path}`);
  }
});

test("both SHA pins, the schema and every part of the embedded manifest must agree", () => {
  const other = { ...manifest, wasm_sha256: "a".repeat(64) };
  expect(engineProblem(new Uint8Array(bytes), reviewed, other)).toContain("Conflicting engine pins");
  for (const pin of [null, reviewed.slice(1), "a".repeat(64)]) {
    expect(() => planRestore(fixture(pin).root)).toThrow("Conflicting engine pins");
  }
  expect(() => planRestore(fixture(reviewed, null).root)).toThrow("wasm-manifest.json");
  expect(() => planRestore(fixture(reviewed, { ...manifest, wasm_sha256: null }).root)).toThrow("Conflicting");
  for (const diff of [
    { schema: "other" }, { closure_b3: "b3:1" }, { file_count: 0 }, { crates: ["fchem-web", "fchem-web"] },
    { file_count: manifest.file_count + 1 }, { crates: manifest.crates.slice(0, -1) },
    { crates: [manifest.crates[0]!, ...manifest.crates.slice(1).reverse()] },
  ]) {
    const altered = { ...manifest, ...diff };
    expect(manifestProblem(altered, manifest)).toContain("wasm-manifest mismatch");
    expect(manifestProblem(manifest, altered)).toContain("wasm-manifest mismatch");
  }
  const { root, src } = fixture();
  const plan = planRestore(root);
  const record = join(src, "wasm-manifest.json");
  renameSync(record, join(src, "before.json"));
  writeFileSync(record, JSON.stringify({ ...manifest, file_count: manifest.file_count + 1 }), { flag: "wx" });
  expect(() => plan.install(bytes)).toThrow("pins changed during checks");
  expect(() => planRestore(root).install(bytes)).toThrow("file count");
});

test("editing a returned manifest cannot change which module the recovery plan accepts", () => {
  for (const field of ["file count", "crates"]) {
    const other = structuredClone(manifest);
    if (field === "file count") other.file_count++;
    else [other.crates[1], other.crates[2]] = [other.crates[2]!, other.crates[1]!];
    for (const valid of [false, true]) {
      const record = valid ? manifest : other;
      const { root, file, src, pkg } = fixture(reviewed, record);
      const plan = planRestore(root);
      const edited = valid ? other : manifest;
      plan.manifest.file_count = edited.file_count;
      plan.manifest.crates.splice(0, plan.manifest.crates.length, ...edited.crates);
      if (valid) {
        expect(plan.install(bytes).changed).toBeTrue();
        expect(readFileSync(file)).toEqual(Buffer.from(bytes));
      } else {
        expect(() => plan.install(bytes)).toThrow(field);
        expect(lstatSync(pkg, { throwIfNoEntry: false })).toBeUndefined();
      }
      expect(readReviewRecord(join(src, "wasm-manifest.json"))).toEqual(record);
      expect(readReviewRecord(join(src, "claim-review.json"))).toEqual({ "web/wasm/pkg/engine.wasm": reviewed });
    }
  }
});

test("ambiguous and invalid UTF-8 pins cannot hide behind a valid final digest", () => {
  for (const [name, key] of [
    ["claim-review.json", "web/wasm/pkg/engine.wasm"],
    ["wasm-manifest.json", "wasm_sha256"],
  ] as const) {
    const { root, src } = fixture();
    const path = join(src, name);
    const record = readFileSync(path, "utf8");
    const escaped = key.replace("w", "\\u0077");
    renameSync(path, join(src, "original.json"));
    writeFileSync(path, '{"' + escaped + '":"earlier",' + record.slice(1), { flag: "wx" });
    expect(() => planRestore(root)).toThrow("Duplicate or nested field in " + path);
    renameSync(path, join(src, "duplicate.json"));
    writeFileSync(path, Buffer.concat([Buffer.from('{"'), Buffer.of(255), Buffer.from('":"value"}')]), { flag: "wx" });
    expect(() => planRestore(root)).toThrow("Invalid JSON in " + path);
  }
  const { src } = fixture();
  const path = join(src, "escaped.json");
  const data = { 'not":a key': 'colon ": with a quote', crates: ['"a":'] };
  writeFileSync(path, JSON.stringify(data), { flag: "wx" });
  expect(readReviewRecord(path)).toEqual(data);
});

test("local discovery accepts only a regular file with the complete reviewed digest", () => {
  const { root, pkg, file } = fixture();
  const assets = join(root, "web/out/assets");
  mkdirSync(assets, { recursive: true });
  mkdirSync(pkg);
  writeFileSync(file, stale, { flag: "wx" });
  writeFileSync(join(assets, "engine-deadbeef.wasm"), stale, { flag: "wx" });
  const external = join(root, "other.wasm");
  writeFileSync(external, new Uint8Array(bytes), { flag: "wx" });
  symlinkSync(external, join(assets, "shortcut.wasm"));
  expect(() => reviewedCopy(reviewed, root)).toThrow("No local module matches");
  expect(readFileSync(file, "utf8")).toBe(stale);
  const asset = join(assets, "engine-local.wasm");
  writeFileSync(asset, new Uint8Array(bytes), { flag: "wx" });
  expect(reviewedCopy(reviewed, root)).toBe(asset);
  const install = planRestore(root);
  const qualified = readFileSync(asset);
  renameSync(asset, join(root, "original.wasm"));
  writeFileSync(asset, stale, { flag: "wx" });
  expect(install.install(qualified.buffer.slice(qualified.byteOffset, qualified.byteOffset + qualified.length) as ArrayBuffer).changed).toBeTrue();
  expect(readFileSync(file)).toEqual(Buffer.from(bytes));
  expect(reviewedCopy(reviewed, root)).toBe(file);
});

test("rebuilding keeps the previous recovery copy intact and cannot grant review", () => {
  const { root, src, file } = fixture();
  planRestore(root).install(bytes);
  const previousId = lstatSync(file).ino;
  const oldPins = readFileSync(join(src, "claim-review.json"));
  const install = planBuild(root);
  // Append one inert custom section. It is a valid module with the same manifest but different bytes.
  const next = new Uint8Array(bytes.byteLength + 4);
  next.set(new Uint8Array(bytes));
  next.set([0, 2, 1, 65], bytes.byteLength);
  const { previous, wasm_sha256 } = install(next.buffer, manifest);
  expect(lstatSync(previous!).ino).toBe(previousId);
  expect(readFileSync(previous!)).toEqual(Buffer.from(bytes));
  expect(readFileSync(file)).toEqual(Buffer.from(next));
  expect(lstatSync(file).ino).not.toBe(previousId);
  expect(readFileSync(join(src, "claim-review.json"))).toEqual(oldPins);
  expect(readReviewRecord(join(src, "wasm-manifest.json")).wasm_sha256).toBe(wasm_sha256);
  expect(() => planRestore(root)).toThrow("Conflicting engine pins");
  expect(() => install(bytes, manifest)).toThrow("changed during checks");
  expect(readFileSync(reviewedCopy(reviewed, root))).toEqual(Buffer.from(bytes));
  const inode = lstatSync(file).ino;
  expect(planBuild(root)(next.buffer, manifest).changed).toBeFalse();
  expect(lstatSync(file).ino).toBe(inode);
  expect(() => planBuild(root)(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]).buffer, manifest)).toThrow("fc_build_manifest");
  expect(lstatSync(file).ino).toBe(inode);
});

test("a build from other sources cannot replace the engine or its manifest", () => {
  const { root, src, pkg, file } = fixture();
  mkdirSync(pkg);
  writeFileSync(file, stale, { flag: "wx" });
  const before = readFileSync(join(src, "wasm-manifest.json"));
  const install = planBuild(root);
  for (const other of [
    { ...manifest, closure_b3: "b3:" + "a".repeat(64) },
    { ...manifest, file_count: manifest.file_count + 1 },
    { ...manifest, crates: manifest.crates.slice(0, -1) },
  ]) expect(() => install(bytes, other)).toThrow("wasm-manifest mismatch");
  expect(readFileSync(file, "utf8")).toBe(stale);
  expect(readFileSync(join(src, "wasm-manifest.json"))).toEqual(before);
  expect(readdirSync(pkg)).toEqual(["engine.wasm"]);
});

test("a writer replacing the engine, a review file or a parent directory interrupts a build", () => {
  for (const change of ["engine", "review", "parent"]) {
    const { root, src, file, pkg } = fixture();
    mkdirSync(pkg);
    writeFileSync(file, stale, { flag: "wx" });
    const install = planBuild(root);
    if (change === "engine") writeFileSync(file, " more", { flag: "a" });
    else if (change === "review") writeFileSync(join(src, "claim-review.json"), "\n", { flag: "a" });
    else {
      const wasm = join(root, "web/wasm"), moved = join(root, "moved");
      renameSync(wasm, moved);
      symlinkSync(moved, wasm);
      expect(() => planRestore(root)).toThrow("Expected a directory");
    }
    expect(() => install(bytes, manifest)).toThrow();
    expect(readFileSync(file, "utf8")).toBe(change === "engine" ? stale + " more" : stale);
  }
});
