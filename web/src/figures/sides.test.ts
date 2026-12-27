import { expect, test } from "bun:test";
import { benchArgs, sides } from "./shared";

test("a charge written after its formula stays with it", () => {
  expect(sides("Fe+2 + MnO4-1 + H+1 -> Fe+3 + Mn+2 + H2O")).toEqual([
    ["Fe+2", "MnO4-1", "H+1"],
    ["Fe+3", "Mn+2", "H2O"],
  ]);
  expect(sides("Zn + 2 H+ -> Zn+2 + H2")).toEqual([["Zn", "2 H+"], ["Zn+2", "H2"]]);
});

test("terms split on a spaced plus, a tight unspaced plus, and a spaced plus before a coefficient", () => {
  expect(sides("C8H18 + O2 -> CO2 + H2O")).toEqual([["C8H18", "O2"], ["CO2", "H2O"]]);
  expect(sides("H2+O2 → H2O")).toEqual([["H2", "O2"], ["H2O"]]);
  expect(sides("H2 + O2 ⟶ H2O")).toEqual([["H2", "O2"], ["H2O"]]);
  expect(sides("N2 + 3 H2 ⇄ 2 NH3")).toEqual([["N2", "3 H2"], ["2 NH3"]]);
  expect(sides("CH3COOH + H2O ↔ CH3COO- + H3O+")).toEqual([["CH3COOH", "H2O"], ["CH3COO-", "H3O+"]]);
  expect(sides("2 H2 + O2 ⇒ 2 H2O")).toEqual([["2 H2", "O2"], ["2 H2O"]]);
  expect(sides("N2 + 3 H2 ⇔ 2 NH3")).toEqual([["N2", "3 H2"], ["2 NH3"]]);
  expect(sides("C6H12O6 = C2H5OH +2CO2")).toEqual([["C6H12O6"], ["C2H5OH", "2CO2"]]);
  expect(sides("Cu+2+Zn -> Cu+Zn+2")).toEqual([["Cu+2", "Zn"], ["Cu", "Zn+2"]]);
  expect(sides("Fe+3+3OH- -> Fe(OH)3")).toEqual([["Fe+3", "3OH-"], ["Fe(OH)3"]]);
});

test("a missing separator cannot turn a charge into a coefficient", () => {
  expect(sides("Zn+2 HCl -> ZnCl2 + H2")).toEqual([["Zn+2 HCl"], ["ZnCl2", "H2"]]);
  expect(sides("H2O -> H+ O2")).toEqual([["H2O"], ["H+ O2"]]);
});

test("the balance bench passes charged species to the engine whole", () => {
  expect(benchArgs("balance", "Fe+2 + Fe+3 -> Fe+3 + Fe+2")).toEqual(["--balance", "Fe+2", "Fe+3", "--to", "Fe+3", "Fe+2"]);
});
