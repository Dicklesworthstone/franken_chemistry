import { expect, test } from "bun:test";
import { sites } from "./sites";

function accepted(input: string) {
  const result = sites(input);
  if ("refusal" in result) throw Error(result.reason);
  expect(result.admitted).toBe(false);
  expect(result.grants).toEqual([]);
  return result;
}

test("equivalent spellings identify the same two placements in canonical order", () => {
  for (const [a, b] of [
    ["COC(=O)COC(C)=O", "CC(=O)OCC(=O)OC"],
    ["CC(=O)COC=O", "O=COCC(C)=O"],
    ["CC(=O)C=O", "O=CC(=O)C"],
  ] as const) expect(accepted(a)).toEqual(accepted(b));
});

test("matches both original Rust tracer identities, without assuming their input indices", () => {
  const { parent, candidates } = accepted("COC(=O)COC(C)=O");
  expect(parent.molecule_id).toEqual("fchem:molecule:3500d83ec456c4c752468e32cb2055006ebb68f686ceaabb483119b9afb10c06");
  expect(candidates.map(c => c.graph.molecule_id)).toEqual([
    "fchem:molecule:fd712989ef6c06fe31448b75f9350d6ba6f169a6436a4abe8a15a0d3e6818b5e",
    "fchem:molecule:7fff13a0ecbde827bfffa51c36dcf9bf8e50ff37876c34475d414e7fdbbd68f2",
  ]);
});

test("the saved inconclusive screen still describes both live Rust graph choices", async () => {
  const saved = await Bun.file(new URL("./formate-screen.json", import.meta.url)).json();
  const { parent, candidates } = accepted(saved.input);
  expect(parent.molecule_id).toBe(saved.parent_id);
  expect(candidates).toHaveLength(saved.candidates.length);
  for (const [i, { index, graph }] of candidates.entries()) {
    expect(saved.candidates[i]).toMatchObject({ index, molecule_id: graph.molecule_id, canonical: graph.canonical });
  }
});

test("an aldehyde keeps its hydrogen when labeled", () => {
  const { candidates, parent } = accepted("CC(=O)C=O");
  expect(candidates.map(c => c.graph.atoms[c.index]?.h).sort()).toEqual([0, 1]);
  for (const { graph, index } of candidates) {
    expect(graph.atoms).toEqual(parent.atoms.map((a, i) => i === index ? { ...a, iso: 13 } : a));
    expect(graph.bonds).toEqual(parent.bonds);
  }
});

test("a graph automorphism cannot generate competing identities", () => {
  for (const input of ["O=CC=O", "CC(=O)C(=O)C"]) expect(sites(input)).toMatchObject({
    admitted: false, grants: [], reason: expect.stringContaining("Symmetry"),
  });
});

test("syntax, inventory, topology and size limits refuse before the solver", () => {
  for (const input of ["", "O=C=O", "CC=O", "C(C", "O=C(C=O)C=O", "O=CC=C(C)C=O",
    "O=COOC=O", "O=CC1CCC(=O)C1", "O=CC(=O)[O-]", "[13CH](=O)C(C)=O", "O=CC.CC=O",
    "O=CCCCCCCCCCCC=O", "O=CCCCCCC=O", "C".repeat(97)]) {
    const result = sites(input);
    expect(result).toMatchObject({ admitted: false, grants: [], refusal: expect.stringMatching(/^FCHEM-/) });
    expect(result).not.toHaveProperty("candidates");
  }
});
