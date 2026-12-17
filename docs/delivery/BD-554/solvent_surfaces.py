"""Read selected LVPP 20.06 neutral GAMESS cavities without redistributing them."""
from collections import defaultdict
from hashlib import sha256
from math import dist, floor, fsum, pi
from pathlib import Path
from zipfile import ZipFile

from thermal_estimates import bounded, check
from thermal_surface import R_AVG

ARCHIVE = "77d3a63870b3efe861a8f05aba60c40d75877b6e976ae92a5f284be1328bd066"
FILES = {"methanol": "METHANOL", "ethanol": "ETHANOL", "1-propanol": "N-PROPANOL",
         "hexane": "N-HEXANE", "octane": "N-OCTANE", "heptane": "N-HEPTANE",
         "2-methylpentane": "2-METHYLPENTANE", "3-methylpentane": "3-METHYLPENTANE",
         "2,2-dimethylbutane": "2,2-DIMETHYLBUTANE", "2,3-dimethylbutane": "2,3-DIMETHYLBUTANE",
         "cyclohexane": "CYCLOHEXANE", "isooctane": "2,2,4-TRIMETHYLPENTANE",
         "benzene": "BENZENE", "toluene": "TOLUENE", "o-xylene": "O-XYLENE"}
CATALOGUE = FILES | {"1-hexene": "1-HEXENE"}


def sites(atoms, alcohol):
    oxygen = [p for k, p in atoms if k == "O"]
    check(len(oxygen) == int(alcohol) and all(k in ("H", "C", "O") for k, _ in atoms),
          "wrong alcohol or hydrocarbon surface")
    types = ["OH-O" if k == "O" else "OH-H" if k == "H" and alcohol and .8 < dist(p, oxygen[0]) < 1.2
             else "other" for k, p in atoms]
    check(types.count("OH-H") == int(alcohol), "ambiguous hydroxyl hydrogen")
    return types


def profile(text, alcohol, spacing=.001):
    import numpy as np

    check(bounded(spacing, 1e-8, .03), "invalid surface charge bin spacing")
    lines = text.splitlines()

    def at(key):
        i, = (i for i, s in enumerate(lines) if key in s)
        return i

    i = at("COORDINATES OF ALL ATOMS ARE (ANGS)")+3
    atoms = []
    while lines[i].strip():
        atom, _, *coords = lines[i].split()
        check(len(coords) == 3, "invalid GAMESS atom")
        atoms.append((atom, tuple(map(float, coords))))
        i += 1
    tags = sites(atoms, alcohol)
    area = float(lines[at("Total surface area of cavity (A**2)")].split()[-1])
    volume = float(lines[at("Total volume of cavity (A**3)")].split()[-1])
    j = at("NPS=")
    n = int(lines[j].split()[-1])
    check("GAMESS TERMINATED NORMALLY" in text and "INFTY" in lines[at("Dielectric Constant")]
          and "(a.u.)" in lines[j+1] and "SIGMA(e/A**2)" in lines[j+1] and 1 <= n <= 2000,
          "wrong cavity units, dielectric or termination")
    rows, labels = [], []
    for k in range(n):
        serial, index, *data = lines[j+2+k].split()
        check(int(serial) == k+1 and 1 <= int(index) <= len(tags) and len(data) == 6, "bad surface segment")
        rows.append(list(map(float, data)))
        labels.append(tags[int(index)-1])
    seg = np.array(rows)
    xyz = seg[:, :3]*.529177210903  # bohr to Å
    charge, areas, sigma = seg[:, 3:].T
    check(np.isfinite(seg).all() and min(areas) > 0 and max(abs(areas*sigma-charge)) <= 1.1e-6
          and abs(area-fsum(areas)) < .006, "surface charge or area mismatch")
    # Average adjacent patches in physical distance, keeping the site
    # classification of the receiving patch. Area and charge are in Å² and e.
    s2 = areas/pi
    scales = s2+R_AVG**2
    d2 = sum((c[:, None]-c)**2 for c in xyz.T)
    weights = np.exp(-3.57*d2/scales)*(s2/scales)
    smoothed = (weights @ sigma)/weights.sum(axis=1)
    bins = defaultdict(float)
    for tag, a, s in zip(labels, areas, smoothed, strict=True):
        slot = floor(s/spacing)
        fraction = s/spacing-slot
        for edge, part in ((slot, 1-fraction), (slot+1, fraction)):
            bins[tag, edge] += float(a*part)
    return dict(volume_A3=volume, bins=[[tag, round(index*spacing, 8), round(a, 9)]
                for (tag, index), a in sorted(bins.items()) if round(a, 9) > 0])


def profiles(spacing=.001, *, names=FILES):
    check(names and all(k in CATALOGUE for k in names), "unknown surface identity")
    path = Path("quarantine/HF_TZVP.zip")
    with path.open("rb") as stream:
        check(sha256(stream.read()).hexdigest() == ARCHIVE, "wrong LVPP archive")
        with ZipFile(stream) as archive:
            return {k: profile(archive.read(CATALOGUE[k]+".gout").decode("ascii"),
                               k in ("methanol", "ethanol", "1-propanol"), spacing)
                    for k in names}
