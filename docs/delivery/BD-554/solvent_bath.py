"""Naphthalene at 25 C. Never read a saturation composition in the primary forecast."""
from decimal import Decimal
from fractions import Fraction
from hashlib import sha256
from html import unescape
from math import log
from pathlib import Path
import re
from statistics import mean
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import solvent_transfer as transfer
from solvent_transfer import nap, trial, MODELS
from thermal_activity import solute_solubility, solute_bath, solubility_order, _out
from thermal_estimates import DomainError, check, report

SOURCE = "ef2020c80dc46cdbb2d6e23b1a8012a378684dbe40bfe7d419e4ba71ba53b637"
PRINT = "95b3a15e696b54f4f74ec1dfe6ab72d5b56629165bbb9008ab59c4bb73ae9443"
# One-based PDF pages, then electronic IDs in the order of 25 C rows.
# On page 160 the second row is from Mahieu rather than Chang.
PAGES = {114: [93, 94], 117: [98], 118: [100, 101], 121: [105], 123: [109],
         130: [121], 131: [123], 135: [128, 129], 160: [165, None], 180: [200],
         182: [203], 187: [210], 189: [214]}
PANEL = {
    "Heric": {93: "hexane", 101: "hexadecane", 105: "cyclohexane", 121: "benzene", 128: "toluene"},
    "Chang": {94: "hexane", 98: "heptane", 100: "octane", 109: "cyclohexane", 123: "benzene",
              129: "toluene", 165: "chloroform"},
    "Dickhut": {200: "ethanol", 203: "1-propanol", 210: "1-butanol", 214: "1-pentanol"},
}
ROWS = {k: name for series in PANEL.values() for k, name in series.items()}
CAS = {"hexane": "110-54-3", "heptane": "142-82-5", "octane": "111-65-9", "hexadecane": "544-76-3",
       "cyclohexane": "110-82-7", "benzene": "71-43-2", "toluene": "108-88-3", "chloroform": "67-66-3",
       "ethanol": "64-17-5", "1-propanol": "71-23-8", "1-butanol": "71-36-3", "1-pentanol": "71-41-0"}
SOLUTE = "naphthalene"
T = 298.15
P = 101325


def records():
    # Bind the entire record through methods, materials and precision.
    # ASP.NET state and request-specific scripts change between requests.
    blocks = []
    for k in sorted(ROWS):
        text = Path(f"quarantine/59_{k}.html").read_text(encoding="utf-8")
        start = 'id="MainContentPlaceHolder_lbl_compValue"'
        stop = 'id="MainContentPlaceHolder_lbl_RefValue"'
        check(text.count(start) == text.count(stop) == 1, "ambiguous SDS record")
        blocks.append([k, text[text.index(start):text.index(stop)]])
    check(sha256(trial.encode(blocks)).hexdigest() == SOURCE, "SDS record digest mismatch")
    return dict(blocks)


def cells(block, name):
    value, = re.findall(f'id="MainContentPlaceHolder_lbl_{name}">(.*?)</span>', block, re.S)
    return " ".join(unescape(re.sub("<[^>]+>", " ", value)).split())


def read_row(block, author, solvent):
    # Return the two electronic columns in header order. The component
    # list disagrees with the printed numbering. Audit both explicitly.
    labels = cells(block, "compValue")
    check(labels.startswith("(1) ") and "(2) Naphthalene;" in labels
          and re.findall(r"\[([0-9-]+)\]", labels) == [CAS[solvent], "91-20-3"]
          and cells(block, "MeasValue").startswith(author+","),
          "different SDS compounds or source")
    fields = cells(block, "Table").split()
    check(len(fields) == 12 and fields[:-2] == "t/°C Mole Fraction x 1 Mole Fraction x 2 25.0".split(),
          "expected two mole fractions at 25 C")
    return fields[-2:]


def project():
    # All sixteen conditions were fixed by the design. No target file is
    # needed to regenerate the locked projection or predictions.
    pure = nap.paper(nap.PURE, trial.SOURCES[nap.PURE][0])
    molecule, = [c for c in pure["Compound"] if c["RegNum"]["nOrgNum"] == 1]
    check(molecule["sStandardInChIKey"] == nap.SPECIES[1][1]+"-UHFFFAOYSA-N", "wrong pure crystal")
    fusion, steps, _ = nap.physics.pure_path([g for g in pure["PureOrMixtureData"] if trial.ids(g) == (1,)])
    check(not steps, "unexpected crystal step")
    params = transfer.tables()
    from crystal_score import activity_inputs
    extra = activity_inputs(dict(CH3="[1]CH2", CH2="[1]CH2", ACH="[3]ACH", AC="[3]ACH",
                                 ACCH3="[4]ACCH2", OH="[5]OH"))
    original = params["original"]
    original["subgroups"].update(extra["subgroups"])
    for k, values in extra["interaction_K"].items():
        original["interaction_K"].setdefault(k, {}).update(values)
    return dict(solvents=sorted(set(ROWS.values())), T_K=T, pressure_Pa=P,
                tm_K=fusion["transition_K"], fusion_J_mol=fusion["transition_J_mol"], parameters=params)


def counts(model):
    result = {SOLUTE: nap.SPECIES[1][3], "benzene": {"ACH": 6}, "toluene": nap.SPECIES[4][3],
              "cyclohexane": {"CY-CH2" if model == "dortmund" else "CH2": 6}, "chloroform": {"CHCL3": 1}}
    for n, name in ((6, "hexane"), (7, "heptane"), (8, "octane"), (16, "hexadecane")):
        result[name] = {"CH3": 2, "CH2": n-2}
    for n, name in enumerate(("ethanol", "1-propanol", "1-butanol", "1-pentanol"), 2):
        result[name] = {"CH3": 1, "CH2": n-1, "OH (P)" if model == "dortmund" else "OH": 1}
    return result


def forecast(inputs, solvent, arm, reference=None):
    names = [SOLUTE, solvent]
    args = dict(tm_K=inputs["tm_K"], fusion_J_mol=inputs["fusion_J_mol"])
    if reference is not None:
        args = dict(reference=reference)
        names.append(reference["solvent"])
    if arm != "ideal":
        inventory = counts(arm)
        args.update(counts={k: inventory[k] for k in names}, parameters=inputs["parameters"][arm])
    try:
        out = solute_solubility(names[:2], inputs["pressure_Pa"], inputs["T_K"], **args)
        return dict(x=round(out["x_first"], 12))
    except DomainError as error:
        return dict(refusal=error.detail)


def predict(inputs):
    check(inputs["solvents"] == sorted(CAS) and inputs["T_K"] == T and inputs["pressure_Pa"] == P,
          "changed bath projection")
    return report(predictions={arm: {k: forecast(inputs, k, arm) for k in inputs["solvents"]} for arm in MODELS},
                  basis="Solute mole fraction from separate pure measurements and constant fusion heat. "
                        "Assume near-ambient pressure, one pure solid and a homogeneous binary liquid.")


INPUTS = "c5f352483fcac435a7c4919e480cc3f07536cbfa46e378215708949715f70a42"
FORECAST = "01dcc106c57fc1fced68e94baf462637f7a1186dea0da7f4c66fb714fc2fb01a"


def printed_rows(pages):
    result = {}
    for page, ids in PAGES.items():
        rows = []
        for line in pages[page-1].splitlines():
            # The scan sometimes separates digits or reads decimal commas.
            clean = "".join(line.split()).replace(",", ".")
            match = re.fullmatch(r"25\.0(0\.\d{3,4})(0\.\d{3,4})", clean)
            if match:
                rows.append(tuple(map(Decimal, match.groups())))
        check(len(rows) == len(ids), f"unexpected SDS table layout on PDF page {page}",
              "Check the original scan and pdftotext -layout output.")
        for k, (solvent, solute) in zip(ids, rows, strict=True):
            if k is not None:
                check(k not in result and 0 < solute < 1 and solvent+solute == 1,
                      "duplicate or noncomplementary printed fractions")
                result[k] = solute
    check(result.keys() == ROWS.keys(), "missing printed solubility")
    return result


def measurements():
    raw = Path("quarantine/SDS-59.pdf").read_bytes()
    check(sha256(raw).hexdigest() == PRINT, "SDS print digest mismatch")
    text = subprocess.run(["pdftotext", "-layout", "-", "-"], input=raw, check=True,
                          stdout=subprocess.PIPE, timeout=60).stdout.decode("utf-8")
    return printed_rows(text.split("\f"))


def compare_numbering(blocks, printed):
    literal = {}
    for author, series in PANEL.items():
        for k, name in series.items():
            x1, x2 = map(Decimal, read_row(blocks[k], author, name))
            check(x1 == printed[k] and x2 == 1-printed[k] and x1 != x2,
                  "SDS electronic and print columns do not match the audited convention")
            literal[k] = x2
    return literal


def metrics(observed, guesses):
    check(guesses.keys() == observed.keys(), "incomplete bath forecast")
    errors = {}
    hits = 0
    for k, row in guesses.items():
        check(row.keys() in ({"x"}, {"refusal"}), "ambiguous solubility prediction")
        if "x" in row:
            value = Decimal(str(row["x"]))
            check(0 < value < 1, "invalid solubility prediction")
            actual = observed[k]
            errors[k] = abs(log(float(value/actual)))
            # The inclusive multiplicative cutoff is exact for either direction.
            hits += 5*max(actual, value) <= 6*min(actual, value)
    return dict(n=len(observed), predicted=len(errors), within_factor_1_20=hits,
                covered_mean_abs_log=mean(errors.values()) if errors else None)


def primary_scores(observed, predictions):
    check(observed.keys() == ROWS.keys() and predictions.keys() == set(MODELS), "changed SDS coverage")
    forecasts = {a: {k: predictions[a][s] for k, s in ROWS.items()} for a in MODELS}
    shared = {k: observed[k] for k in ROWS if all("x" in forecasts[a][k] for a in MODELS)}
    scores = {}
    for arm, guesses in forecasts.items():
        by_solvent = {}
        for solvent in sorted(CAS):
            samples = {k: x for k, x in shared.items() if ROWS[k] == solvent}
            if samples:
                by_solvent[solvent] = metrics(samples, {k: guesses[k] for k in samples})["covered_mean_abs_log"]
        scores[arm] = dict(metrics(observed, guesses), shared_rows=len(shared),
                           shared_mean_abs_log=metrics(shared, {k: guesses[k] for k in shared})["covered_mean_abs_log"],
                           shared_solvents=len(by_solvent),
                           equal_solvent_mean_abs_log=mean(by_solvent.values()) if by_solvent else None)
    d = scores["dortmund"]
    d["passed"] = (d["predicted"] == len(ROWS) and d["within_factor_1_20"] >= 13
                   and d["covered_mean_abs_log"] <= log(1.2) and bool(shared)
                   and all(d[m] < scores[a][m] for a in ("original", "ideal")
                           for m in ("shared_mean_abs_log", "equal_solvent_mean_abs_log")))
    for k, sign in ((98, 1), (200, -1)):
        row = forecasts["dortmund"][k]
        d[ROWS[k]+"_direction_hit"] = "x" in row and sign*(Decimal(str(row["x"]))-observed[k]) > 0
    return scores


def transfers(inputs, observed, arm):
    # The predictor sees the reference solubility only. Give each
    # publication its own crystal, then pair every distinct solvent.
    guesses = {}
    for series in PANEL.values():
        for i, source in series.items():
            ref = dict(solvent=source, x_first=float(observed[i]))
            for j, target in series.items():
                if i != j:
                    guesses[i, j] = forecast(inputs, target, arm, ref)
    return guesses


def windows(author, series, observed, stress):
    def interval(v, e):
        return _out((Fraction(v-e), Fraction(v+e)))

    rows = []
    for k, name in series.items():
        value = observed[k]
        dx = {"Heric": Decimal(".0005"), "Chang": value*Decimal(".02"), "Dickhut": value*Decimal(".05")}[author]
        dx += Decimal(5).scaleb(value.as_tuple().exponent-1)
        dt = Decimal(0)
        if stress:
            dx += Decimal(".001")
            dt = Decimal(".05" if author == "Dickhut" else ".01" if author == "Heric" or k == 94 else ".1")
        temp = Decimal("298.15")
        rows.append(dict(solvent=name, x_solute=interval(value, dx), temperature_K=interval(temp, dt)))
    return rows


def compatibility(inputs, observed, arm, stress):
    opts = {} if arm == "ideal" else dict(counts=counts(arm), parameters=inputs["parameters"][arm])
    groups = {a: windows(a, series, observed, stress) for a, series in PANEL.items()}
    groups["pooled"] = [row for rows in groups.values() for row in rows]
    summary = {}
    for name, panel in groups.items():
        # Outward conversion of the exact decimal bath can add a fraction
        # of an ulp. Use the heat ceiling for that tiny interval as well.
        out = solute_bath(SOLUTE, P, T, panel, heat_upper_J_mol=40000, **opts)
        keys = list(ROWS if name == "pooled" else PANEL[name])
        summary[name] = dict(n=len(keys), ceiling=out["maximum_possible_hits_upper_bound"],
                             gap_lower_J_mol=out["potential_gap_lower_J_mol"],
                             conflict=[keys[i] for i in out["conflicting_rows"]])
    return summary


def cross_study():
    """Post-reveal comparison at overlapping solvents. No group parameters or pure card."""
    observed = measurements()
    doc = nap.paper(nap.DOI, nap.SOURCE)
    ids = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    check(all(ids[k] == value[1]+"-UHFFFAOYSA-N" for k, value in nap.SPECIES.items()),
          "different solvent identities")
    newer = {}
    for (n, x), (group, point) in nap.rows(doc).items():
        var, = group["Variable"]
        raw, = point["VariableValue"]
        check(var["VariableID"]["RegNum"]["nOrgNum"] == 1 and float(raw["nVarValue"]) == x,
              "expected naphthalene mole fraction")
        v = Fraction(raw["nVarValue"])
        dx = Fraction(1, 1000)
        newer.setdefault(nap.SPECIES[n-1][0], []).append(
            dict(temperature_K=nap.physics.band(group, point), x_first=_out((v-dx, v+dx))))
    results = {}
    for author, series in PANEL.items():
        for k, row in zip(series, windows(author, series, observed, True), strict=True):
            solvent = row["solvent"]
            if solvent not in newer:
                continue
            first = dict(temperature_K=row["temperature_K"], x_first=row["x_solute"])
            data = [first, *newer[solvent]]
            panels = {}
            for name, padding in (("expanded", 0), ("plus_3_K_each", 3)):
                test = [dict(item, temperature_K=_out((Fraction(lo)-padding, Fraction(hi)+padding)))
                        for item in data for lo, hi in [item["temperature_K"]]]
                out = solubility_order([SOLUTE, solvent], 101000, test)
                panels[name] = {key: out[key] for key in ("conflicting_pairs", "minimum_misses_lower_bound",
                                                          "temperature_K", "x_first")}
            results[str(k)] = dict(solvent=solvent, newer_rows=len(data)-1, **panels)
    check(len(results) == 5, "changed common solvents")
    return report(source=nap.DOI, print_sha256=PRINT, panels=results,
                  basis="Post-reveal. Row zero is the SDS record. Positive ranks are Cui rows "
                        "in increasing naphthalene fraction. Assume common near-atmospheric pressure, "
                        "one stable increasing branch and an extra 0.001 mole fraction on both sources.")


def evaluate(*, audit=False):
    inputs = transfer.score.locked(project(), INPUTS)
    predictions = transfer.score.locked(predict(inputs), FORECAST)["predictions"]
    observed = measurements()
    if audit:
        literal = compare_numbering(records(), observed)
        return report(source_sha256=SOURCE, print_sha256=PRINT, forecast_sha256=FORECAST,
                      conflicts=sorted(literal), literal_x2=primary_scores(literal, predictions),
                      printed_x1=primary_scores(observed, predictions),
                      basis="The electronic component list calls naphthalene component 2. "
                            "The original printed tables identify it as component 1. "
                            "The original x2 reading failed the interval check. Both scores retained.")
    paired = {}
    bounds = {}
    for arm in MODELS:
        guesses = transfers(inputs, observed, arm)
        check(len(guesses) == 74, "incomplete solvent contrast panel")
        paired[arm] = metrics({ij: observed[ij[1]] for ij in guesses}, guesses)
        bounds[arm] = dict(common=compatibility(inputs, observed, arm, False),
                           stress=compatibility(inputs, observed, arm, True))
    return report(source="IUPAC SDS 59, printed x1", source_sha256=PRINT, projection_sha256=INPUTS,
                  forecast_sha256=FORECAST, primary=primary_scores(observed, predictions),
                  conditional=paired, compatibility=bounds,
                  basis="Local masking. Reference transfers reuse data and require the same pure solid. "
                        "Grouped by publication. No external custody, phase verification or training exclusion.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = project()
    elif mode == "predict":
        result = predict(trial.melt_window.document(sys.stdin))
    elif mode in ("score", "audit"):
        result = evaluate(audit=mode == "audit")
    elif mode == "compare":
        result = cross_study()
    else:
        raise SystemExit("expected project, predict, score, audit or compare")
    sys.stdout.buffer.write(trial.encode(result))
