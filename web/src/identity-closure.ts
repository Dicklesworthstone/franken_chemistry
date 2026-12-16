import type { Engine } from "./figures/engine";

/** The exposed FW-65 originals had distinct keys and distinct IDs. A CID can
 * have two walks. Reduced inputs can coincide and do not belong in this check. */
export function checkOriginalIdentities(rows: readonly { cid: string; id: string }[], expected: number) {
  const byCid = new Map<string, string>();
  const byId = new Map<string, string>();
  for (const { cid, id } of rows) {
    if (byCid.has(cid) && byCid.get(cid) !== id) throw Error("Inconsistent source identity for CID " + cid);
    if (byId.has(id) && byId.get(id) !== cid) throw Error("Merged source identities for CIDs " + byId.get(id) + " and " + cid);
    byCid.set(cid, id);
    byId.set(id, cid);
  }
  if (byCid.size !== expected) throw Error("Missing or unexpected source identities: " + byCid.size + "/" + expected);
  return byCid.size;
}

/** FW-65. Exercise the actual candidate bytes, independent of the exposed hunt.
 * A shared refusal, absent IDs or two collapsed configurations cannot pass. */
export function checkRingDirections(engine: Pick<Engine, "smiles">) {
  const parsed = (text: string) => {
    const { status, json: { molecule_id, canonical, reason } } = engine.smiles(text);
    if (status !== 0 || typeof molecule_id !== "string" || !/^fchem:molecule:[a-f0-9]{64}$/.test(molecule_id)
      || typeof canonical !== "string" || !canonical) {
      throw Error("Missing identity for " + text + " (" + reason + ")");
    }
    return { molecule_id, canonical };
  };
  const distinct = new Set<string>();
  const agree = (reference: string, ...variants: string[]) => {
    const expected = parsed(reference);
    if (distinct.has(expected.molecule_id)) throw Error("Collapsed stereo or skeleton for " + reference);
    distinct.add(expected.molecule_id);
    for (const text of [...variants, expected.canonical]) {
      const actual = parsed(text);
      if (actual.molecule_id !== expected.molecule_id || actual.canonical !== expected.canonical) {
        throw Error("Inconsistent stereo for " + text + " relative to " + reference);
      }
    }
  };
  for (const [reference, ...variants] of [
    ["F/C=C/F", "F/1.C1=C/F", "F1.C\\1=C/F", "F/1.C\\1=C/F"],
    ["F/C=C\\F", "F\\1.C/1=C/F", "F%23.C/%23=C/F"],
    ["FC=CF", "F/1.C1=CF"],
    ["C1CC/C=C\\CCC1", "C/1=C/CCCCCC1", "C1=C/CCCCCC\\1"],
    ["C1CC/C=C/CCC1", "C\\1=C/CCCCCC1", "C1=C/CCCCCC/1"],
    ["C1CCC=CCCC1", "C/1=CCCCCCC1"],
    ["C1=CCCCCC1", "C/1=C/CCCCC1"],
  ] as const) {
    agree(reference, ...variants);
  }
  // Three conjugated double bonds with different ends give eight distinct configurations.
  for (let bits = 0; bits < 8; bits++) {
    const mark = (mask: number) => bits & mask ? "\\" : "/";
    agree("F/C=C" + mark(1) + "C=C" + mark(2) + "C=C" + mark(4) + "Cl",
      "Cl" + mark(4) + "C=C" + mark(2) + "C=C" + mark(1) + "C=C/F");
  }
  for (const input of ["F/1.C/1=C/F", "F\\1.C\\1=C/F", "F/1.C1(\\Cl)=C/F"]) {
    const answer = engine.smiles(input);
    if (answer.status !== 2 || answer.json.code !== "FCHEM-IO-SMILES-STEREO-AMBIG") {
      throw Error("Missing directional conflict for " + input);
    }
  }
}
