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

test("a pasted formula stays refused and offers the same chemistry in plain characters", () => {
  const e = rustAtBuild();
  for (const [typed, plain] of [
    ["H₂O", "H2O"], ["C₆H₁₂O₆", "C6H12O6"], ["Al₂(SO₄)₃", "Al2(SO4)3"], ["C16H34\u200b", "C16H34"],
    ["CuSO₄·5H₂O", "CuSO4·5H2O"], ["CuSO₄ · 5 H₂O", "CuSO4·5H2O"], ["CuSO4•5H2O", "CuSO4·5H2O"], ["CuSO4⋅5H2O", "CuSO4·5H2O"],
    ["CuSO4*5H2O", "CuSO4·5H2O"], ["CuSO4.5H2O", "CuSO4·5H2O"], ["CuSO4 5H2O", "CuSO4·5H2O"], ["LiOH.H2O", "LiOH·H2O"],
    ["Fe³⁺", "Fe+3"], ["Na⁺", "Na+"], ["NH₄⁺", "NH4+"], ["Ca++", "Ca+2"], ["[Fe(CN)₆]³⁻", "[Fe(CN)6]-3"],
    ...["SO₄²⁻", "SO₄²−", "SO₄2-", "SO4^2-", "SO4 2-", "SO4--", "SO_4^{2-}"].map(s => [s, "SO4-2"]),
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
  for (const text of ["", "TDI", "HDI", "D5", "La₁.₈₅Sr₀.₁₅CuO₄", "Fe1.5O2", "C16H34O0.5", "(CH₂)ₙ", "SO₄42-", "H₂ + O₂ →",
    "CC(=O)Oc1ccccc1C(=O)O!", "H2 + O2 -> H2O + H2O2", ...PRESETS.map(p => p.input), "[Ca++]", "C2-NO2", "Fe2+"])
    expect(ask(e, text).offer, text).toBeUndefined();
  expect(detect("c6h12o6").note).toBe("Element symbols start with a capital letter, as in H2O.");
  expect(detect("c1ccccc1").note).toBeUndefined();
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

test("choose an ion or keep the count before solving or checking either side", () => {
  const e = rustAtBuild();
  for (const [word, ion, count] of [
    ["Fe2+", "Fe+2", "Fe2+1"], ["SO42-", "SO4-2", "SO42-1"],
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
  expect(ask(e, "Fe2++Ce4+->Fe3++Ce3+").calls).toBe(0);
  expect(ask(e, "Fe+2 + Ce+4 -> Fe+3 + Ce+3").say).toBe("Balanced: Fe+2 + Ce+4 → Fe+3 + Ce+3.");
  expect(ask(e, "Fe2+1 + Ce4+1 -> Fe3+1 + Ce3+1").say).toBe("Balanced: 3 Fe2+1 + 3 Ce4+1 → 2 Fe3+1 + 4 Ce3+1.");
});

test("a charge edit targets one complete term, skipping occurrences in other species", () => {
  const text = "  2NaFe2+  + 1/2 Fe2+ → Fe2+1 + 2Fe2+";
  const parsed = detect(text);
  const [lo, hi] = chargeRange(text, [...parsed.reactants, ...parsed.products], parsed.charge!.word)!;
  expect(text.slice(0, lo) + parsed.charge!.ion + text.slice(hi)).toBe("  2NaFe2+  + 1/2 Fe+2 → Fe2+1 + 2Fe2+");
  expect(chargeRange(text, ["missing", "Fe2+"], "Fe2+")).toBeUndefined();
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
