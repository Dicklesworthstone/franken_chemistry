"""Score both locks, then diagnose (without refitting either lock) a shared liquid potential."""
import json
import re
import subprocess
import sys
from hashlib import sha256
from hmac import compare_digest
from itertools import combinations
from math import log, prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import excess
import external
import phase
import pure
import records
from phase import R, check

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from thermal_estimates import DomainError

HERE = Path(__file__).resolve().parent
PINS = {"before.sha256": "cf9e52e7d1d0a9085e84eb3f77f0fcfe93a5ce5d0a2daacfa3639511e2182898",
        "four.sha256": "f0378d424b6796067792fde9789bfd5286272237bb135e4c127d2f52f0dae2bb"}


def verify(file, pin):
    raw = file.read_bytes()
    check(compare_digest(sha256(raw).hexdigest(), pin), "changed "+file.name,
          "Review source provenance and reproduce the original locked inputs.")
    return raw


def locks(q, folder):
    for name, pin in PINS.items():
        for line in verify(HERE/name, pin).decode().splitlines():
            digest, file = line.split()
            verify((folder if file.endswith(".json") else HERE)/file, digest)
    out = []
    for file, fn in (("forecast.json", external.forecast), ("four.json", pure.forecast)):
        data = json.loads((folder/file).read_bytes())
        check(fn(q) == data, "forecast drift")
        out.append(data["systems"])
    return out


def reference(key, t, mass):
    check(len(key) == len(mass) and all(v > 0 for v in mass) and abs(sum(mass)-100) < 1e-8,
          "incomplete reported composition")
    amounts = [v/records.molar_mass(k) for k, v in zip(key, mass, strict=True)]
    return {"C": t, "x": [v/sum(amounts) for v in amounts]}


def binary(directory):
    raw = (directory/"binary.html").read_text()
    check("S0044453720020028" in raw, "wrong publication")
    out = {}
    for row in re.findall(r"<tr[^>]*>(.*?)</tr>", raw, re.DOTALL):
        cols = [re.sub(r"<[^>]*>", "", s).strip() for s in re.findall(r"<td[^>]*>(.*?)</td>", row, re.DOTALL)]
        if len(cols) != 11 or not re.fullmatch(r".+\(е[1-6]\)", cols[0]):
            continue
        parts = {k: (float(w), float(x)) for k, w, x in zip("LANT", cols[1:9:2], cols[2:9:2], strict=True)
                 if w != "–"}
        key = "".join(sorted(parts))
        check(len(key) == 2 and key not in out and abs(float(cols[10])-273.15-float(cols[9])) < .1,
              "invalid binary row")
        out[key] = reference(key, float(cols[9]), [parts[k][0] for k in key])
        check(max(abs(x-parts[k][1]/100) for k, x in zip(key, out[key]["x"], strict=True)) < .001,
              "mass and mole columns disagree")
    check(set(out) == {"AL", "AN", "AT", "LN", "LT", "NT"}, "missing binary")
    return out


def saratov(q):
    doc = q/"sgu.pdf"
    verify(doc, "28c8b00563695b387238e61d7d3cb9f2f9971c1a64f659efa9783d40ab4da523")
    pages = subprocess.run(["pdftotext", "-layout", str(doc), "-"], check=True, text=True,
                           capture_output=True, timeout=15).stdout.replace(",", ".").split("\f")
    # Binaries in Table 2. Column order N, L, T. Ternary from the English abstract.
    rows = {}
    for row in pages[1].split("Таблица 2")[1].splitlines():
        if not re.match(r"\s*(АзК|СебК)\s+–", row):
            continue
        fields = row.split()[-4:]
        parts = {k: float(v) for k, v in zip("NLT", fields[:3], strict=True) if v != "‒"}
        key = "".join(sorted(parts))
        check(key not in rows, "duplicate pair")
        rows[key] = reference(key, float(fields[-1]), [parts[k] for k in key])
    abstract = pages[0].split("containing azelaic acid")[1]
    values = re.findall(r"(\d+\.\d+) wt %", abstract)
    n, l, t = map(float, values)
    temp, = re.findall(r"system is (\d+\.\d+) °C", abstract)
    heat, = re.findall(r"(\d+) ± (\d+) Дж/г", pages[3])
    rows["LNT"] = reference("LNT", float(temp), [l, n, t])
    rows["LNT"]["heat"] = list(map(float, heat))
    check(set(rows) == set(external.SETS), "missing eutectic")
    return rows


def other(q):
    text = re.sub("<[^>]*>", " ", (q/"paper4.html").read_text())
    check("S0036024418050199" in text, "wrong four-component paper")
    part = text.split("The determined eutectic composition is")[-1]
    acids = re.findall(r"(\w+) acid, (\d+\.\d+) wt %", part)
    check([k for k, _ in acids] == ["pentanedioic", "hexanedioic", "nonanedioic", "decanedioic"],
          "unresolved mass basis")
    l, a, n, t = [float(m) for _, m in acids]
    temp, = re.findall(r"melting point of the eutectic mixture is (\d+\.\d+)°C", part)
    four = reference("ALNT", float(temp), [a, l, n, t])
    # Separate, manually transcribed 2015 study. Keep this input out of Git.
    ant = json.loads(verify(q/"ant.json", "fdccfdc6d90a41cc47683420fbec339611d9f7b3bbc225b97ba6244195cc2620"))
    ternary = reference("ANT", ant["ANT"][0], ant["ANT"][1:])
    ternary["heat"] = ant["fusion_J_g"]
    return four, ternary, reference("AN", ant["AN"][0], ant["AN"][1:])


def compare(pred, obs):
    dt = pred["C"]-obs["C"]
    dx = max(abs(a-b) for a, b in zip(pred["x"], obs["x"], strict=True))
    result = {"dT_K": dt, "max_dx": dx, "temperature_hit": abs(dt) <= 3, "composition_hit": dx <= .05}
    if "ideal_fusion_J_g" in pred and "heat" in obs:
        y, tol = obs["heat"]
        result["dH_J_g"] = pred["ideal_fusion_J_g"]-y
        result["heat_hit"] = abs(result["dH_J_g"]) <= tol
    return result


def residuals(phases, pairs, key, observed):
    terms = {}
    for i, j in combinations(range(len(key)), 2):
        ab = key[i]+key[j]
        row = pairs[ab]
        terms[i, j] = excess.interaction(ab, phases, row["C"]+273.15, row["x"])
    t, x = observed["C"]+273.15, observed["x"]
    lg = excess.potential(x, terms)[1]
    residual = [phases[k].log_sat(t)-log(z)-g for k, z, g in zip(key, x, lg, strict=True)]
    # For an added dimensionless c * product(x), partial molar changes must
    # equal c * product(x) * (1/x_i + 1 - n), with the SAME c for every component.
    return {"missing_J_mol": [r*R*t for r in residual],
            "required_product_coefficients": [r/(prod(x)*(1/z+1-len(x))) for r, z in zip(residual, x, strict=True)]}


def ordering(cold, warm):
    """Necessary ideal-mixture condition for the common final species, sebacic acid."""
    check(cold["C"] < warm["C"], "check temperatures")
    ratio = warm["x"][-1]/cold["x"][-1]
    if ratio <= 1:
        return phase.report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", upper_gamma_cold_over_warm=ratio,
                            cause="Nominal common-component saturation falls on warming.",
                            fix="Measure matched-lot liquid compositions, phase identities and reversibility.")
    return phase.report(upper_gamma_cold_over_warm=ratio)


def audit(q, folder):
    first, second = locks(q, folder)
    ternary = saratov(q)
    pairs = binary(q)
    four, ant, alternate = other(q)
    for key in ("LN", "LT", "NT"):
        check(ternary[key] == pairs[key], "conflicting repeated binary")
    observations = {**pairs, "LNT": ternary["LNT"], "ANT": ant, "ALNT": four}
    phases = excess.path({**pure.project(q, records.LINEAR), **pure.project(q, "je400686f")}, records.transitions(q))
    corrected = {k: excess.extrapolate(phases, pairs, k) for k in second}
    for k in pairs:
        r = compare(corrected[k], pairs[k])
        check(abs(r["dT_K"]) < 1e-7 and r["max_dx"] < 1e-9, "binary reconstruction failed")
    alt = {**pairs, "AN": alternate}
    sensitivity = {}
    for k in ("ANT", "ALNT"):
        try:
            sensitivity[k] = compare(excess.extrapolate(phases, alt, k), observations[k])
        except DomainError as err:
            sensitivity[k] = err.detail
    return phase.report(first={k: {a: compare(p, ternary[k]) for a, p in arms.items()} for k, arms in first.items()},
                        second={k: {a: compare(p, observations[k]) for a, p in second[k].items()}
                                for k in observations}, unavailable=sorted(set(second)-observations.keys()),
                        alternate_AN=compare(second["AN"]["path"], alternate),
                        post_reveal={"binary_fit": sorted(pairs), "calculated": corrected,
                                     "multicomponent": {k: compare(corrected[k], observations[k])
                                                        for k in ("ANT", "LNT", "ALNT")},
                                     "alternate_binary_input": sensitivity,
                                     "closure": residuals(phases, pairs, "ALNT", four),
                                     "common_sebacic": ordering(four, ternary["LNT"])})


if __name__ == "__main__":
    result = audit(Path(sys.argv[1]), Path(sys.argv[2]))
    with Path(sys.argv[3]).open("x") as f:
        json.dump(result, f, sort_keys=True, allow_nan=False)
        f.write("\n")
