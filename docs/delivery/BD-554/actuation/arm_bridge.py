"""Q20. Compare two prescribed torque histories in the local FrankenSim rotational kernel."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import runpy
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
taper = runpy.run_path(str(HERE/"taper.py"))
schedules = dict(staged=taper["schedule"](), complete=taper["schedule"](middle=48., tail=0.))


def scene(rate):
    if rate not in (8, 16):
        raise ValueError("expected 8 or 16 samples per ms")
    damper = 2*taper["I"]*taper["A"]
    step = f"{1/rate} ms"
    elements = [dict(id="sink", kind="heat_capacity", capacity="1 J/K", temperature="300 K")]
    connections = [dict(join=["sink.heat", "staged_loss.heat", "complete_loss.heat"])]
    for name, s in schedules.items():
        times = sorted({i for a, b, _, _ in s for i in range(round(a*1000*rate), round(b*1000*rate)+1)})
        times.append(500*rate)
        torque = []
        for i in times:
            f = float(taper["released"](i/(1000*rate), s))
            torque.append([f"{i/rate} ms", f"{taper['M']*f:.15f} N*m"])
        elements.extend([
            dict(id=name, kind="inertia", inertia=f"{taper['I']} kg*m^2"),
            dict(id=name+"_spring", kind="torsion_spring", stiffness=f"{taper['K']} N*m"),
            dict(id=name+"_loss", kind="rotary_damper", damping=f"{damper} N*m*s"),
            dict(id=name+"_transfer", kind="torque", torque=dict(table=torque))])
        connections.extend([
            dict(join=[name+".p", name+"_spring.a", name+"_loss.a", name+"_transfer.p"]),
            dict(prescribe=name+"_spring.b", angular_velocity="0 rad/s"),
            dict(prescribe=name+"_loss.b", angular_velocity="0 rad/s")])
    return dict(schema="frankensim.system.v1", duration="500 ms", step=step, sample_every=step,
                elements=elements, connections=connections)


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def audit(path, rate):
    with path.open("rb") as file:
        result = json.load(file)
    data = result["samples"]
    t = np.array([r["time_s"] for r in data])
    if len(t) != rate*500+1 or np.max(abs(t-np.linspace(0., .5, len(t)))) > 1.e-10:
        raise ValueError("incomplete joint history")
    cases = []
    for name, s in schedules.items():
        angle = np.array([r["values"][name+".angle_rad"] for r in data])*180/math.pi
        target = taper["SCALE"]*taper["response"](t, s)
        error = float(np.max(abs(angle-target)))
        i = np.argmax(angle)
        if not math.isfinite(error):
            raise ValueError("nonfinite angle")
        cases.append(dict(name=name, peak_deg=float(angle[i]), peak_ms=float(t[i])*1.e3, max_error_deg=error))
    return dict(rate_per_ms=rate, samples=len(data), cases=cases, raw_sha256=sha(path))


def verify(data):
    if data.get("status") != "Estimated" or data.get("admitted") is not False or data.get("grants") != []:
        raise ValueError("invalid arm evidence class")
    for r, rate in zip(data["runs"], (8, 16), strict=True):
        raw = (json.dumps(scene(rate), allow_nan=False, separators=(",", ":"))+"\n").encode()
        if not (r["rate_per_ms"] == rate and r["samples"] == rate*500+1 and
                hashlib.sha256(raw).hexdigest() == r["scene_sha256"] and
                [x["name"] for x in r["cases"]] == list(schedules) and
                r["cases"][0]["peak_deg"] < .2 < r["cases"][1]["peak_deg"]):
            raise ValueError("arm result or drive mismatch")
        if rate == 16 and not all(0 <= c["max_error_deg"] <= .00002 for c in r["cases"]):
            raise ValueError("fine simulation drift")


def acquire(sim, dest):
    cli = sim/"target/debug/frankensim"
    if not (cli.is_file() and dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve())):
        raise ValueError("specify the existing simulator checkout and a new SSD destination")
    dest.mkdir(exist_ok=False)
    runs = []
    env = dict(os.environ, RAYON_NUM_THREADS="1")
    version = subprocess.check_output([cli, "--version"], text=True, timeout=25).strip()
    for rate in (8, 16):
        source = dest/f"arm-{rate}.json"
        output = dest/f"arm-{rate}-samples.json"
        with source.open("x", encoding="utf8") as f:
            print(json.dumps(scene(rate), allow_nan=False, separators=(",", ":")), file=f)
        cmd = [cli, "--json", "system", source]
        subprocess.run([*cmd, "--validate"], cwd=dest, env=env, stdout=subprocess.PIPE, timeout=40, check=True)
        with output.open("xb") as out:
            subprocess.run(cmd, cwd=dest, env=env, stdout=out, timeout=140, check=True)
        runs.append(dict(scene_sha256=sha(source), **audit(output, rate)))
        print(runs[-1]["cases"], flush=True)
    result = dict(schema="quiet.arm.v1", status="Estimated", admitted=False, grants=[], version=version,
                  binary_sha256=sha(cli), runs=runs)
    with (dest/"arm.json").open("x", encoding="utf8") as f:
        print(json.dumps(result, allow_nan=False, indent=2), file=f)
    verify(result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frankensim", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.frankensim.resolve(), args.output.resolve())
    except (OSError, KeyError, TypeError, ValueError, subprocess.SubprocessError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), grants=[],
                              next="Check scene, numerical agreement, binary and fresh SSD destination.")),
              file=sys.stderr)
        sys.exit(2)
