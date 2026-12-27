import { expect, test } from "bun:test";
import { rustAtBuild } from "../facts";
import { detect, formulaReading, hintHtml, reactionTerms, species } from "./console-kind";
import { chargeRange } from "./charge-choice";
import { ask, PRESETS, timing } from "./console-view";
import { benchArgs, moleculeCard } from "./shared";

test("the console reads each input as SMILES, a formula or a reaction", () => {
  const cases: [input: string, kind: string][] = [
    ["", "empty"],
    ["   ", "empty"],
    // SMILES: bond marks, aromatic atoms, bracket atoms, paired ring numbers, bare organic chains.
    ["CC(=O)Oc1ccccc1C(=O)O", "smiles"],
    ["O=C=NCCCCCCN=C=O", "smiles"],
    ["O=C=O", "smiles"],
    ["C#N", "smiles"],
    ["c1ccccc1", "smiles"],
    ["Cn1cnc2c1c(=O)n(C)c(=O)n2C", "smiles"],
    ["CSc1ccccc1", "smiles"],
    ["C[C@@H](C(=O)O)N", "smiles"],
    ["[NH4+]", "smiles"],
    ["[Na+].[Cl-]", "smiles"],
    ["C1CC1", "smiles"],
    ["OCCO", "smiles"],
    ["CCO", "smiles"],
    ["CC(=O)Oc1ccccc1C(=O)O!", "smiles"],
    ["aspirin", "smiles"],
    // Formulas: hydrates, H outside brackets, isotope labels, charges, metals, lone counts.
    ["CuSO4·5H2O", "formula"],
    ["CuSO4.5H2O", "formula"],
    ["C9H8O4", "formula"],
    ["H2O", "formula"],
    ["[2]H2O", "formula"],
    ["SO4-2", "formula"],
    ["MnO4-", "formula"],
    ["Fe+2", "formula"],
    ["NaCl", "formula"],
    ["Al2(SO4)3", "formula"],
    ["CO2", "formula"],
    ["CCl4", "formula"],
    ["N2", "formula"],
    ["Xx2O", "formula"],
    // Reactions: an arrow, or an "=" with a space beside it or a "+" outside brackets.
    ["C8H18 + O2 -> CO2 + H2O", "reaction"],
    ["C6H12O6 = C2H5OH + CO2", "reaction"],
    ["H2+O2=H2O", "reaction"],
    ["H2 + O2 → H2O", "reaction"],
    ["N2 + 3H2 <=> NH3", "reaction"],
    ["C8H18 + O2 ->", "reaction"],
  ];
  for (const [input, kind] of cases) expect([input, detect(input).kind]).toEqual([input, kind]);
});

test("paired subscripts in formulas retain their atoms and exact mass bounds", () => {
  const e = rustAtBuild();
  // Sum the CIAAW 2024 endpoints with the stated counts, then multiply by the endpoints of M_u (k = 5).
  for (const [input, lo, hi] of [
    ["C6F6", "186048018848975990529/1000000000000000000", "465150048714390123513/2500000000000000000"],
    ["C6Cl6", "711833999644083/2500000000000", "3560145009256377/12500000000000"],
    ["C2N2", "5203205997398397/100000000000000", "406545001057017/7812500000000"],
    ["S2Cl2", "27001999986499/200000000000", "337665000877929/2500000000000"],
    ["S4N4", "9213085995393457/50000000000000", "2880205007488533/15625000000000"],
    ["C2NO2", "14004737992997631/200000000000000", "17507505045519513/250000000000000"],
    ["C2SO2", "8807625995596187/100000000000000", "22024685057264181/250000000000000"],
    ["C3NO3", "612701999693649/6250000000000", "49020695127453807/500000000000000"],
  ] as const) {
    expect(detect(input).kind, input).toBe("formula");
    const answer = ask(e, input);
    expect(answer, input).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(answer.json).toEqual(e.formula([input]).json);
    expect(answer.html).toContain(`<code>${lo}</code> <span class="cx-to">to</span> <code>${hi}</code>`);
    expect(answer.html).not.toContain("MoleculeId");
  }
  for (const text of ["C2F2Cl2Br2", "C10F10", "C11Cl11", "C2C2", "N2CS2", "C4NO4"])
    expect(detect(text).kind, text).toBe("formula");
});

test("parenthesized formula group counts reach fc_formula instead of refusing as SMILES", () => {
  const e = rustAtBuild();
  for (const [input, canonical] of [
    ["(NO2)2", "N2O4"],
    ["N(CF3)3", "C3NF9"],
    ["P(CF3)3", "C3F9P"],
    ["B(CF3)3", "BC3F9"],
    ["C(NO2)2", "CN2O4"],
    ["C(OCF3)3", "C4O3F9"],
    ["P(OCF3)3", "C3O3F9P"],
    ["C(CF2)2", "C3F4"],
    ["O(CF2)2", "C2OF4"],
    ["(CF3)3N", "C3NF9"],
    ["(CN)11", "C11N11"],
    ["((CF2)2N2)2", "C4N4F8"],
  ] as const) {
    expect(detect(input).kind, input).toBe("formula");
    const answer = ask(e, input);
    expect(answer, input).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(answer.json).toEqual(e.formula([input]).json);
    expect(answer.json?.canonical).toBe(canonical);
    expect(answer.html).not.toContain("MoleculeId");
  }
  // Invalid SMILES with )1 or SMILES-only marks still route to fc_smiles and refuse cleanly.
  for (const badSmiles of ["C(C)1CCC1", "C1CC(C)1", "C(C1)1", "C(=O)2", "c1ccc(O)2"]) {
    expect(detect(badSmiles).kind, badSmiles).toBe("smiles");
    expect(ask(e, badSmiles)).toMatchObject({ kind: "smiles", ok: false });
  }
});

test("coordination complexes and complex salts reach fc_formula while SMILES bracket atoms stay SMILES", () => {
  const e = rustAtBuild();
  for (const [input, canonical] of [
    ["K4[Fe(CN)6]", "C6N6K4Fe"],
    ["K3[Fe(CN)6]", "C6N6K3Fe"],
    ["Ca3[Fe(CN)6]2", "C12N12Ca3Fe2"],
    ["[Fe(CO)5]", "C5O5Fe"],
    ["[Ni(CO)4]", "C4O4Ni"],
    ["[Cr(CO)6]", "C6O6Cr"],
    ["[Pt(NH3)2Cl2]", "H6N2Cl2Pt"],
    ["[Co(NH3)6]Cl3", "H18N6Cl3Co"],
    ["[Cu(NH3)4]SO4", "H12N4O4SCu"],
    ["[Cr(H2O)6]Cl3", "H12O6Cl3Cr"],
    ["Na2[Fe(CN)5NO]", "C5N6ONa2Fe"],
    ["Na[BH4]", "H4BNa"],
    ["Li[AlH4]", "H4LiAl"],
    ["K[PF6]", "F6PK"],
    ["Na[BF4]", "BF4Na"],
    ["Na2[PtCl6]", "Na2Cl6Pt"],
    ["K2[PtCl4]", "Cl4K2Pt"],
    ["K[Au(CN)2]", "C2N2KAu"],
    ["[PtCl4]", "Cl4Pt"],
    ["[SF6]", "F6S"],
    ["Ag[NH3]2Cl", "H6N2ClAg"],
    ["Na3[AlF6]", "F6Na3Al"],
    ["K2[Cr2O7]", "O7K2Cr2"],
    ["K4[[56]Fe(CN)6]", "C6N6K4[56]Fe"],
    ["[[56]Fe(CO)5]", "C5O5[56]Fe"],
  ] as const) {
    expect(detect(input).kind, input).toBe("formula");
    const answer = ask(e, input);
    expect(answer, input).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(answer.json).toEqual(e.formula([input]).json);
    expect(answer.json?.canonical).toBe(canonical);
    expect(answer.html).not.toContain("MoleculeId");
  }
  // Valid SMILES bracket atoms remain SMILES and return MoleculeIds.
  for (const smiles of [
    "[NH4+]", "[BH4-]", "[Fe+2]", "[Na+].[Cl-]", "[2H]O[2H]", "[13CH3]C",
    "C[C@@H](O)C(=O)O", "CC(=O)O[Na]", "C1CC[NH]1", "C1CC[CH2]-1", "[CH3][CH3]", "[H][H]",
  ]) {
    expect(detect(smiles).kind, smiles).toBe("smiles");
    const answer = ask(e, smiles);
    expect(answer, smiles).toMatchObject({ kind: "smiles", ok: true, calls: 1 });
    expect(answer.json).toEqual(e.smiles(smiles).json);
  }
  // Invalid SMILES with bracket atoms or SMILES-only marks stay SMILES and refuse cleanly.
  for (const badSmiles of [
    "[C@X]", "[c1ccccc1]", "[13CH4X]", "CC(=O)O[Fe(CN)6]", "c1ccc([Fe(CN)6])cc1",
    "K4[Fe+2]", "C1CC[NH]2", "C2O[NH]", "[HH]",
  ]) {
    expect(detect(badSmiles).kind, badSmiles).toBe("smiles");
    expect(ask(e, badSmiles)).toMatchObject({ kind: "smiles", ok: false });
  }
});

test("only a plus outside brackets turns an unspaced equals sign into a reaction", () => {
  for (const text of ["[NH3+]C=C", "[Na+].[O-]C(=O)C", "[NH3+]CC(=O)[O-]"])
    expect(detect(text).kind, text).toBe("smiles");
  for (const text of ["H2+O2=H2O", "Fe+2+Ce+4=Fe+3+Ce+3", "CO = CO"])
    expect(detect(text).kind, text).toBe("reaction");
  // Include a partial paste and a nested bracket. Neither '+' separates two species.
  expect(detect("[".repeat(16000) + "NH4+=").kind).not.toBe("reaction");
  expect(detect("[[NH4]+]C=C").kind).not.toBe("reaction");
});

test("paired subscripts still allow explicit SMILES and ordinary ring labels", () => {
  const e = rustAtBuild();
  for (const input of ["C1CC1", "C1CO1", "C1CN1", "C1NO1", "C1=CC=CC=C1", "C12CCC(CC1)CC2",
    "C0NO0", "C2CC2", "C2CC2C2CC2", "C2(CCC2)O", "C2-NO2", "C2N-O2", "OCCO", "CCO"]) {
    expect(detect(input).kind, input).toBe("smiles");
    const answer = ask(e, input);
    expect(answer, input).toMatchObject({ kind: "smiles", ok: true, calls: 1 });
    expect(answer.json).toEqual(e.smiles(input).json);
  }
  expect(hintHtml(detect("C2NO2"))).toContain("C2-NO2");
  expect(ask(e, "C2-NO2").json?.molecule_id).toBe(ask(e, "C1NO1").json?.molecule_id);
});

test("a bracketed ammonium salt keeps the hydrogen count from its formula", () => {
  const e = rustAtBuild();
  for (const suffix of ["Cl", "NO3", "2SO4", "2CO3", "CN", "SCN"]) {
    const salt = "[NH4]" + suffix;
    const result = ask(e, salt);
    expect(result, salt).toMatchObject({ kind: "formula", ok: true });
    expect(result.json, salt).toEqual(e.formula(["(NH4)" + suffix]).json);
  }
  for (const [input, reference] of [
    ["([NH4])2SO4", "(NH4)2SO4"], ["([PH4])2SO4", "(PH4)2SO4"], ["B([OH])3", "B(OH)3"], ["C([OH])4", "C(OH)4"],
    ["[Co[NH3]6]", "[Co(NH3)6]"], ["[Pt[NH3]2Cl2]", "[Pt(NH3)2Cl2]"], ["[Fe[OH]3]", "Fe(OH)3"],
    ["[C[OH]4]", "C(OH)4"], ["[[NH4]Cl]", "(NH4)Cl"],
    ["C12NO12", "C12NO12"], ["C10NO10", "C10NO10"], ["C12SO12", "C12SO12"], ["C12FO12", "C12FO12"],
  ] as const) {
    const result = ask(e, input);
    expect(result, input).toMatchObject({ kind: "formula", ok: true });
    expect(result.json, input).toEqual(e.formula([reference]).json);
    expect(result.html, input).not.toContain("MoleculeId");
  }
  for (const molecule of ["[NH4+]", "[PH4+]", "[NH4+].[Cl-]", "[NH2]C", "[PH2]C", "[15NH2]C", "[NH4]-Cl", "[PH4]-I",
    "C1CC1[PH4]", "C1CC1[NH4]", "[NH4]C1CC1", "C(C)[PH4]", "CC[PH4]", "F[PH4]", "[NH4][CH3]",
    "C12CC1C2", "C1CC2C1CC2", "C1CC12CC2", "[[13CH4]]", "[[c1ccccc1]]", "[C[NH3]c]", "[NH4]", "[PH4]"]) {
    expect(detect(molecule).kind, molecule).toBe("smiles");
  }
});

test("phosphonium counts and bonded atoms keep their different hydrogen inventories", () => {
  const e = rustAtBuild();
  for (const suffix of ["NO3", "2SO4", "2CO3", "3PO4"]) {
    const salt = "[PH4]" + suffix;
    const answer = ask(e, salt);
    expect(answer, salt).toMatchObject({ kind: "formula", ok: true });
    expect(answer.json, salt).toEqual(e.formula(["(PH4)" + suffix]).json);
  }
  const chain = ask(e, "[PH4]CN");
  expect(chain).toMatchObject({ kind: "smiles", ok: true, json: { formula: "H8CNP" } });
  expect(hintHtml(detect("[PH4]CN"))).toContain("(PH4)");
  expect(ask(e, "(PH4)CN")).toMatchObject({ kind: "formula", ok: true, json: { canonical: "H4CNP" } });
  for (const s of ["[PH4]C1CC1", "[PH4+].[I-]", "[PH4]-I", "[PH4][CH3]"]) {
    const answer = ask(e, s);
    expect(answer, s).toMatchObject({ kind: "smiles", ok: true });
    expect(answer.json, s).toEqual(e.smiles(s).json);
    expect(hintHtml(detect(s)), s).not.toContain("(PH4)");
  }
});

test("ring-closing single bonds stay neutral SMILES rings with a visible ion choice, while real anions stay formulas", () => {
  const e = rustAtBuild();
  // Ambiguous single-bond ring closures: both a neutral SMILES ring and a charged formula parse in Rust.
  // Route to the neutral ring graph and name the exact unambiguous ion formula spelling in the visible hint.
  for (const [input, referenceRing, smilesFormula, ionCanonical, ionCharge] of [
    ["C1CC-1", "C1CC1", "H6C3", "C3-", "-1"],
    ["C2CCC-2", "C1CCC1", "H8C4", "C5-2", "-2"],
    ["[CH2]1[CH2][CH2]-1", "C1CC1", "H6C3", "H6C3-", "-1"],
    ["C1CC[CH2]-1", "C1CCC1", "H8C4", "H2C4-", "-1"],
    ["C1C[CH2]-1", "C1CC1", "H6C3", "H2C3-", "-1"],
    ["C1CO-1", "C1CO1", "H4C2O", "C2O-", "-1"],
    ["C1CC(O)C-1", "C1CC(O)C1", "H8C4O", "C4O-", "-1"],
    ["C2NO-2", "C1NO1", "H3CNO", "C2NO-2", "-2"],
    ["C1CC2CC1-2", "C1CC2CC12", "H8C5", "C6-2", "-2"],
    ["C2CC3CC2-3", "C1CC2CC12", "H8C5", "C9-3", "-3"],
    ["C1CC2CC-12", "C1CC2CC12", "H8C5", "C6-12", "-12"],
    ["C1CC2C[CH]-12", "C1CC2CC12", "H8C5", "HC6-12", "-12"],
    ["C1C2C3CCC-123", "C1C2C3CCC123", "H8C6", "C9-123", "-123"],
  ] as const) {
    const ionSpelling = `(${input.slice(0, -ionCharge.length)})${ionCharge}`;
    const detected = detect(input);
    expect(detected.kind, input).toBe("smiles");
    expect(detected.note, input).toContain(ionSpelling);
    expect(hintHtml(detected), input).toContain(`For the ion formula, write ${ionSpelling}.`);

    // Real engine verification of the neutral SMILES ring interpretation.
    const graph = ask(e, input);
    const ref = e.smiles(referenceRing).json;
    expect(graph, input).toMatchObject({ kind: "smiles", ok: true, calls: 1 });
    expect(graph.offer, input).toBeUndefined();
    expect(graph.json, input).toEqual(e.smiles(input).json);
    expect(graph.json?.molecule_id, input).toBe(ref.molecule_id);
    expect(graph.json?.formula, input).toBe(smilesFormula);
    expect(graph.html, input).toContain("MoleculeId");
    expect(graph.html, input).toContain("Molar mass");

    // Real engine verification of the forced explicit ion-formula interpretation.
    expect(detect(ionSpelling).kind, ionSpelling).toBe("formula");
    expect(detect(ionSpelling).note, ionSpelling).toBeUndefined();
    const ion = ask(e, ionSpelling);
    expect(ion, ionSpelling).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(ion.json, ionSpelling).toEqual(e.formula([input]).json);
    expect(ion.json?.canonical, ionSpelling).toBe(ionCanonical);
    expect(ion.json?.charge, ionSpelling).toBe(ionCharge);
    expect(ion.html, ionSpelling).not.toContain("MoleculeId");
  }

  // Pasted anion whose plain spelling overlaps a ring-closing single bond still offers the unambiguous formula.
  expect(ask(e, "C₁CC₂CC¹²⁻").offer).toBe("(C1CC2CC)-12");
  expect(detect("C1CcC-1").note).toBeUndefined();
  const pastedC2NO = ask(e, "C₂NO²⁻");
  expect(pastedC2NO).toMatchObject({ kind: "formula", ok: false, offer: "(C2NO)-2" });
  expect(ask(e, pastedC2NO.offer!).json?.canonical).toBe("C2NO-2");

  // Unambiguous SMILES rings with explicit closing bonds (double bonds, ring 0, isotopes, bracketed ions): no ion note.
  for (const [input, referenceRing, smilesFormula] of [
    ["C1=CC=CC=C-1", "c1ccccc1", "H6C6"],
    ["C1=CC-1", "C1=CC1", "H4C3"],
    ["C1CC=1", "C1=CC1", "H4C3"],
    ["O=C1CCC-1", "O=C1CCC1", "H6C4O"],
    ["C0CC-0", "C1CC1", "H6C3"],
    ["[13CH2]1[13CH2][13CH2]-1", "[13CH2]1[13CH2][13CH2]1", "H6[13]C3"],
    ["[NH2+]1CCC-1", "[NH2+]1CCC1", "H8C3N+"],
    ["C%01CC-1", "C1CC1", "H6C3"],
    ["C%10CC%10C1CC-1", "C1CC1C2CC2", "H10C6"],
    ["C%11CC%11C2CC-2", "C1CC1C2CC2", "H10C6"],
    ["C1CC%10CCC%10-1", "C1CC2CCC21", "H10C6"],
    ["C1CC2CC-1-2", "C1CC2CC12", "H8C5"],
  ] as const) {
    const detected = detect(input);
    expect(detected.kind, input).toBe("smiles");
    expect(detected.note, input).toBeUndefined();
    const graph = ask(e, input);
    expect(graph, input).toMatchObject({ kind: "smiles", ok: true, calls: 1 });
    expect(graph.json, input).toEqual(e.smiles(input).json);
    expect(graph.json?.molecule_id, input).toBe(e.smiles(referenceRing).json.molecule_id);
    expect(graph.json?.formula, input).toBe(smilesFormula);
  }

  // Duplicate 2-atom bracket ring stays refused in SMILES rather than becoming an anion.
  expect(detect("[CH2]1[CH2]-1").kind).toBe("smiles");
  expect(ask(e, "[CH2]1[CH2]-1")).toMatchObject({ kind: "smiles", ok: false });

  // Honest controls: genuine anions, explicit charged formulas and charged coordination complexes remain formulas.
  for (const [input, canonical, charge] of [
    ["C3-", "C3-", "-1"],
    ["C5-2", "C5-2", "-2"],
    ["C2-2", "C2-2", "-2"],
    ["O2-2", "O2-2", "-2"],
    ["S2-2", "S2-2", "-2"],
    ["C2O-2", "C2O-2", "-2"],
    ["C2O4-2", "C2O4-2", "-2"],
    ["O3SCF2SO3-2", "CO6F2S2-2", "-2"],
    ["O3SCF2CF2CF2SO3-2", "C3O6F6S2-2", "-2"],
    ["O3SC2SO3-2", "C2O6S2-2", "-2"],
    ["S2O3-2", "O3S2-2", "-2"],
    ["C12CC1-2", "C14-2", "-2"],
    ["C1CC2CO1-2", "C5O-2", "-2"],
    ["C12CC-12", "C14-12", "-12"],
    ["C1CC2CC-11", "C6-11", "-11"],
    ["C1CC2CO-12", "C5O-12", "-12"],
    ["N2O2-2", "N2O2-2", "-2"],
    ["C4O4-2", "C4O4-2", "-2"],
    ["SO4-2", "O4S-2", "-2"],
    ["CO3-2", "CO3-2", "-2"],
    ["PO4-3", "O4P-3", "-3"],
    ["MnO4-", "O4Mn-", "-1"],
    ["CN-", "CN-", "-1"],
    ["C1CC-", "C3-", "-1"],
    ["C1CC-2", "C3-2", "-2"],
    ["C1CC1-2", "C3-2", "-2"],
    ["C1(CC)C-1", "C4-", "-1"],
    ["(C1CC)-1", "C3-", "-1"],
    ["(C2CCC)-2", "C5-2", "-2"],
    ["[Cu(NH3)4]+2", "H12N4Cu+2", "2"],
    ["[Fe(CN)6]-3", "C6N6Fe-3", "-3"],
    ["[Fe(CN)6]-4", "C6N6Fe-4", "-4"],
    ["[[56]Fe(CN)6]-4", "C6N6[56]Fe-4", "-4"],
    ["[Co(NH3)6]+3", "H18N6Co+3", "3"],
    ["[CoCl4]-2", "Cl4Co-2", "-2"],
    ["[Fe][Co]+2", "FeCo+2", "2"],
    ["[Fe][Co]-2", "FeCo-2", "-2"],
    ["[Co][NH3]+3", "H3NCo+3", "3"],
    ["[CH3][NH3]+", "H6CN+", "1"],
    ["[CH3][O]-", "H3CO-", "-1"],
    ["C[BH4]-", "H4BC-", "-1"],
    ["[PtCl4]-2", "Cl4Pt-2", "-2"],
    ["[BH4]-", "H4B-", "-1"],
  ] as const) {
    const detected = detect(input);
    expect(detected.kind, input).toBe("formula");
    expect(detected.note, input).toBeUndefined();
    const answer = ask(e, input);
    expect(answer, input).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(answer.json, input).toEqual(e.formula([input]).json);
    expect(answer.json?.canonical, input).toBe(canonical);
    expect(answer.json?.charge, input).toBe(charge);
    expect(answer.html, input).not.toContain("MoleculeId");
  }
});

test("a pasted formula stays refused and offers the same chemistry in plain characters", () => {
  const e = rustAtBuild();
  for (const [typed, plain] of [
    ["H₂O", "H2O"], ["C₆H₁₂O₆", "C6H12O6"], ["Al₂(SO₄)₃", "Al2(SO4)3"], ["C16H34\u200b", "C16H34"],
    ["CuSO₄·5H₂O", "CuSO4·5H2O"], ["CuSO₄ · 5 H₂O", "CuSO4·5H2O"], ["CuSO4•5H2O", "CuSO4·5H2O"], ["CuSO4⋅5H2O", "CuSO4·5H2O"],
    ["CuSO4*5H2O", "CuSO4·5H2O"], ["CuSO4.5H2O", "CuSO4·5H2O"], ["CuSO4 5H2O", "CuSO4·5H2O"], ["LiOH.H2O", "LiOH·H2O"],
    ["Fe³⁺", "Fe+3"], ["Fe⁺²", "Fe+2"], ["Na⁺", "Na+"], ["NH₄⁺", "NH4+"], ["Ca++", "Ca+2"], ["Ca⁺⁺", "Ca+2"], ["[Fe(CN)₆]³⁻", "[Fe(CN)6]-3"],
    ["NH₄⁺·Cl⁻", "NH4+·Cl-"], ["Fe²⁺·6H₂O", "Fe+2·6H2O"],
    ...["SO₄²⁻", "SO₄⁻²", "SO₄⁻⁻", "SO₄²−", "SO₄2-", "SO4^2-", "SO4^-2", "SO4 2-", "SO4--", "SO_4^{2-}", "SO_4^{-2}"].map(s => [s, "SO4-2"]),
    ["Fe^{+2}", "Fe+2"], ["Fe^+2", "Fe+2"], ["Fe⁺² + Ce⁺⁴ → Fe⁺³ + Ce⁺³", "Fe+2 + Ce+4 → Fe+3 + Ce+3"],
    ["Cu^+2+Zn->Cu+Zn^+2", "Cu+2+Zn->Cu+Zn+2"], ["C2NO^{-2}", "(C2NO)-2"], ["C2NO⁻²", "(C2NO)-2"],
    ["H2O(l)", "H2O"], ["NaCl(aq)", "NaCl"], ["²H₂O", "[2]H2O"], ["H₂¹⁸O", "H2[18]O"],
    ["H₂ + O₂ → H₂O", "H2 + O2 → H2O"], ["Cu²⁺+Zn→Cu+Zn²⁺", "Cu+2+Zn→Cu+Zn+2"],
    ["CH₄(g) + 2O₂(g) → CO₂(g) + 2H₂O(l)", "CH4 + 2O2 → CO2 + 2H2O"],
    ["H₂ + O₂ ⟶ H₂O", "H2 + O2 ⟶ H2O"],
    ["N₂(g) + 3H₂(g) ⇄ 2NH₃(g)", "N2 + 3H2 ⇄ 2NH3"],
    ["CH₃COOH(aq) + H₂O(l) ↔ CH₃COO⁻(aq) + H₃O⁺(aq)", "CH3COOH + H2O ↔ CH3COO- + H3O+"],
    ["2H₂ + O₂ ⇒ 2H₂O", "2H2 + O2 ⇒ 2H2O"],
    ["N₂ + 3H₂ ⇔ 2NH₃", "N2 + 3H2 ⇔ 2NH3"],
    ["^{13}CH_4", "[13]CH4"], ["^{2}H_2O", "[2]H2O"], ["H_2^{18}O", "H2[18]O"],
    ["^{13}CH_4 + O_2 ⟶ ^{13}CO_2 + H_2O", "[13]CH4 + O2 ⟶ [13]CO2 + H2O"],
    ["SO_4^{2-}+Ba^{2+}->BaSO_4", "SO4-2+Ba+2->BaSO4"],
    ["Cu^2++Zn->Cu+Zn^2+", "Cu+2+Zn->Cu+Zn+2"],
    ["Fe^{3+}+3OH^{-}→Fe(OH)_3", "Fe+3+3OH-→Fe(OH)3"],
    ["Ca++ + CO3-- ⟶ CaCO3", "Ca+2 + CO3-2 ⟶ CaCO3"],
  ] as [string, string][]) {
    const refused = ask(e, typed);
    expect(refused, typed).toMatchObject({ ok: false, offer: plain });
    // The answer on the page is still the one for the text that was typed.
    expect(refused.html, typed).toContain(String(refused.json!.code));
    expect(refused.say, typed).toEndWith(`You can use the plain spelling ${plain}.`);
    const accepted = ask(e, plain);
    expect(accepted.ok, plain).toBe(true);
    expect(accepted.offer).toBeUndefined();
    expect(refused.raw).not.toContain(accepted.json!.certificate?.hash ?? '"canonical"');
  }
  // Leading LaTeX isotope with coefficients is rejected before WASM and still offers the valid plain spelling,
  // which reaches fc_formula --reaction and surfaces the engine's chemistry-level nuclide refusal.
  const latexCoef = ask(e, "^{13}CH_4 + 2O_2 ⟶ ^{13}CO_2 + 2H_2O");
  expect(latexCoef).toMatchObject({ ok: false, calls: 0, offer: "[13]CH4 + 2O2 ⟶ [13]CO2 + 2H2O" });
  expect(ask(e, latexCoef.offer!).json?.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
  // Plain ASCII formulas with Unicode reaction arrows balance directly without needing an offer.
  for (const rxn of [
    "H2 + O2 ⟶ H2O", "N2 + 3 H2 ⇄ 2 NH3", "CH3COOH + H2O ↔ CH3COO- + H3O+",
    "2 H2 + O2 ⇒ 2 H2O", "N2 + 3 H2 ⇔ 2 NH3",
  ]) {
    expect(detect(rxn).kind, rxn).toBe("reaction");
    const ans = ask(e, rxn);
    expect(ans.ok, rxn).toBe(true);
    expect(ans.offer, rxn).toBeUndefined();
  }
  // Ambiguous triple-plus compact reaction must not be guessed into Ca+3.
  expect(ask(e, "Ca+++CO3-- -> CaCO3").offer).not.toBe("Ca+3CO3-2 -> CaCO3");
  // Three minus signs may be a long arrow or a charge before an arrow. With a space or with "+", only one reading is left.
  expect(ask(e, "H2+O2--->H2O").offer).toBeUndefined();
  expect(ask(e, "H₂+O₂--->H₂O").offer).toBeUndefined();
  expect(ask(e, "CO3-- -> CO2 + O--").offer).toBe("CO3-2 -> CO2 + O-2");
  expect(ask(e, "Zn + Cu++->Cu + Zn++").offer).toBe("Zn + Cu+2->Cu + Zn+2");
  // The plain text can still be refused, now for the chemistry, or need a choice of charge.
  expect(ask(e, "H₂ + O₂ → H₂O + H₂O₂").offer).toBe("H2 + O2 → H2O + H2O2");
  expect(ask(e, "Fe2⁺ + Ce⁴⁺ → Fe³⁺ + Ce³⁺").offer).toBe("Fe2+ + Ce+4 → Fe+3 + Ce+3");

  // Names, fractions, repeat units and unfinished input have no safe spelling. Text the engine reads needs none.
  for (const text of ["", "TDI", "HDI", "D5", "La₁.₈₅Sr₀.₁₅CuO₄", "Fe1.5O2", "C16H34O0.5", "(CH₂)ₙ", "SO₄42-",
    "Zn²⁺HCl -> ZnCl2 + H2", "Zn⁺2HCl -> ZnCl2 + H2", "H⁺O₂ -> H₂O", "Fe²⁺2", "Fe⁺²2", "SO₄⁻²2", "H⁺2",
    "Fe⁺⁰", "Fe⁰⁺", "Fe^{+0}", "SO4^-0", "Fe²⁺³", "Fe^2+3", "H₂ + O₂ →",
    "CC(=O)Oc1ccccc1C(=O)O!", "H2 + O2 -> H2O + H2O2", ...PRESETS.map(p => p.input), "[Ca++]", "C2-NO2", "Fe2+"])
    expect(ask(e, text).offer, text).toBeUndefined();
  expect(detect("c6h12o6").note).toBe("Element symbols start with a capital letter, as in H2O.");
  expect(detect("c1ccccc1").note).toBeUndefined();
});

test("state-labelled formulas preserve composition when offered and keep raw SMILES and reactions intact", () => {
  const e = rustAtBuild();
  // Bare organic formulas with a state label stay in formula mode before refusal and offer an explicit
  // unit count so acceptance preserves the exact composition instead of switching to SMILES with implicit H.
  for (const [typed, offer, canonical, atoms] of [
    ["CO(g)", "CO1", "CO", [{ symbol: "C", isotope: null, count: "1" }, { symbol: "O", isotope: null, count: "1" }]],
    ["NO(g)", "NO1", "NO", [{ symbol: "N", isotope: null, count: "1" }, { symbol: "O", isotope: null, count: "1" }]],
    ["C(s)", "C1", "C", [{ symbol: "C", isotope: null, count: "1" }]],
    ["S(s)", "S1", "S", [{ symbol: "S", isotope: null, count: "1" }]],
    ["O(g)", "O1", "O", [{ symbol: "O", isotope: null, count: "1" }]],
    ["BN(s)", "BN1", "BN", [{ symbol: "B", isotope: null, count: "1" }, { symbol: "N", isotope: null, count: "1" }]],
    ["COS(g)", "COS1", "COS", [{ symbol: "C", isotope: null, count: "1" }, { symbol: "O", isotope: null, count: "1" }, { symbol: "S", isotope: null, count: "1" }]],
    ["NOCl(g)", "NOCl1", "NOCl", [{ symbol: "N", isotope: null, count: "1" }, { symbol: "O", isotope: null, count: "1" }, { symbol: "Cl", isotope: null, count: "1" }]],
    ["CO (g)", "CO1", "CO", [{ symbol: "C", isotope: null, count: "1" }, { symbol: "O", isotope: null, count: "1" }]],
  ] as const) {
    expect(detect(typed).kind, typed).toBe("formula");
    expect(hintHtml(detect(typed)), typed).toContain("fc_formula + fc_admit");
    const refused = ask(e, typed);
    expect(refused, typed).toMatchObject({ kind: "formula", ok: false, calls: 1, offer });
    expect(refused.json?.code, typed).toBe("FCHEM-ID-FORMULA-SYNTAX");
    expect(refused.say, typed).toEndWith(`You can use the plain spelling ${offer}.`);
    expect(refused.raw, typed).toContain("fc_formula");
    expect(refused.raw, typed).not.toContain("fc_smiles");
    expect(refused.raw, typed).not.toContain("fc_admit");

    expect(detect(offer).kind, offer).toBe("formula");
    expect(hintHtml(detect(offer)), offer).toContain("fc_formula + fc_admit");
    const accepted = ask(e, offer);
    expect(accepted, offer).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(accepted.offer, offer).toBeUndefined();
    expect(accepted.json, offer).toEqual(e.formula([canonical]).json);
    expect(accepted.json?.canonical, offer).toBe(canonical);
    expect(accepted.json?.atoms, offer).toEqual(atoms);
    expect(accepted.json?.charge, offer).toBe("0");
    expect(accepted.html, offer).not.toContain("MoleculeId");
    expect(accepted.html, offer).toContain('data-passes="2"');
    const mass = e.admit(`formula ${canonical}\nunit g/mol\nsubmit honest`).json;
    expect(mass.ok, canonical).toBe(true);
    const recomputed = mass.recomputed;
    if (
      typeof recomputed !== "object" || recomputed === null ||
      !("exact_lo" in recomputed) || !("exact_hi" in recomputed) ||
      typeof recomputed.exact_lo !== "string" || typeof recomputed.exact_hi !== "string"
    ) throw Error(`Missing recomputed mass bounds for ${canonical}`);
    expect(accepted.html, offer).toContain(`<code>${recomputed.exact_lo}</code> <span class="cx-to">to</span> <code>${recomputed.exact_hi}</code>`);
  }

  // Isotopes, charges, ordinary formulas (including solids) and state-suffixed hydrates keep exact plain spellings.
  for (const [typed, offer, canonical] of [
    ["¹³CO(g)", "[13]CO", "[13]CO"],
    ["^{13}CO(g)", "[13]CO", "[13]CO"],
    ["[13]CO(g)", "[13]CO", "[13]CO"],
    ["¹³C(s)", "[13]C", "[13]C"],
    ["[13]C(s)", "[13]C", "[13]C"],
    ["C¹⁸O(g)", "C[18]O", "C[18]O"],
    ["¹⁵NO(g)", "[15]NO", "[15]NO"],
    ["¹³CO⁺(g)", "[13]CO+", "[13]CO+"],
    ["NO⁺(g)", "NO+", "NO+"],
    ["NO+(g)", "NO+", "NO+"],
    ["CO²⁺(g)", "CO+2", "CO+2"],
    ["CO+2(g)", "CO+2", "CO+2"],
    ["CN⁻(aq)", "CN-", "CN-"],
    ["CN−(aq)", "CN-", "CN-"],
    ["SO₄²⁻(aq)", "SO4-2", "O4S-2"],
    ["Fe²⁺(aq)", "Fe+2", "Fe+2"],
    ["Fe2+(aq)", "Fe2+", "Fe2+"],
    ["Fe(s)", "Fe", "Fe"],
    ["Co(s)", "Co", "Co"],
    ["NaCl(s)", "NaCl", "NaCl"],
    ["CaCO3(s)", "CaCO3", "CO3Ca"],
    ["CO2(s)", "CO2", "CO2"],
    ["CO2(g)", "CO2", "CO2"],
    ["C₁O₁(g)", "C1O1", "CO"],
    ["CuSO4·5H2O(s)", "CuSO4·5H2O", "H10O9SCu"],
    ["CuSO₄·5H₂O(s)", "CuSO4·5H2O", "H10O9SCu"],
    ["CuSO4.5H2O(s)", "CuSO4·5H2O", "H10O9SCu"],
    ["LiOH.H2O(s)", "LiOH·H2O", "H3LiO2"],
  ] as const) {
    expect(detect(typed).kind, typed).toBe("formula");
    const refused = ask(e, typed);
    expect(refused, typed).toMatchObject({ kind: "formula", ok: false, calls: 1, offer });
    expect(refused.json?.code, typed).toBe("FCHEM-ID-FORMULA-SYNTAX");
    expect(detect(offer).kind, offer).toBe("formula");
    const accepted = ask(e, offer);
    expect(accepted, offer).toMatchObject({ kind: "formula", ok: true, calls: 2 });
    expect(accepted.offer, offer).toBeUndefined();
    expect(accepted.json, offer).toEqual(e.formula([canonical]).json);
    expect(accepted.html, offer).not.toContain("MoleculeId");
  }
  const fe2Aq = ask(e, ask(e, "Fe2+(aq)").offer!);
  expect(fe2Aq.json?.atoms).toEqual([{ symbol: "Fe", isotope: null, count: "2" }]);
  expect(fe2Aq.json?.charge).toBe("1");
  expect(fe2Aq.html).toContain("write Fe+2");

  // Raw digitless SMILES retain their established SMILES readings without offers.
  for (const [smiles, formula] of [
    ["CO", "H4CO"],
    ["CCO", "H6C2O"],
    ["NO", "H3NO"],
    ["C", "H4C"],
    ["OCCO", "H6C2O2"],
    ["S", "H2S"],
    ["O", "H2O"],
  ] as const) {
    expect(detect(smiles).kind, smiles).toBe("smiles");
    expect(hintHtml(detect(smiles)), smiles).toContain("fc_smiles");
    const answer = ask(e, smiles);
    expect(answer, smiles).toMatchObject({ kind: "smiles", ok: true, calls: 1 });
    expect(answer.offer, smiles).toBeUndefined();
    expect(answer.json, smiles).toEqual(e.smiles(smiles).json);
    expect(answer.json?.formula, smiles).toBe(formula);
  }

  // Reactions with state-labelled C(s), CO(g), NO(g) and hydrates offer plain reaction spellings without extra counts.
  for (const [typed, offer] of [
    ["C(s) + O2(g) -> CO2(g)", "C + O2 -> CO2"],
    ["2CO(g) + O2(g) -> 2CO2(g)", "2CO + O2 -> 2CO2"],
    ["N2(g) + O2(g) ⇌ 2NO(g)", "N2 + O2 ⇌ 2NO"],
    ["C(s) + 1/2 O2(g) -> CO(g)", "C + 1/2 O2 -> CO"],
    ["C(s)+O2(g)->CO2(g)", "C+O2->CO2"],
    ["CuSO₄·5H₂O(s) → CuSO₄(s) + 5H₂O(g)", "CuSO4·5H2O → CuSO4 + 5H2O"],
  ] as const) {
    expect(detect(typed).kind, typed).toBe("reaction");
    const refused = ask(e, typed);
    expect(refused, typed).toMatchObject({ kind: "reaction", ok: false, offer });
    expect(detect(offer).kind, offer).toBe("reaction");
    const accepted = ask(e, offer);
    expect(accepted, offer).toMatchObject({ kind: "reaction", ok: true });
    expect(accepted.offer, offer).toBeUndefined();
  }

  // Ambiguous, SMILES-shaped, double-state, malformed or unknown-element inputs withhold misleading offers.
  for (const unsupported of [
    "CCO(l)", "OCCO(l)", "CC(g)", "COC(g)", "C(O)(g)", "C1CC1(g)", "C1NO1(g)",
    "c1ccccc1(l)", "C=O(g)", "O=C=O(g)", "[CH4](g)", "[NH4+](aq)", "[C](s)",
    "C₁NO₁", "C₀NO₀", "C_1NO_1",
    "CO(g)(s)", "CO(g) (s)", "CO(g)+", "C(s)-", "(g)", "aspirin(s)", "H2O(l) extra",
    "Xx(s)", "TDI(l)", "D(g)",
  ]) {
    const answer = ask(e, unsupported);
    expect(answer.ok, unsupported).toBe(false);
    expect(answer.offer, unsupported).toBeUndefined();
  }
});

test("a reaction's species are split as typed, charges kept, and an incomplete one is not sent", () => {
  expect(detect("MnO4- + Fe+2 + H+ -> Mn+2 + Fe+3 + H2O")).toEqual({
    kind: "reaction",
    reactants: ["MnO4-", "Fe+2", "H+"],
    products: ["Mn+2", "Fe+3", "H2O"],
    note: undefined,
  });
  expect(species("H2+O2")).toEqual(["H2", "O2"]);
  expect(species("Fe+3+H2O")).toEqual(["Fe+3", "H2O"]);
  expect(species("CuSO4·5H2O")).toEqual(["CuSO4·5H2O"]);
  expect(detect("C8H18 + O2 ->").note).toBe("Add the products after the arrow.");
  expect(detect("-> CO2").note).toBe("Add the reactants before the arrow.");
  expect(detect("A -> B -> C").note).toBe("Use one arrow: reactants, then products.");
  expect(detect("2H2 + O2 -> 2H2O")).toMatchObject({
    reactants: ["H2", "O2"], products: ["H2O"], coefficients: { left: ["2", "1"], right: ["2"] },
  });
  expect(detect("C8H18 + O2").note).toBe("Add -> and the products to balance this.");
  const e = rustAtBuild();
  for (const text of ["C8H18 + O2 ->", "A -> B -> C"]) expect(ask(e, text)).toMatchObject({ ok: false, ms: null, calls: 0 });
});

test("species keeps positive charges before state labels while splitting compact groups and coefficients", () => {
  const e = rustAtBuild();
  const permanganate = "MnO4-(aq) + Fe+2(aq) + H+(aq) -> Mn+2(aq) + Fe+3(aq) + H2O(l)";
  const uncoef = detect(permanganate);
  expect(uncoef).toEqual({
    kind: "reaction",
    reactants: ["MnO4-(aq)", "Fe+2(aq)", "H+(aq)"],
    products: ["Mn+2(aq)", "Fe+3(aq)", "H2O(l)"],
    note: undefined,
  });
  expect(hintHtml(uncoef)).toContain("fc_formula --balance");
  expect(hintHtml(uncoef)).not.toContain("fc_formula --reaction");
  const refused = ask(e, permanganate);
  expect(refused).toMatchObject({ kind: "reaction", ok: false, offer: "MnO4- + Fe+2 + H+ -> Mn+2 + Fe+3 + H2O" });
  expect(refused.json?.code).toBe("FCHEM-ID-FORMULA-SYNTAX");
  expect(refused.raw).toContain("fc_formula --balance");
  expect(refused.raw).not.toContain("fc_formula --reaction");
  expect(ask(e, refused.offer!)).toMatchObject({
    ok: true, say: "Balanced: MnO4- + 5 Fe+2 + 8 H+ → Mn+2 + 5 Fe+3 + 4 H2O.",
  });

  const permanganateCoefs = "MnO4-(aq) + 5 Fe+2(aq) + 8 H+(aq) -> Mn+2(aq) + 5 Fe+3(aq) + 4 H2O(l)";
  expect(detect(permanganateCoefs)).toEqual({
    kind: "reaction",
    reactants: ["MnO4-(aq)", "Fe+2(aq)", "H+(aq)"],
    products: ["Mn+2(aq)", "Fe+3(aq)", "H2O(l)"],
    coefficients: { left: ["1", "5", "8"], right: ["1", "5", "4"] },
  });
  const refusedCoefs = ask(e, permanganateCoefs);
  expect(refusedCoefs).toMatchObject({
    kind: "reaction", ok: false, offer: "MnO4- + 5 Fe+2 + 8 H+ -> Mn+2 + 5 Fe+3 + 4 H2O",
  });
  expect(refusedCoefs.json?.code).toBe("FCHEM-ID-FORMULA-SYNTAX");
  expect(refusedCoefs.raw).toContain("fc_formula --reaction");
  const acceptedCoefs = ask(e, refusedCoefs.offer!);
  expect(acceptedCoefs.ok).toBe(true);
  expect(acceptedCoefs.json?.schema).toBe("fchem.conservation.v1");

  expect(species("Ca+2+(NH4)2SO4")).toEqual(["Ca+2", "(NH4)2SO4"]);
  expect(species("Fe+2+2(NH4)2SO4")).toEqual(["Fe+2", "2(NH4)2SO4"]);
  expect(species("Fe+2+1/2(NH4)2SO4")).toEqual(["Fe+2", "1/2(NH4)2SO4"]);
  expect(species("H++(NH4)2CO3")).toEqual(["H+", "(NH4)2CO3"]);
  expect(species("Fe+2(aq)+(NH4)2SO4(aq)")).toEqual(["Fe+2(aq)", "(NH4)2SO4(aq)"]);
  expect(species("2[NH4]+(aq)+SO4-2(aq)")).toEqual(["2[NH4]+(aq)", "SO4-2(aq)"]);
  expect(species("Na+(s)+Cl-(g)+Hg+2(l)")).toEqual(["Na+(s)", "Cl-(g)", "Hg+2(l)"]);
  expect(species("Fe+2(aq) +")).toEqual(["Fe+2(aq)", ""]);
  expect(species("+(NH4)2SO4")).toEqual(["", "(NH4)2SO4"]);
  expect(species("Zn+2 HCl")).toEqual(["Zn+2 HCl"]);
  expect(ask(e, "Ca+2+(NH4)2SO4 -> CaSO4+NH4+")).toMatchObject({
    ok: true, say: "Balanced: Ca+2 + (NH4)2SO4 → CaSO4 + 2 NH4+.",
  });
  expect(ask(e, "Ca+2+(NH4)2SO4 -> CaSO4+2NH4+")).toMatchObject({
    ok: true, json: { schema: "fchem.conservation.v1" },
  });
});

test("the console sends exactly one SMILES record, including its original boundary", () => {
  const e = rustAtBuild();
  for (const [text, byte] of [[" CCO", 1], ["CCO\u00a0", 3], ["\u2003CCO", 0], ["CCO\nO", 4]] as const) {
    const answer = ask(e, text);
    expect(answer.kind).toBe("smiles");
    expect(answer.ok, text).toBe(false);
    expect(answer.json?.code).toBe("FCHEM-IO-SMILES-SYNTAX");
    expect(answer.html).toContain("byte " + byte);
    expect(answer.html).not.toContain("cx-id");
  }
  expect(ask(e, "CCO ").json?.input).toBe("CCO ");
  expect(ask(e, "CCO").ok).toBe(true);
});

test("canonical formula displays retain charge, isotope labels, explicit hydrogen and attachment sites", () => {
  const e = rustAtBuild();
  for (const [input, spoken, rendered, h] of [
    ["[2H]O[2H]", "[2]H2O", "[2]H<sub>2</sub>O", 2],
    ["[H][H]", "H2", "H<sub>2</sub>", 2],
    ["[13CH3]C", "C[13]CH6", "C[13]CH<sub>6</sub>", 6],
    ["[Fe+2]", "Fe+2", "Fe<sup>2+</sup>", 0],
    ["[O-]C=O", "CHO2-", "CHO<sub>2</sub><sup>−</sup>", 1],
    ["*C*", "Formula unavailable", "Formula unavailable", 2],
  ] as const) {
    const answer = ask(e, input);
    expect(answer.ok, input).toBe(true);
    expect(answer.say).toContain(`Read as SMILES: ${spoken}, MoleculeId`);
    for (const card of [answer.html, moleculeCard(answer.json!)]) {
      expect(card).toContain(`class="mol-formula">${rendered}</p>`);
      expect(card).toContain(`${h} hydrogen`);
      if (input === "*C*") expect(card).not.toContain("Molar mass");
    }
  }
});

test("both sides retain exact counts beyond binary64 precision and separate isotope rows", () => {
  const e = rustAtBuild();
  for (const n of [2n**53n + 1n, 2n**127n - 1n]) {
    const answer = ask(e, `H${n} -> H`);
    expect(answer.ok, answer.say).toBe(true);
    expect(answer.html).toContain(`<b>${n}</b><span class="eqs">=</span><b>${n}</b>`);
  }
  const exchange = ask(e, "[2]H2 + H2 -> [2]HH");
  expect(exchange.ok).toBe(true);
  expect(exchange.html).toContain('class="el">[2]H</span>');
  expect(exchange.html).toContain('class="el">H</span>');
  expect(exchange.html.match(/<b>2<\/b><span class="eqs">=<\/span><b>2<\/b>/g)).toHaveLength(2);
});

test("no partial reaction receives a certificate after dropping an empty term or another arrow", () => {
  const e = rustAtBuild();
  for (const input of ["+H2+O2 -> H2O", "H2 + +O2 -> H2O", "H2 + O2 -> +H2O",
    "H2 + O2 -> H2O +", "H2 + O2 -> H2O -> NO"]) {
    const result = ask(e, input);
    expect(result.ok, input).toBe(false);
    expect(result.html).not.toContain("bal-cert");
    expect(e.formula(benchArgs("balance", input)).status, input).toBe(2);
  }
});

test("a charge followed by another formula needs a separate plus sign", () => {
  const e = rustAtBuild();
  for (const input of ["Zn+2 HCl -> ZnCl2 + H2", "H+ O2 -> H2O", "Na+ Cl2 -> NaCl", "H2O -> H+ O2"]) {
    const result = ask(e, input);
    expect(result.json?.code, input).toBe("FCHEM-ID-FORMULA-SYNTAX");
    expect(result.ok, input).toBe(false);
    expect(result.html, input).not.toContain("bal-cert");
    expect(e.formula(benchArgs("balance", input)).status, input).toBe(2);
  }
  expect(ask(e, "Zn+2 + 2 HCl -> ZnCl2 + H2").json?.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
  expect(ask(e, "Zn + 2 HCl -> ZnCl2 + H2").ok).toBe(true);
  const ions = ask(e, "Zn + 2 H+ -> Zn+2 + H2");
  expect(ions.ok).toBe(true);
  expect(ions.json).toEqual(e.formula(["--reaction", "-1", "Zn", "-2", "H+", "1", "Zn+2", "1", "H2"]).json);
  expect(ions.html).toContain('class="charge"');
});

test("choose an ion or keep the count before solving or checking either side", () => {
  const e = rustAtBuild();
  for (const [word, ion, count] of [
    ["Fe2+", "Fe+2", "Fe2+1"], ["SO42-", "SO4-2", "SO42-1"],
    ["Fe2+·6H2O", "Fe+2·6H2O", "Fe2+1·6H2O"],
    ["[56]Fe2+·6H2O", "[56]Fe+2·6H2O", "[56]Fe2+1·6H2O"],
    ["[Cu(NH3)4]2+·H2O", "[Cu(NH3)4]+2·H2O", "[Cu(NH3)4]2+1·H2O"],
    ["Fe2+·2Cl-", "Fe+2·2Cl-", "Fe2+1·2Cl-"],
    ["H2O·2Fe2+", "H2O·2Fe+2", "H2O·2Fe2+1"],
    ["[Cu(NH3)4]2+", "[Cu(NH3)4]+2", "[Cu(NH3)4]2+1"],
    ["[13]C2-", "[13]C-2", "[13]C2-1"], ["Cr2O72-", "Cr2O7-2", "Cr2O72-1"],
  ] as const) {
    const left = reactionTerms([word, "H2"], ["H2"]);
    expect(left.charge).toMatchObject({ word, ion, literal: count });
    for (const input of [word + " -> H2", "H2 -> " + word, "1/2 H2 = 3" + word]) {
      const d = detect(input);
      expect(hintHtml(d)).not.toContain("sent to");
      const r = ask(e, input);
      expect(r, input).toMatchObject({ ok: false, kind: "reaction", calls: 0, ms: null, raw: "" });
      expect(r.json).toBeUndefined();
      expect(r.html).not.toContain("bal-cert");
      expect(r.say).toContain(ion);
      expect(r.say).toContain(count);
    }
    const literal = ask(e, word), explicit = ask(e, count), charged = ask(e, ion);
    expect([literal.ok, explicit.ok, charged.ok]).toEqual([true, true, true]);
    expect(literal.html).toContain(ion);
    expect(literal.say).toContain(count);
    expect(literal.json!.atoms).toEqual(explicit.json!.atoms);
    expect(literal.json!.charge).toBe(explicit.json!.charge);
    expect(charged.json!.charge).not.toBe(explicit.json!.charge);
  }
  for (const word of ["NO3-", "NH4+", "HCO3-", "Al(OH)4-", "C6H12+", "C60-", "VO2+", "Ca+2", "Fe2+1", "SO4-2"]) {
    expect(formulaReading(word), word).toBeUndefined();
    expect(reactionTerms([word], [word]).note, word).toBeUndefined();
    expect(ask(e, word).json?.canonical).toBe(e.formula([word]).json.canonical);
  }
  for (const smiles of ["[NH4+]", "[Na+].[Cl-]", "[Fe+2]", "O=C=O", "C1CC[CH2]-1"])
    expect(detect(smiles).kind).toBe("smiles");
  for (const word of ["NH4+·H2O", "CuSO4·5H2O", "Fe+2·6H2O", "Fe2+1·6H2O"])
    expect(formulaReading(word)).toBeUndefined();
  expect(formulaReading("H2O·2Fe2+")).toContain("Part 2");
  for (const word of ["Fe2+·", "·Fe2+", "Fe2+··6H2O", "Fe2+·05H2O", "Fe2+·6h2o", "[0]Fe2+", "Fe2+·6H₂O", "Fe2+·6H2O(aq)"]) {
    expect(reactionTerms([word], ["H2"]).charge, word).toBeUndefined();
    expect(ask(e, word + " -> H2").json?.code, word).toBe("FCHEM-ID-FORMULA-SYNTAX");
  }
  expect(ask(e, "Fe2+·6H₂O -> H2").offer).toBe("Fe2+·6H2O -> H2");
  expect(reactionTerms(["Fe2+·2SO42-"], ["H2"]).charge?.ion).toBe("Fe+2·2SO42-");
  expect(reactionTerms(["Fe+2·2SO42-"], ["H2"]).charge?.ion).toBe("Fe+2·2SO4-2");
  expect(ask(e, "Fe2+·6H2O + Ce+4 -> Fe+3 + Ce+3 + H2O").calls).toBe(0);
  expect(ask(e, "Fe+2·6H2O + Ce+4 -> Fe+3 + Ce+3 + H2O").say)
    .toBe("Balanced: Fe+2·6H2O + Ce+4 → Fe+3 + Ce+3 + 6 H2O.");
  expect(ask(e, "Fe2+1·6H2O + Ce+4 -> Fe+3 + Ce+3 + H2O").say)
    .toBe("Balanced: Fe2+1·6H2O + 5 Ce+4 → 2 Fe+3 + 5 Ce+3 + 6 H2O.");
  expect(ask(e, "Fe2++Ce4+->Fe3++Ce3+").calls).toBe(0);
  expect(ask(e, "Fe+2 + Ce+4 -> Fe+3 + Ce+3").say).toBe("Balanced: Fe+2 + Ce+4 → Fe+3 + Ce+3.");
  expect(ask(e, "Fe2+1 + Ce4+1 -> Fe3+1 + Ce3+1").say).toBe("Balanced: 3 Fe2+1 + 3 Ce4+1 → 2 Fe3+1 + 4 Ce3+1.");
});

test("suggestions never merge charges with operators, fuse reaction water, bypass parenthesized ion prompts or join LaTeX subscripts", () => {
  const e = rustAtBuild();
  // 1. A +1 charge followed by a missing-space "+" operator before water must not double to "+2·nH2O",
  // and a bare space before water inside a reaction must not fuse two terms into a hydrate.
  for (const input of [
    "2 [NH₄]⁺+ 2H₂O + 2 SO₄²⁻ -> 2 [NH₄]SO₄·2H₂O",
    "2 [NH4]+(aq)+ 2H2O + 2 SO4-2(aq) -> 2 [NH4]SO4·2H2O(s)",
    "Cu⁺+ 5H₂O + SO₄²⁻ -> CuSO₄·5H₂O",
    "Cu+(aq)+ 5H2O + SO4-2(aq) -> CuSO4·5H2O(s)",
    "Cu^++ 5H2O + SO4^{2-} -> CuSO4·5H2O",
    "[2]H⁺+ 2H₂O + SO₄²⁻ -> [2]HSO₄·2H₂O",
    "[NH₄]⁺+ 2H₂O",
    "[NH4]+(aq)+ 2H2O",
    "[NH4]^++ 2H2O",
    "[NH4]++ 2H2O",
    "Cu++ 5H2O",
    "[2]H⁺+ 2H₂O",
    "2 CH4 + 4 O2 -> 2 CO2 2H2O",
    "CH4 + 2 O2 -> CO2 2H2O",
  ]) {
    const r = ask(e, input);
    expect(r.ok, input).toBe(false);
    expect(r.offer, input).toBeUndefined();
    expect(r.html, input).not.toContain("bal-cert");
  }
  // Properly spaced imbalanced reactions still offer the faithful +1 spelling, which the engine refuses.
  for (const [typed, offer] of [
    ["2 [NH₄]⁺ + 2H₂O + 2 SO₄²⁻ -> 2 [NH₄]SO₄·2H₂O", "2 [NH4]+ + 2H2O + 2 SO4-2 -> 2 [NH4]SO4·2H2O"],
    ["Cu⁺ + 5H₂O + SO₄²⁻ -> CuSO₄·5H₂O", "Cu+ + 5H2O + SO4-2 -> CuSO4·5H2O"],
    ["[2]H⁺ + 2H₂O + SO₄²⁻ -> [2]HSO₄·2H₂O", "[2]H+ + 2H2O + SO4-2 -> [2]HSO4·2H2O"],
  ] as const) {
    const r = ask(e, typed);
    expect(r, typed).toMatchObject({ ok: false, offer });
    const next = ask(e, offer);
    expect(next.ok, offer).toBe(false);
    expect(next.json?.code, offer).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
  }
  // Explicitly charged equations, non-reaction hydrates and valid state labels stay preserved.
  for (const [typed, offer] of [
    ["2 [NH₄]⁺ + SO₄²⁻ -> [NH₄]₂SO₄", "2 [NH4]+ + SO4-2 -> [NH4]2SO4"],
    ["2[NH4]+(aq)+SO4-2(aq) -> [NH4]2SO4(aq)", "2[NH4]++SO4-2 -> [NH4]2SO4"],
    ["Cu++(aq) + SO4--(aq) -> CuSO4(s)", "Cu+2 + SO4-2 -> CuSO4"],
    ["2Fe++(aq) + Cl2(g) -> 2Fe+++(aq) + 2Cl-(aq)", "2Fe+2 + Cl2 -> 2Fe+3 + 2Cl-"],
    ["SO₄--(aq)", "SO4-2"],
    ["CuSO4 5H2O(s)", "CuSO4·5H2O"],
    ["CuSO4.5H2O -> CuSO4 + 5H2O", "CuSO4·5H2O -> CuSO4 + 5H2O"],
  ] as const) {
    const r = ask(e, typed);
    expect(r, typed).toMatchObject({ ok: false, offer });
    const next = ask(e, offer);
    expect(next.ok, offer).toBe(true);
    expect(next.offer, offer).toBeUndefined();
  }
  expect(ask(e, "2 [NH4]+ + SO4-2 -> [NH4]2SO4").json)
    .toEqual(e.formula(["--reaction", "-2", "[NH4]+", "-1", "SO4-2", "1", "[NH4]2SO4"]).json);

  // 2. Parenthesized charged groups prompt for explicit sign-first charges just like bracketed ones.
  for (const [rxn, word, ion, literal] of [
    ["(Ca)2+ + (SO4)2- -> CaSO4", "(Ca)2+", "(Ca)+2", "(Ca)2+1"],
    ["(Fe)3+ + Cl2 -> (Fe)2+ + Cl-", "(Fe)3+", "(Fe)+3", "(Fe)3+1"],
    ["2(NH4)2+ + SO4-2 -> (NH4)4SO4", "(NH4)2+", "(NH4)+2", "(NH4)2+1"],
    ["([NH4])2+ + (Cl)2- -> [NH4]Cl", "([NH4])2+", "([NH4])+2", "([NH4])2+1"],
  ] as const) {
    const d = detect(rxn);
    expect(d.charge, rxn).toMatchObject({ word, ion, literal });
    const r = ask(e, rxn);
    expect(r, rxn).toMatchObject({ ok: false, kind: "reaction", calls: 0, ms: null, raw: "" });
    expect(r.html, rxn).not.toContain("bal-cert");
    const [lo, hi] = chargeRange(rxn, [...d.reactants, ...d.products], word)!;
    expect(rxn.slice(lo, hi), rxn).toBe(word);
  }
  expect(ask(e, "(Ca)+2 + (SO4)-2 -> CaSO4").say).toBe("Balanced: (Ca)+2 + (SO4)-2 → CaSO4.");
  expect(ask(e, "(Ca)2+1 + (SO4)2-1 -> CaSO4").say).toBe("Balanced: (Ca)2+1 + (SO4)2-1 → 2 CaSO4.");
  expect(formulaReading("(SO4)2-")).toContain("write (SO4)-2");
  expect(formulaReading("(NH4)2+")).toContain("write (NH4)+2");
  expect(formulaReading("(Fe(CN)6)4-")).toContain("write (Fe(CN)6)-4");
  expect(formulaReading("(NH4)(SO4)2-")).toBeUndefined();

  // 3. Adjacent LaTeX subscripts and plain digits are withheld without guessing.
  for (const input of [
    "SO_42-", "SO_{4}2-", "SO_42-(aq)", "SO_442-", "SO_42- + 2 H+ -> H2SO4",
    "H_22O", "H_{2}2O", "H2_2O", "H_2_2O",
  ]) {
    const r = ask(e, input);
    expect(r.ok, input).toBe(false);
    expect(r.offer, input).toBeUndefined();
  }
  for (const [typed, offer, canonical] of [
    ["SO_4^{2-}", "SO4-2", "O4S-2"],
    ["SO_{4}^{-2}", "SO4-2", "O4S-2"],
    ["SO_4--", "SO4-2", "O4S-2"],
    ["SO_4 2-", "SO4-2", "O4S-2"],
    ["SO_4^{2-}(aq)", "SO4-2", "O4S-2"],
    ["H_2O", "H2O", "H2O"],
  ] as const) {
    const r = ask(e, typed);
    expect(r, typed).toMatchObject({ ok: false, offer });
    const next = ask(e, offer);
    expect(next.ok, offer).toBe(true);
    expect(next.json?.canonical, offer).toBe(canonical);
  }
});

test("hydrate spelling offers support a single sign before the dot and a spaced coefficient before brackets", () => {
  const e = rustAtBuild();
  for (const [typed, offer, charge] of [
    ["NH4+.H2O", "NH4+·H2O", "1"],
    ["Cl-.6H2O", "Cl-·6H2O", "-1"],
    ["[NH4]+.H2O", "[NH4]+·H2O", "1"],
    ["NH4+*H2O", "NH4+·H2O", "1"],
    ["CuSO4·5 [2]H2O", "CuSO4·5[2]H2O", "0"],
    ["H2O·2 [Fe(CN)6]-4", "H2O·2[Fe(CN)6]-4", "-8"],
  ] as const) {
    const refused = ask(e, typed);
    expect(refused, typed).toMatchObject({ kind: "formula", ok: false, offer });
    expect(refused.json?.code, typed).toBe("FCHEM-ID-FORMULA-SYNTAX");
    const accepted = ask(e, offer);
    expect(accepted, offer).toMatchObject({ kind: "formula", ok: true });
    expect(accepted.offer, offer).toBeUndefined();
    expect(accepted.json, offer).toEqual(e.formula([offer]).json);
    expect(accepted.json?.charge, offer).toBe(charge);
    expect(formulaReading(offer), offer).toBeUndefined();
  }
  // Ambiguous Fe2+.6H2O stays refused on entry and preserves the literal/choice path without guessing Fe+2.
  const fe = ask(e, "Fe2+.6H2O");
  expect(fe).toMatchObject({ kind: "formula", ok: false, offer: "Fe2+·6H2O" });
  expect(fe.json?.code).toBe("FCHEM-ID-FORMULA-SYNTAX");
  const feAccepted = ask(e, fe.offer!);
  expect(feAccepted.ok).toBe(true);
  expect(feAccepted.offer).toBeUndefined();
  expect(feAccepted.json?.atoms).toContainEqual({ symbol: "Fe", isotope: null, count: "2" });
  expect(feAccepted.json?.charge).toBe("1");
  expect(feAccepted.html).toContain("write Fe+2·6H2O");
  expect(feAccepted.html).toContain("FCHEM-ID-COMPOSITION-UNCLOSED");
  const seen: string[][] = [];
  const tracked = {
    smiles: (text: string) => e.smiles(text),
    admit: (text: string) => e.admit(text),
    formula: (args: string[]) => { seen.push(args); return e.formula(args); },
    get lastMicros() { return e.lastMicros; },
  };
  const feRxn = ask(tracked, "Fe2+.6H2O + Ce+4 -> Fe+3 + Ce+3 + H2O");
  expect(feRxn).toMatchObject({ kind: "reaction", ok: false, offer: "Fe2+·6H2O + Ce+4 -> Fe+3 + Ce+3 + H2O" });
  expect(feRxn.html).not.toContain("bal-cert");
  expect(seen.slice(1)).toEqual([["Fe2+·6H2O"], ["Ce+4"], ["Fe+3"], ["Ce+3"], ["H2O"]]);
  seen.length = 0;
  const feCoefs = ask(tracked, "2 Fe2+.6H2O(aq) + 2 Ce+4(aq) -> 2 Fe+3(aq) + 2 Ce+3(aq) + 12 H2O(l)");
  expect(feCoefs).toMatchObject({
    kind: "reaction", ok: false, offer: "2 Fe2+·6H2O + 2 Ce+4 -> 2 Fe+3 + 2 Ce+3 + 12 H2O",
  });
  expect(seen.slice(1)).toEqual([["Fe2+·6H2O"], ["Ce+4"], ["Fe+3"], ["Ce+3"], ["H2O"]]);
  seen.length = 0;
  const fePrompt = ask(tracked, feRxn.offer!);
  expect(fePrompt).toMatchObject({ kind: "reaction", ok: false, calls: 0, ms: null, raw: "" });
  expect(fePrompt.offer).toBeUndefined();
  expect(fePrompt.html).not.toContain("bal-cert");
  expect(seen).toEqual([]);
  expect(detect(feRxn.offer!).charge).toMatchObject({
    word: "Fe2+·6H2O", ion: "Fe+2·6H2O", literal: "Fe2+1·6H2O", part: 1,
  });
  // Ambiguous-charge offers must parse every molecule token and never run --balance/--reaction on the offer.
  for (const input of [
    "Fe2+.6H2O + NH4+.0.5H2O -> Fe+3 + NH4+ + H2O",
    "Fe2+.6H2O -> [NH4+].H2O",
    "Fe2+·2 [2]H02O -> H2",
    "Fe2+·2 [Fe(CN)6 -> H2",
    "Fe2+.6H2O + (SO4 -> H2O",
    "2 Fe2+.6H2O(aq) + CO(g)(s) -> 2 Fe+3(aq) + CO",
  ]) {
    seen.length = 0;
    const r = ask(tracked, input);
    expect(r.ok, input).toBe(false);
    expect(r.offer, input).toBeUndefined();
    expect(r.html, input).not.toContain("bal-cert");
    expect(seen.slice(1).every((args) => args.length === 1), input).toBe(true);
  }
  // Double signs, bare spaces with charge, decimals, invalid 05 and SMILES brackets remain unoffered.
  for (const input of [
    "Cu++.5H2O", "SO4--.6H2O", "Fe2+ 6H2O", "Cl- 6H2O", "CaSO4.0.5H2O", "NH4+.0.5H2O",
    "NH4+.05H2O", "Cl-.05H2O", "CuSO4·05 [2]H2O", "[NH4+].H2O", "[Fe+2].6H2O", "H2O·2 [Fe+2]",
  ]) {
    const r = ask(e, input);
    expect(r.ok, input).toBe(false);
    expect(r.offer, input).toBeUndefined();
    expect(r.html, input).not.toContain("bal-cert");
  }
});

test("a charge edit targets one complete term, skipping occurrences in other species", () => {
  const text = "  2NaFe2+  + 1/2 Fe2+ → Fe2+1 + 2Fe2+";
  const parsed = detect(text);
  const [lo, hi] = chargeRange(text, [...parsed.reactants, ...parsed.products], parsed.charge!.word)!;
  expect(text.slice(0, lo) + parsed.charge!.ion + text.slice(hi)).toBe("  2NaFe2+  + 1/2 Fe+2 → Fe2+1 + 2Fe2+");
  expect(chargeRange(text, ["missing", "Fe2+"], "Fe2+")).toBeUndefined();
  const hydrate = "Na+ → 1/2 H2O·2Fe2+  + Cl-";
  const d = detect(hydrate);
  const [start, end] = chargeRange(hydrate, [...d.reactants, ...d.products], d.charge!.word)!;
  expect(hydrate.slice(0, start) + d.charge!.ion + hydrate.slice(end)).toBe("Na+ → 1/2 H2O·2Fe+2  + Cl-");
  expect(ask(rustAtBuild(), "Fe2+ + <img> -> Fe3+").html).not.toContain("<img");
});

test("the supplied equation is checked at its stated scale and never solved in its place", () => {
  const e = rustAtBuild();
  const reference = e.formula(["--reaction", "-2", "H2", "-1", "O2", "2", "H2O"]).json;
  expect(reference.schema).toBe("fchem.conservation.v1");
  for (const input of ["2H2+O2=2H2O", "H2 + 1/2 O2 → H2O", "4 H2 + 2 O2 -> 4 H2O",
    "1/2 H2 + 1/4 O2 -> 1/2 H2O", "H2 + H2 + O2 -> 2H2O", "3H2 + O2 -> 2H2O + H2"]) {
    const r = ask(e, input);
    expect(r.ok, input).toBe(true);
    expect(r.json, input).toEqual(reference);
    expect(r.raw).toContain("fc_formula --reaction");
    expect(r.json!.authority).toBe("unadmitted");
    expect(r.json!.grants).toEqual([]);
    expect(r.html).not.toContain("≠");
  }
  expect(ask(e, "4 H2 + 2 O2 -> 4 H2O").html).toContain('<b>8</b><span class="eqs">=</span><b>8</b>');
  expect(ask(e, "1/2 H2 + 1/4 O2 -> 1/2 H2O").html).toContain('<b>1/2</b><span class="eqs">=</span><b>1/2</b>');
  expect(ask(e, "2/3Fe+3 + 2/3Cu+ -> 2/3Fe+2 + 2/3Cu+2").html).toContain('<b>8/3</b><span class="eqs">=</span><b>8/3</b>');
  expect(ask(e, "N2+3H2<=>2NH3").ok).toBe(true);
  expect(ask(e, "CuSO4·5H2O -> CuSO4 + 5H2O").ok).toBe(true);
  expect(ask(e, "H2 + O2 -> H2O + H2O2").ok).toBe(false);
  expect(ask(e, "3H2 + 2O2 -> 2H2O + H2O2").ok).toBe(true);
  for (const input of ["1H2 + O2 -> H2O", "1Fe+2 -> Fe+3", "1[13]C + O2 -> [13]CO2",
    "2H2 + O2 -> 2H02O", "0N2 + 2H2 + O2 -> 2H2O", "2H2 + + O2 -> 2H2O",
    "H2 + 1/0O2 -> H2O", "1/2 + O2 -> H2O", "2H2 + O2 -> 2H2O -> O2",
    "02H2 + O2 -> 2H2O", "2H2 + O2 -> 2H2O +", "2H2 + O2 -> 2H2O + 0O2"]) {
    const answer = ask(e, input);
    expect(answer.ok, input).toBe(false);
    expect(answer.json?.certificate, input).toBeUndefined();
    expect(answer.html).not.toContain("bal-cert");
  }
});

test("every console example reaches its operation and returns what the page shows", () => {
  const e = rustAtBuild();
  const got = PRESETS.map((p) => {
    const r = ask(e, p.input);
    expect(r.ok).toBe(!p.refuses);
    expect(r.ms).toBeGreaterThanOrEqual(0);
    const j = r.json!;
    if (!r.ok) return [r.kind, j.code];
    if (r.kind === "smiles") return [r.kind, j.formula, String(j.molecule_id).slice(15, 23), (j.stereo as { state: string }[]).map((s) => s.state).join()];
    if (r.kind === "formula") return [r.kind, j.canonical];
    if (j.schema === "fchem.conservation.v1") return [r.kind, j.scope, j.certificate.hash.slice(0, 12)];
    return [r.kind, [...j.reactants, ...j.products].map((t: { coefficient: string }) => t.coefficient).join(" "), j.certificate.hash.slice(0, 12)];
  });
  expect(got).toEqual([
    ["smiles", "H8C9O4", "5daae193", ""],
    ["smiles", "H10C8N4O2", "c35007e1", ""],
    ["smiles", "H18C13O2", "7667b937", "unspecified"],
    ["smiles", "H6C9N2O2", "cc3507be", ""],
    ["smiles", "H12C8N2O2", "bc1bfbb0", ""],
    ["formula", "H10O9SCu"],
    ["reaction", "2 25 16 18", "7421ce3d896b"],
    ["reaction", "1 5 8 1 5 4", "142c3f85e7a6"],
    ["reaction", "1 2 2", "f04c6e9f4fda"],
    ["smiles", "FCHEM-IO-SMILES-SYNTAX"],
    ["reaction", "FCHEM-ID-COMPOSITION-UNCLOSED"],
    ["reaction", "element and charge conservation only", "0e061861507f"],
  ]);

  // What the cards print: the fractions, the flagged stereocentre, the K-VER enclosure and the pointed-at byte.
  const aspirin = ask(e, PRESETS[0]!.input);
  expect(aspirin.html).toContain("<code>9007261995496369/50000000000000</code>");
  expect(aspirin.html).toContain("180.1452–180.1684");
  expect(aspirin.say).toBe("Read as SMILES: C9H8O4, MoleculeId fchem:molecule:5daae193…d2b8.");
  expect(ask(e, PRESETS[2]!.input).html).toContain('<dd class="warn">1 stereocentre left unstated, flagged and not guessed</dd>');
  const vitriol = ask(e, "CuSO4·5H2O");
  expect(vitriol.calls).toBe(2);
  expect(vitriol.html).toContain("<code>49934333975032833/200000000000000</code>");
  expect(vitriol.html).toContain("249.6716–249.7041");
  expect(vitriol.raw).toContain("fc_admit");
  expect(ask(e, "SO4-2").html).toContain("FCHEM-ID-COMPOSITION-UNCLOSED");
  // The page asks for the sign before the number, because "Fe2+" is read as two iron atoms with a charge of +1.
  const ferrous = JSON.parse(e.formula(["Fe2+"]).line);
  expect([ferrous.atoms, ferrous.charge]).toEqual([[{ symbol: "Fe", isotope: null, count: "2" }], "1"]);
  expect(ask(e, "Fe2+").html).toContain("<dd>Fe&thinsp;2</dd></div><div><dt>Charge</dt><dd>+1</dd>");
  expect(ask(e, PRESETS[9]!.input).html).toContain("<mark>!</mark></code><span>byte 21</span>");
  expect(ask(e, "CuSO4.5H2O").html).toContain("<mark>.</mark>");
  expect(ask(e, "C8H18 + O2 -> CO2 + H2O").say).toBe("Balanced: 2 C8H18 + 25 O2 → 16 CO2 + 18 H2O.");
});

test("the timing line reports the measurement, rounded up and never faked", () => {
  expect(timing(null)).toBe("Computed by this same engine when the page was built.");
  expect(timing(0)).toBe("Answered by the Rust engine in this tab within one tick of this browser’s timer.");
  expect(timing(0.1)).toBe("Answered in 0.1 ms by the Rust engine in this tab.");
  expect(timing(0.10000000001)).toBe("Answered in 0.1 ms by the Rust engine in this tab.");
  expect(timing(0.341)).toBe("Answered in 0.35 ms by the Rust engine in this tab.");
  expect(timing(12.01, 2)).toBe("Answered in 12.1 ms by the Rust engine in this tab (2 calls).");
  // Only the engine calls are timed: a clock that ticks once per reading counts one interval per call made.
  let t = 0;
  const clock = () => t++;
  expect(ask(rustAtBuild(), "C9H8O4", clock).ms).toBe(1);
  expect(ask(rustAtBuild(), "C8H18 + O2 -> CO2 + H2O", clock).ms).toBe(1);
});
