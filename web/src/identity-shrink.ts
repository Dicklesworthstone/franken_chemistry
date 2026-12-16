/** FW-65.04. Reduce an actual failed spelling, without asking the identity
 * implementation to canonicalize the witness before trying a move. */
type Move = "component" | "branch" | "ring" | "atom" | "bond" | "order";
type Edit = { move: Move; text: string };

const atom = /^(?:\[[^\]]+\]|Br|Cl|[BCNOPSFIbcnops*])$/;
const bond = /^[-=#$:/\\]$/;
const ring = /^(?:%\d\d|\d)$/;
const tokens = (s: string) => s.match(/\[[^\]]+\]|Br|Cl|%\d\d|./gs) ?? [];

/** These are lexical edits. The caller reruns its entire experiment, including
 * parsing, applicability checks and both identity calls, on the edited input. */
export function* reductions(text: string): Generator<Edit> {
  const parts = tokens(text);
  const opens: number[] = [];
  const labels = new Map<number, number>();
  const rings = new Map<number, number>();
  const spans: [number, number, Move][] = [];
  let start = 0;
  for (const [i, token] of parts.entries()) {
    if (token === "(") opens.push(i);
    if (token === ")" && opens.length) spans.push([opens.pop()!, i, "branch"]);
    if (token === "." && !opens.length) {
      spans.push([start, i, "component"]);
      start = i + 1;
    }
    if (ring.test(token)) {
      const label = Number(token.replace("%", ""));
      const left = labels.get(label);
      if (left === undefined) labels.set(label, i);
      else {
        rings.set(left, i);
        rings.set(i, left);
        labels.delete(label); // A later pair may reuse this label.
      }
    }
  }
  if (start) spans.push([start - 1, parts.length - 1, "component"]);
  spans.sort((a, b) => (b[1] - b[0]) - (a[1] - a[0]));
  const seen = new Set([text, ""]);
  function* edit(move: Move, first: number, last: number, replacement = ""): Generator<Edit> {
    const removed = new Set<number>();
    for (let i = first; i <= last; i++) {
      removed.add(i);
      const paired = rings.get(i);
      if (paired !== undefined) {
        removed.add(paired);
        if (bond.test(parts[paired - 1] ?? "")) removed.add(paired - 1);
        if (bond.test(parts[i - 1] ?? "")) removed.add(i - 1);
      }
    }
    const candidate = parts.map((p, i) => i === first ? replacement : removed.has(i) ? "" : p).join("");
    if (!seen.has(candidate)) {
      seen.add(candidate);
      yield { move, text: candidate };
    }
  }
  for (const [i, j, move] of spans) yield* edit(move, i, j);
  for (const [i, j] of rings) if (i < j) yield* edit("ring", i, i);
  for (const [i, part] of parts.entries()) {
    if (atom.test(part)) {
      let last = i;
      while (rings.has(last + 1)) last++;
      const before = parts[i - 1] ?? "";
      yield* edit("atom", bond.test(before) ? i - 1 : i, last);
      // Cut an implicit edge as well as explicit bond symbols below.
      if (atom.test(before) || ring.test(before) || before === ")") yield* edit("bond", i, i, "." + part);
    } else if (bond.test(part) && !ring.test(parts[i + 1] ?? "")) {
      yield* edit("bond", i, i, ".");
      yield* edit("order", i, i);
    }
  }
}

/** Return a fixed point only after all single moves have failed. The predicate
 * returns a stable failure class, never a boolean shared by unrelated errors. */
export function shrinkIdentity(source: string, probe: (s: string) => string | null, budget = 2048) {
  if (!Number.isSafeInteger(budget) || budget < 1) throw Error("invalid reproduction budget");
  const failure = probe(source);
  if (!failure) throw Error("initial failure did not reproduce");
  let text = source;
  let attempts = 0;
  const moves: Move[] = [];
  const finish = (minimal: boolean) => {
    if (probe(text) !== failure) throw Error("final failure did not reproduce");
    return { text, failure, attempts, moves, minimal };
  };
  search: for (;;) {
    for (const next of reductions(text)) {
      if (attempts >= budget) return finish(false);
      attempts++;
      if (probe(next.text) !== failure) continue;
      text = next.text;
      moves.push(next.move);
      continue search;
    }
    return finish(true);
  }
}
