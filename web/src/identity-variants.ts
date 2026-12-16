/** FW-65 test generator. Read only the explicit, Kekulé PubChem dialect.
 * No traversal, atom numbering, ring perception or stereo from the system under test. */
type Edge = { a: number; b: number; mark: string; position: number; closure: boolean };
type Node = { label: string; position: number; neighbors: number[] };
type Graph = { atoms: Node[]; edges: Edge[]; parts: string[] };
const reverse = (s: string) => s === "/" ? "\\" : s === "\\" ? "/" : s;

function parse(text: string): Graph {
  const parts = text.match(/\[[^\]]+\]|Br|Cl|%\d\d|./gs) ?? [];
  const atoms: Node[] = [], edges: Edge[] = [], stack: number[] = [];
  const rings = new Map<number, { from: number; position: number; slot: number }>();
  let prev = -1, pending = -1;
  const need = (ok: unknown) => { if (!ok) throw Error("outside generator dialect"); };
  for (const [i, token] of parts.entries()) {
    if (token === "(") { stack.push(prev); continue; }
    if (token === ")") { need(stack.length); prev = stack.pop()!; continue; }
    if (token === ".") { prev = -1; continue; }
    if (/^[-=#$\\/]+$/.test(token)) { pending = i; continue; }
    if (/^(?:\d|%\d\d)$/.test(token)) {
      need(prev >= 0);
      const label = Number(token.replace("%", ""));
      const open = rings.get(label);
      const here = atoms[prev]!.neighbors;
      if (open) {
        const { from, position, slot } = open;
        const mark = parts[position] ?? reverse(parts[pending] ?? "");
        need(from !== prev && (pending < 0 || reverse(parts[pending]!) === mark));
        atoms[from]!.neighbors[slot] = prev;
        here.push(from);
        edges.push({ a: from, b: prev, mark, position: Math.max(position, pending), closure: true });
        rings.delete(label);
      } else {
        rings.set(label, { from: prev, position: pending, slot: here.length });
        here.push(-2);
      }
    } else {
      need(/^(?:\[[^\]]+\]|Cl|Br|[BCNOPSFI])$/.test(token));
      const next = atoms.length, neighbors: number[] = [];
      if (prev >= 0) {
        neighbors.push(prev);
        atoms[prev]!.neighbors.push(next);
        edges.push({ a: prev, b: next, mark: parts[pending] ?? "", position: pending, closure: false });
      }
      // SMILES orders a virtual H first at a root and just after the incoming ligand elsewhere.
      if (/@{1,2}H/.test(token)) neighbors.push(-1);
      atoms.push({ label: token, position: i, neighbors });
      prev = next;
    }
    pending = -1;
  }
  need(atoms.length && atoms.length <= 512 && !stack.length && !rings.size && pending < 0);
  return { parts, atoms, edges };
}

function shuffleFor(tag: string) {
  const bytes = new Bun.CryptoHasher("sha256").update("fchem-fw65-walk-v1/" + tag).digest();
  let state = bytes.readUInt32BE(0) || 1;
  return (items: number[]) => {
    for (let j = items.length - 1; j > 0; j--) {
      state ^= state << 13; state ^= state >>> 17; state ^= state << 5;
      const k = (state >>> 0) % (j + 1);
      [items[j], items[k]] = [items[k]!, items[j]!];
    }
    return items;
  };
}

function walk({ atoms, edges }: Graph, tag: string) {
  const shuffle = shuffleFor(tag);
  const order = new Map<number, number>();
  const tree = new Set<Edge>();
  const incident = atoms.map(() => new Map<number, Edge>());
  const marks = atoms.map(() => [] as { other: number; mark: string }[]);
  const children = atoms.map(() => [] as number[]);
  for (const e of edges) {
    incident[e.a]!.set(e.b, e);
    incident[e.b]!.set(e.a, e);
  }
  function visit(i: number) {
    order.set(i, order.size);
    for (const j of shuffle([...incident[i]!.keys()])) {
      if (order.has(j)) continue;
      tree.add(incident[i]!.get(j)!);
      children[i]!.push(j);
      visit(j);
    }
  }
  const roots = [];
  for (const i of shuffle(atoms.map((_, i) => i))) {
    if (!order.has(i)) { visit(i); roots.push(i); }
  }
  const labels = shuffle(Array.from({ length: 99 }, (_, i) => i + 1));
  for (const e of edges) {
    if (tree.has(e)) continue;
    const n = labels.pop();
    if (!n) throw Error("too many closures for generator");
    const index = (n >= 10 ? "%" : "") + n;
    const forward = order.get(e.a)! < order.get(e.b)!;
    marks[e.a]!.push({ other: e.b, mark: (forward ? e.mark : "") + index });
    marks[e.b]!.push({ other: e.a, mark: (forward ? "" : reverse(e.mark)) + index });
  }
  function emit(i: number, parent: number): string {
    const { label, neighbors } = atoms[i]!;
    let symbol = label;
    const kids = children[i]!;
    if (label.includes("@")) {
      const now = [...(parent < 0 ? [] : [parent]), ...(neighbors.includes(-1) ? [-1] : []),
        ...marks[i]!.map(m => m.other), ...kids];
      if (now.length !== 4 || neighbors.length !== 4) throw Error("unsupported stereo");
      const perm = now.map(j => neighbors.indexOf(j));
      let odd = false;
      for (let a = 0; a < 4; a++) for (let b = a + 1; b < 4; b++) if (perm[a]! > perm[b]!) odd = !odd;
      if (odd) symbol = symbol.replace(/@@?/, m => m === "@" ? "@@" : "@");
    }
    let result = symbol + marks[i]!.map(m => m.mark).join("");
    for (const [k, j] of kids.entries()) {
      const e = incident[i]!.get(j)!;
      const sub = (e.a === i ? e.mark : reverse(e.mark)) + emit(j, i);
      result += k === kids.length - 1 ? sub : "(" + sub + ")";
    }
    return result;
  }
  return roots.map(i => emit(i, -1)).join(".");
}

function edit(g: Graph, pos: number, token: string) {
  const copy = g.parts.slice();
  copy[pos] = token;
  return copy.join("");
}

const other = (e: Edge, v: number) => v === e.a ? e.b : e.a;
const adjacent = (g: Graph, v: number) => g.edges.filter(e => e.a === v || e.b === v);
const weight = (e: Edge) => e.mark === "=" ? 2 : e.mark === "#" ? 3 : e.mark === "$" ? 4 : 1;

// A tree path of five edges plus its closure gives a six-membered ring.
// Require alternating orders and reject fused or externally bridged cycles.
function aromatic(g: Graph) {
  for (const edge of g.edges) {
    if (!edge.closure) continue;
    const path: Edge[] = [];
    function find(i: number, prev: number): boolean {
      if (g.atoms[i]!.label !== "C") return false;
      if (i === edge.b) return path.length === 5;
      if (path.length === 5) return false;
      for (const e of adjacent(g, i)) {
        if (e.closure || other(e, i) === prev) continue;
        path.push(e);
        if (find(other(e, i), i)) return true;
        path.pop();
      }
      return false;
    }
    if (!find(edge.a, -1)) continue;
    path.push(edge);
    if (!path.every((e,i) => ["", "-", "="].includes(e.mark) && weight(e)+weight(path[(i+1)%6]!) === 3)) continue;
    const vertices = new Set(path.flatMap(e => [e.a, e.b]));
    const seen = new Set(vertices);
    function separate(v: number, from: number): boolean {
      if (vertices.has(v)) return false;
      if (seen.has(v)) return true;
      seen.add(v);
      return adjacent(g, v).every(e => other(e,v) === from || separate(other(e,v), v));
    }
    if (![...vertices].every(v => adjacent(g,v).every(e => path.includes(e)
        || (weight(e) === 1 && separate(other(e,v),v))))) continue;
    const copy = g.parts.slice();
    for (const v of vertices) copy[g.atoms[v]!.position] = "c";
    for (const e of path) if (e.position >= 0) copy[e.position] = "";
    return copy.join("");
  }
}

// Different refined colours suffice to distinguish ligands. Equal colours
// are inconclusive. Ignore stereo itself, bond-order and aromatic spellings.
function stereo(g: Graph) {
  if (g.atoms.some(a => a.label.includes("@"))) {
    const elements = g.atoms.map(a => a.label.match(/[A-Z][a-z]?/)?.[0] ?? "?");
    let colors = elements.map(e => elements.indexOf(e));
    for (let pass = 0; pass < g.atoms.length; pass++) {
      const keys = g.atoms.map((a,i) => colors[i] + ":" +
        a.neighbors.filter(j => j >= 0 && elements[j] !== "H").map(j => colors[j]!).sort().join(","));
      const indices = new Map<string, number>();
      const refined = keys.map(key => {
        if (!indices.has(key)) indices.set(key, indices.size);
        return indices.get(key)!;
      });
      if (refined.every((c,i) => colors[i] === c)) break;
      colors = refined;
    }
    for (const atom of g.atoms) {
      if (!/^\[\d*C@/.test(atom.label) || atom.neighbors.length !== 4) continue;
      const distinct = new Set(atom.neighbors.map(j => j === -1 || elements[j] === "H" ? -1 : colors[j]));
      if (distinct.size === 4) return edit(g, atom.position, atom.label.replace(/@@?/, m => m === "@" ? "@@" : "@"));
    }
  }
  // Isolated, acyclic R-CH=CH-R with one marked single bond at each end.
  for (const e of g.edges) {
    if (e.mark !== "=" || ![e.a,e.b].every(v => g.atoms[v]!.label === "C" && adjacent(g,v).length === 2)) continue;
    const sides = [e.a,e.b].map(v => adjacent(g,v).find(b => b !== e)!);
    if (!sides.every(b => b.mark === "/" || b.mark === "\\")) continue;
    if (sides.some(b => adjacent(g, [b.a,b.b].find(v => v !== e.a && v !== e.b)!).some(c => c.mark === "="))) continue;
    const seen = new Set([e.a]);
    for (const i of seen) for (const b of adjacent(g,i)) if (b !== e) seen.add(other(b,i));
    if (!seen.has(e.b)) return edit(g, sides[0]!.position, reverse(sides[0]!.mark));
  }
}

export function variants(text: string, cid: string) {
  const g = parse(text);
  const arms = new Map<string,string>();
  for (const k of ["walk1","walk2"]) arms.set(k, walk(g, cid + "/" + k));
  const phenyl = aromatic(g);
  if (phenyl) arms.set("aromatic", phenyl);
  const flipped = stereo(g);
  if (flipped) arms.set("stereo", flipped);
  const hydrogens = (n: number) => n === 0 ? "" : n === 1 ? "H" : "H" + n;
  for (const symbol of ["N","O","C"]) for (const [i, atom] of g.atoms.entries()) {
    if (atom.label !== symbol) continue;
    const valence = adjacent(g,i).reduce((n, e) => n + weight(e), 0);
    const h = (symbol === "C" ? 4 : symbol === "N" ? 3 : 2) - valence;
    if (h < 0) continue;
    if (symbol === "C") {
      if (h && !arms.has("hydrogen")) arms.set("hydrogen", edit(g, atom.position, "[C" + hydrogens(h) + "]"));
      if (!arms.has("isotope")) arms.set("isotope", edit(g, atom.position, "[13C" + hydrogens(h) + "]"));
    }
    if (!arms.has("charge") && (symbol !== "C" || h)) {
      const label = symbol === "C" ? "[C" + hydrogens(h-1) + "-]" : "[" + symbol + hydrogens(h+1) + "+]";
      arms.set("charge", edit(g, atom.position, label));
    }
  }
  if (!arms.has("isotope")) {
    const mass = new Map([["C",13], ["Cl",37], ["H",2], ["N",15], ["O",18], ["Na",23]]);
    for (const a of g.atoms) {
      const m = a.label.match(/^\[(\d*)([A-Z][a-z]?)/);
      if (!m || !mass.has(m[2]!)) continue;
      arms.set("isotope", edit(g, a.position, a.label.replace(/^\[\d*/, m[1] ? "[" : "[" + mass.get(m[2]!))));
      break;
    }
  }
  return arms;
}
