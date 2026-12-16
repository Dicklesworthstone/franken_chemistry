/** FW-64.01. Constitutional isomers only. https://oeis.org/A000602 has offset 0. */
import { expect, test } from "bun:test";
import { censusEngine } from "./census-engine";
import { hill } from "./figures/shared";

const counts = [1, 1, 1, 2, 3, 5, 9, 18, 35, 75, 159, 355];
type Tree = number[][];

// A rooted tree is an unordered multiset of smaller rooted trees. Balanced
// delimiters make the sorted children uniquely decodable. Forget the root by
// taking the least encoding over every vertex, independently of the Rust code.
function shape(tree: Tree): string {
  function visit(i: number, parent: number): string {
    const children = tree[i]!.filter(j => j !== parent).map(j => visit(j, i));
    return "(" + children.sort().join("") + ")";
  }
  return tree.map((_, i) => visit(i, -1)).sort()[0]!;
}

// Deleting a leaf of any nontrivial skeleton gives a smaller skeleton in
// which the former neighbour has degree < 4. Reverse all such deletions.
function grow(previous: Tree[]): Tree[] {
  const unique = new Map<string, Tree>();
  for (const tree of previous) {
    for (const [i, edges] of tree.entries()) {
      if (edges.length === 4) continue;
      const next = tree.map(row => row.slice());
      next[i]!.push(tree.length);
      next.push([i]);
      unique.set(shape(next), next);
    }
  }
  return [...unique.values()];
}

function spellings(tree: Tree): Set<string> {
  const texts = new Set<string>();
  for (const reverse of [false, true]) {
    function write(i: number, parent: number): string {
      const children = tree[i]!.filter(j => j !== parent);
      if (reverse) children.reverse();
      return "C" + children.map((j, k) => {
        const child = write(j, i);
        return k === children.length - 1 ? child : "(" + child + ")";
      }).join("");
    }
    for (let i = 0; i < tree.length; i++) texts.add(write(i, -1));
  }
  // Symmetry can collapse traversals. Methane and ethane have fewer than
  // three possible roots, so also exercise explicit hydrogen and charge.
  if (texts.size < 3) {
    const tail = [...texts][0]!.slice(1);
    const h = 4 - tree[0]!.length;
    texts.add(`[CH${h}]${tail}`);
    texts.add(`[CH${h}+0]${tail}`);
  }
  return texts;
}

const engine = censusEngine();
function read(text: string, tree: Tree, key: string): { id: string; canonical: string } {
  const { status, json, line } = engine.smiles(text);
  const n = tree.length;
  expect(status, line).toBe(0);
  expect(json.formula, text).toBe(`H${2*n+2}C${n === 1 ? "" : n}`);
  expect(hill(String(json.formula)), text).toBe(`C${n === 1 ? "" : n}H${2*n+2}`);
  expect(json.heavy_atoms, text).toBe(n);
  expect(json.rings, text).toBe(0);
  expect(json.admission, text).toBe("unadmitted");
  const id = json.molecule_id as string;
  const canonical = json.canonical as string;
  expect(id, text).toMatch(/^fchem:molecule:[0-9a-f]{64}$/);
  expect(canonical, text).toMatch(/^[C()]+$/);

  // Counts alone could miss an interchange of two skeletons. Compare the
  // returned graph against the enumerator, including per-atom valences.
  const observed: Tree = tree.map(() => []);
  const bonds = json.bonds as { a: number; b: number; o: number }[];
  expect(bonds, text).toHaveLength(n - 1);
  for (const { a, b, o } of bonds) {
    expect(o, text).toBe(1);
    observed[a]!.push(b);
    observed[b]!.push(a);
  }
  const connected = new Set([0]);
  for (const i of connected) for (const j of observed[i]!) connected.add(j);
  expect(connected.size, text).toBe(n); // connected and n-1 edges implies a tree
  expect(shape(observed), text).toBe(key);
  const atoms = json.atoms as { el: string; h: number }[];
  expect(atoms, text).toHaveLength(n);
  for (const [i, atom] of atoms.entries()) {
    expect(atom.el, text).toBe("C");
    expect(atom.h, text).toBe(4 - observed[i]!.length);
  }
  return { id, canonical };
}

function census(trees: Tree[], expected: number, identify: (text: string, tree: Tree, key: string) => string) {
  const ids = new Set<string>();
  let inputs = 0;
  for (const tree of trees) {
    const key = shape(tree);
    const texts = spellings(tree);
    expect(texts.size, key).toBeGreaterThanOrEqual(3);
    inputs += texts.size;
    const seen = new Set([...texts].map(text => identify(text, tree, key)));
    if (seen.size !== 1) throw new Error(`invariance failure for ${[...texts].join(", ")}`);
    ids.add([...seen][0]!);
  }
  if (ids.size !== expected) throw new Error(`count mismatch, got ${ids.size} expected ${expected}`);
  return { spellings: inputs, distinct_ids: ids.size };
}

test("FW-64.01 the census rejects erased branches and literal input identity", () => {
  const butanes = grow(grow(grow([[[]]])));
  expect(() => census(butanes, 2, text => text.replace(/[^C]/g, ""))).toThrow("count mismatch");
  expect(() => census(butanes, 2, text => text)).toThrow("invariance failure");
});

test("FW-64.01 all acyclic saturated carbon skeletons through C12 agree with A000602", () => {
  let trees: Tree[] = [[[]]];
  const rows = [];
  const all = new Set<string>();
  for (const [index, expected] of counts.entries()) {
    const start = performance.now();
    if (index > 0) trees = grow(trees);
    expect(trees.length, `C${index+1}`).toBe(expected);
    const canonicalByTree = new Map<string, string>();
    const result = census(trees, expected, (text, tree, key) => {
      const { id, canonical } = read(text, tree, key);
      if (!canonicalByTree.has(key)) {
        const replay = read(canonical, tree, key);
        expect(replay, text).toEqual({ id, canonical });
        canonicalByTree.set(key, canonical);
        all.add(id);
      }
      expect(canonical, text).toBe(canonicalByTree.get(key)!);
      return id;
    });
    rows.push({ n: index + 1, ...result, elapsed_ms: Math.round(performance.now() - start) });
  }
  expect(all.size).toBe(counts.reduce((a, b) => a+b));
  console.info("FW-64.01 census " + JSON.stringify(rows));
}, 60_000);
