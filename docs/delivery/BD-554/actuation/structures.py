"""Fixed Rust graph checks and common MMFF94 geometry protocol for both structure screens."""
import math

from rdkit import Chem
from rdkit.Chem import AllChem


def check(condition, message):
    if not condition:
        raise ValueError(message)


def graph(record):
    """Rebuild the Rust graph independently, including explicit H counts and bond orders."""
    builder = Chem.RWMol()
    for item in record["atoms"]:
        check(item["iso"] is None and item["q"] == 0, "non-neutral or marked atom")
        atom = Chem.Atom(item["el"])
        atom.SetNoImplicit(True)
        atom.SetNumExplicitHs(item["h"])
        builder.AddAtom(atom)
    bond = Chem.BondType
    for edge in record["bonds"]:
        order = bond.AROMATIC if edge["aromatic"] else {
            1: bond.SINGLE, 2: bond.DOUBLE, 3: bond.TRIPLE
        }[edge["o"]]
        builder.AddBond(edge["a"], edge["b"], order)
    graph = builder.GetMol()
    Chem.SanitizeMol(graph)
    original = Chem.MolFromSmiles(record["smiles"])
    expected = Chem.MolToSmiles(original)
    check(Chem.MolToSmiles(graph) == expected == Chem.MolToSmiles(Chem.MolFromSmiles(record["canonical"])),
          "RDKit and Rust disagree on the graph")
    return Chem.AddHs(original)


def monomer(record):
    """Choose the lowest of twelve deterministic starts on the checked graph."""
    mol = graph(record)
    options = AllChem.ETKDGv3()
    options.randomSeed = 81523
    options.numThreads = 1
    ids = list(AllChem.EmbedMultipleConfs(mol, numConfs=12, params=options))
    check(len(ids) == 12 and AllChem.MMFFHasAllMoleculeParams(mol), "missing geometry or MMFF terms")
    energies = AllChem.MMFFOptimizeMoleculeConfs(mol, numThreads=1, maxIters=1000, mmffVariant="MMFF94")
    values = [(e, i) for i, (flag, e) in zip(ids, energies, strict=True) if flag == 0 and math.isfinite(e)]
    check(bool(values), "no minimized conformer")
    energy, index = min(values)
    symbols = [a.GetSymbol() for a in mol.GetAtoms()]
    xyz = mol.GetConformer(index).GetPositions()
    xyz -= xyz[:mol.GetNumHeavyAtoms()].mean(axis=0)
    return mol, index, symbols, xyz, {"conformer": index, "converged_starts": len(values), "mmff_kcal_mol": energy}
