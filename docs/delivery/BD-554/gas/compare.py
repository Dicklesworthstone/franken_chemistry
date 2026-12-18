"""Second equation of state, after the experimental reveal. No grant or accuracy estimate."""
import json
from pathlib import Path
import sys

import CoolProp
import CoolProp.CoolProp as cp

sys.path.insert(0, str(Path(__file__).resolve().parent))
from blends import differences
from inputs import check, verified

DIGEST = "66b3f0948800de03e54f01e7d90872d559e330e8c9b07f36fda7041e73b0764b"


def heos(x):
    state = cp.AbstractState("HEOS", "Argon&Helium&CarbonDioxide")
    state.set_mole_fractions([x["Ar"], x["He"], x["CO2"]])
    state.specify_phase(cp.iphase_gas)
    state.update(cp.PT_INPUTS, 1e5, 300.)
    return state.speed_sound(), state.rhomass()


def compare():
    check(CoolProp.__version__ == "7.1.0", "Use the study version")
    blends = json.loads(verified(Path("blends.json"), DIGEST))
    values = {k: heos(row["x"]) for k, row in blends["recipes"].items()}
    n2 = cp.AbstractState("HEOS", "Nitrogen")
    n2.update(cp.PT_INPUTS, 1e5, 300.)
    values["nitrogen"] = [n2.speed_sound(), n2.rhomass()]
    return dict(colour="Estimated", admitted=False, grants=[], **differences(values))


if __name__ == "__main__":
    print(json.dumps(compare(), sort_keys=True, allow_nan=False, indent=2))
