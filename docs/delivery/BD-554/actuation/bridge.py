"""Q12. Generate and replay a single-frequency mechanical equivalent in FrankenSim.

All binary ledgers and logs stay in an entirely new scratch directory.
"""
import argparse
import cmath
import hashlib
import json
import math
import os
from pathlib import Path
import runpy
import sqlite3
import subprocess
import sys

HERE = Path(__file__).resolve().parent
tasks = runpy.run_path(str(HERE / "tasks.py"))
cluster, strip = tasks["cluster"], tasks["strip"]
check = cluster["check"]
MASS = 0.008974609053497942
DAMPING = .005 / .09**2
PACK = "examples/assemblies/packs/steel-music-wire-heptonstall-ligo-p1400229.fsmcdpk"


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def equivalent(response):
    """Eliminate tendon force and active strain at one frequency. Reference at the strip."""
    freq = response["hz"]
    omega = 2*math.pi*freq
    c = complex(*response["compliance_Pa_inv"])
    d = complex(*response["d_pm_V"])*1.e-12
    length, section, g = .05, 1.e-4, strip["G"]
    normalized = 1 + c*tasks["RETURN"]
    series = g/(length*strip["SERIES"]) + c*g/(normalized*section*strip["ETA"])
    force = d * cluster["drive"]["AMP"] / (normalized*series)
    spring = 1/(length*g*series)
    stiffness = strip["LOADED"] + spring.real
    damping = DAMPING + spring.imag/omega
    check(stiffness > 0 and damping > 0 and abs(force) > 0, "unsupported mechanical equivalent")
    amplitude = abs(force)
    phase = -math.pi/2 + cmath.phase(force)
    amp = amplitude/math.hypot(stiffness-MASS*omega**2, omega*damping)
    return dict(gap_A=response["gap_A"], modulus_MPa=response["Y_MPa"], stiffness_N_m=stiffness,
                damping_Ns_m=damping, amplitude_N=amplitude, phase_rad=phase, hz=freq,
                continuous_range_mm=2000*amp, continuous_trough_mm=1000*(amplitude/stiffness-amp))


def settings(data):
    record = data["records"][0]
    material = {}
    for gap, young, name in [(10, 15.e6, "reference"), (8, 15.e6, "close"),
                             (8, tasks["budget"]()["phantom_scale_MPa"]*1.e6, "soft")]:
        pair = next(p for p in record["pairs"] if p["axis"] == "v" and p["spacing_A"] == gap)
        material[name] = equivalent(cluster["response"](record, pair, modulus=young))
    return [(name, material[source], rate) for name, source, rate in
            [("reference", "reference", 4000), ("fine", "reference", 8000),
             ("close", "close", 4000), ("soft", "soft", 4000)]]


def assembly(name, eq, rate):
    return f"""; Conditional equivalent for one harmonic in a bilateral fixture. No material admission.
; N2-2,3-CN, three gated sites, v row, {eq["gap_A"]} A, {eq["modulus_MPa"]:.9g} MPa.
; Steel is a mass surrogate. The source supplies an assumed offset and harmonic force.
(assembly "rotor_{name}"
  (version 1) (units "SI") (seed 0x24)
  (versions (constellation "2026-07") (workspace "quiet-muscles-v1"))
  (budget (wall 45s) (mem 128MiB))
  (capability :cores 1cores :mem 128MiB :wall 45s :ops (assembly.*))
  (reference-state unloaded) (environment earth-lab-air)
  (time-plan :horizon 0.5s :dt {1/rate}s :sample-rate {rate}Hz)
  (part "index" :kind rigid-body :geometry (box 0.01m 0.01m 0.0115059090429m)
    :material "steel-music-wire-ligo-p1400229" :query-temp 293.15K
    :physics (mechanics) :fidelity lumped)
  (joint "support" :kind prismatic :parent root :child "index"
    :axis (1.0 0.0 0.0) :damping {eq["damping_Ns_m"]}N*s/m :stiffness {eq["stiffness_N_m"]}N/m)
  (source "projection" :part "index" :port "mechanics"
    :history (harmonic :amplitude {eq["amplitude_N"]}N :frequency {eq["hz"]}Hz
      :phase {eq["phase_rad"]} :offset {eq["amplitude_N"]}N))
  (probe "travel" :kind field-quantity :target "index"
    :quantity "position" :dims (1 0 0 0 0 0) :sample-rate {rate}Hz)
  (probe "speed" :kind field-quantity :target "index"
    :quantity "velocity" :dims (1 0 -1 0 0 0) :sample-rate {rate}Hz)
)
"""


def probes(ledger, rate):
    db = sqlite3.connect(ledger.resolve().as_uri()+"?mode=ro", uri=True)
    try:
        def artifact(kind):
            (blob,) = db.execute("SELECT bytes FROM artifacts WHERE kind=?", (kind,)).fetchone()
            return json.loads(blob)
        t = artifact("assembly-run-trace")["times_s"]
        y = next(p["values"] for p in artifact("assembly-probe-series")["probes"] if p["name"] == "travel")
    finally:
        db.close()
    check(len(t) == len(y) and abs(t[-1]-.5) < 1.e-8 and abs(t[1]-t[0]-1/rate) < 1.e-9,
          "probe times changed")
    last = [1000*x for x, time in zip(y, t, strict=True) if time >= .4-1.e-9]
    check(len(last) >= rate//10 and all(math.isfinite(v) for v in last), "incomplete probe")
    return dict(range_mm=max(last)-min(last), min_mm=min(last), max_mm=max(last), samples=len(last))


def grade(cases):
    r, f, c, s = cases
    return dict(reference=.85 <= r["range_mm"] <= 1.10, refinement=abs(r["range_mm"]-f["range_mm"]) < .01,
                close=c["range_mm"] > 1.5, soft=s["range_mm"] < 1.5,
                continuous=all(abs(item["range_mm"]-item["continuous_range_mm"]) < .01 for item in cases))


def acquire(sim, dest):
    cli = sim / "target/debug/frankensim"
    pack = sim / PACK
    scratch = Path(os.environ["BUILD_SSD"]).resolve()
    check(dest.resolve().is_relative_to(scratch), "use a fresh BUILD_SSD directory")
    check(cli.is_file() and pack.is_file(), "missing local FrankenSim executable or material pack")
    dest.mkdir(exist_ok=False)
    version = subprocess.check_output([cli, "--version"], timeout=25, text=True).strip()
    data = json.loads((HERE / "packing.json").read_bytes())
    cases = []
    for name, eq, rate in settings(data):
        scene, ledger = dest / (name+".fsim"), dest / (name+".db")
        with scene.open("x", encoding="utf8") as out:
            out.write(assembly(name, eq, rate))
        env = dict(os.environ, RAYON_NUM_THREADS="1")
        with (dest / (name+".log")).open("x") as log:
            subprocess.run([cli, "--json", "run", scene, ledger, "--materials", pack],
                           cwd=dest, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=60, check=True)
        result = probes(ledger, rate)
        cases.append(dict(name=name, rate_Hz=rate, scene_sha256=digest(scene), **eq, **result))
        print(name, result, flush=True)
    payload = dict(schema="quiet.fixture.v1", status="Estimated", admitted=False, grants=[],
                   version=version, binary_sha256=digest(cli), mass_pack_sha256=digest(pack),
                   packing_sha256=digest(HERE/"packing.json"), cases=cases, score=grade(cases))
    with (dest / "fixture.json").open("x", encoding="utf8") as out:
        print(json.dumps(payload, allow_nan=False, indent=2), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frankensim", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.frankensim.resolve(), args.output.resolve())
    except (OSError, KeyError, ValueError, subprocess.SubprocessError, sqlite3.Error) as error:
        print(json.dumps({"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(error), "grants": [],
                          "next": "Check the executable, pack, fresh SSD directory and probe history."}),
              file=sys.stderr)
        sys.exit(2)
