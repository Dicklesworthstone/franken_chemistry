"""Direct unloaded surface controls for contact_trace.py. All coordinates are signed in the opening direction."""
from dataclasses import dataclass
import hashlib

SCHEMA = "quiet.contact.drift.v1"
IDENTITY = ("source", "specimen", "mounting", "protocol")
EVIDENCE = ("calibration", "temperature_source", "profile_source", "uncertainty_source")
KEYS = {"schema", "normal", "zero_nm", "match_mK", "profile_temperature_mK", "face_recession_nm",
        "reference", "challenge", *IDENTITY, *EVIDENCE}
CLOCK = ("operating_us", "command_us", "return_us")
TEMPERATURE = ("operating_mK", "trace_mK", "return_mK")
VISIT = {"input_sha256", "state", "operating_nm", "return_nm", *CLOCK, *TEMPERATURE}


def validate(raw, records, reader):
    """Each operating reading precedes its trace. The return to reference temperature follows idle."""
    data = reader["decode"](raw)
    check, cycle = reader["check"], reader["cycle"]
    check(type(data) is dict and data.keys() == KEYS and data["schema"] == SCHEMA
          and data["normal"] == "positive_opening",
          "wrong unloaded controls", "Follow contact_drift.example.json. Positive recession increases opening.")
    a, b = records
    check(all(data[k] == a[k] == b[k] for k in IDENTITY)
          and all(isinstance(data[k], str) and 0 < len(data[k].strip()) <= 300 for k in EVIDENCE),
          "unidentified controls or calibration", "Identify the traces, gauge, temperatures and surface survey.",
          cycle["UNCERTAIN"])
    external = data["source"] == "external"

    def band(value, low=1):
        return reader["interval"](value, low=low, high=10**9, external=external)

    match = data["match_mK"]
    check(type(match) is int and 0 <= match <= 10**9 and band(data["profile_temperature_mK"])
          and band(data["zero_nm"], -10**9) and band(data["face_recession_nm"], -10**9),
          "invalid drift bounds", "Supply a temperature tolerance and simultaneous gauge, temperature and profile bounds.",
          cycle["UNCERTAIN"])
    check(a["input_sha256"] != b["input_sha256"], "repeated trace", "Acquire two separate commands.", cycle["EXTRACT"])
    returns = [data["profile_temperature_mK"]]
    previous = -1
    for key, result in zip(("reference", "challenge"), records, strict=True):
        visit = data[key]
        check(type(visit) is dict and visit.keys() == VISIT
              and all(visit[k] == result[k] for k in ("input_sha256", "state")),
              "unbound "+key+" control", "Use the recorded state and SHA256 of the original contact file.",
              cycle["EXTRACT"])
        check(all(type(visit[k]) is int and 0 <= visit[k] <= 10**15 for k in CLOCK)
              and previous < visit["operating_us"] < visit["command_us"]-result["time_error_us"]
              and visit["command_us"]+result["end_us"]+result["time_error_us"] < visit["return_us"],
              "unmatched "+key+" clock", "Record the operating control, full command and return in order on one clock.",
              cycle["EXTRACT"])
        previous = visit["return_us"]
        check(all(band(visit[k]) for k in TEMPERATURE) and band(visit["operating_nm"]) and band(visit["return_nm"]),
              "invalid "+key+" measurements", "Bound each reading, including thermal variation throughout the command.",
              cycle["UNCERTAIN"])
        limits = reader["minus"](visit["trace_mK"], visit["operating_mK"])
        check(-match <= limits[0] and limits[1] <= match, "unmatched "+key+" operating temperature",
              "Measure an unloaded control at the actual surface temperature through idle.", cycle["EXTRACT"])
        returns.append(visit["return_mK"])
    check(max(t[1] for t in returns)-min(t[0] for t in returns) <= match,
          "unmatched return temperatures", "Repeat both returns and the surface survey at one reference temperature.",
          cycle["EXTRACT"])
    return data


@dataclass(frozen=True)
class Mounts:
    reference: tuple
    challenge: tuple
    change: tuple
    zero: tuple
    first_reading: list
    second_reading: list

    def at(self, delta):
        """All first gaps for a prescribed difference in the projected region."""
        return [max(self.reference[0], self.challenge[0]-delta),
                min(self.reference[1], self.challenge[1]-delta)]

    def gauge(self, first, second):
        return [max(self.zero[0], self.first_reading[0]-first, self.second_reading[0]-second),
                min(self.zero[1], self.first_reading[1]-first, self.second_reading[1]-second)]


def feasible(a, b, first, second, zero, reader):
    """Project out one constant gauge zero. For intervals, pairwise intersection suffices."""
    minus = reader["minus"]

    def both(x, y):
        return reader["intersect"](x, y, "no common gauge zero fits both commands and unloaded controls")

    z = both(both(zero, minus(first, a)), minus(second, b))
    ref = both(a, minus(first, z))
    new = both(b, minus(second, z))
    change = both(minus(new, ref), minus(second, first))
    return Mounts(ref, new, change, z, first, second)


def calibrate(raw, records, reader):
    data = validate(raw, records, reader)
    first, second = data["reference"], data["challenge"]
    x, y = first["operating_nm"], second["operating_nm"]
    a, b = first["return_nm"], second["return_nm"]
    mounts = feasible(records[0]["mount_nm"], records[1]["mount_nm"], x, y, data["zero_nm"], reader)
    minus, add = reader["minus"], reader["add"]
    check, cycle = reader["check"], reader["cycle"]
    # Even the smallest possible returned separation must describe unloaded surfaces.
    check(min(a[0], b[0]) > mounts.zero[1], "unresolved return clearance",
          "Calibrate the unloaded gap at reference temperature independently of the drive.", cycle["EXTRACT"])
    returned = minus(b, a)
    recession = data["face_recession_nm"]
    remainder = minus(returned, recession)

    def thermal(reading, fitted, rest):
        effective = reader["intersect"](reading, add(fitted, mounts.zero), "no feasible operating reading")
        return minus(effective, rest)

    return mounts, dict(input_sha256=hashlib.sha256(raw).hexdigest(), controls=data,
                        gauge_zero_nm=mounts.zero, reference_unloaded_nm=mounts.reference,
                        challenge_unloaded_nm=mounts.challenge, operating_change_nm=mounts.change,
                        return_change_nm=returned, face_recession_nm=recession, return_minus_recession_nm=remainder,
                        recession_alone_compatible=remainder[0] <= 0 <= remainder[1],
                        reference_operating_minus_return_nm=thermal(x, mounts.reference, a),
                        challenge_operating_minus_return_nm=thermal(y, mounts.challenge, b),
                        differential_operating_minus_return_nm=minus(mounts.change, returned))
