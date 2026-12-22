"""Pin the local FW-73.02 release and its permitted uses for both implementations."""
import hashlib
import subprocess
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RULE = "4f466c7db0866270550992044d608baf2aa4087ce0704f993a6e637cf96de43c"
RIGHTS = "FCHEM-DATA-RIGHTS-PURPOSE"


class Denied(ValueError):
    """A missing purpose, unreviewed record or frozen source."""


def require_permission(ok, reason):
    if not ok:
        raise Denied(reason)


def b3(data, *, rights=False):
    flags = ["--derive-key", "org.franken-chemistry.rights-record.v1"] if rights else []
    out = subprocess.run(["b3sum", "--no-names", *flags], input=data, capture_output=True, check=True, timeout=15)
    return "b3:" + out.stdout.decode().strip()


def permissions(rule, panel, *, root=HERE, production=ROOT):
    """Allow only the exact pre-reviewed release, uses and ancestry. A changed record needs fresh review."""
    for field in ("reference_source", "target_source"):
        name = panel[field]
        source = rule["sources"][name]
        require_permission(name == "bradley", f"{name} Obtain/Compute/Validate denied. " + source.get("withheld", ""))
    source = rule["sources"]["bradley"]
    directory = root / "data/chemreg/rights"
    digests = {}
    for key, latch in (("production", production / "data/chemreg/rights/freeze-latch.toml"),
                       ("offline", directory / "freeze-latch.toml")):
        # The empty latch is the only reviewed state. Any addition, even unrelated, requires rechecking.
        require_permission(latch.is_file() and not latch.is_symlink(), f"Missing or indirect {key} freeze latch")
        digest = b3(latch.read_bytes())
        require_permission(digest == "b3:d7ece23b3beef3b812dd156e536772f93ca7832ea2d1a3ee7ff872fd809ff8e5",
                           f"Changed {key} freeze latch")
        digests[key + "_latch"] = digest
    reg = root / source["register"]
    require_permission(reg.is_file() and not reg.is_symlink(), "Missing offline source register")
    digests["register"] = b3(reg.read_bytes())
    require_permission(digests["register"] == "b3:72946495e06b9495a225f358d5bd666d2f90cc748132bcf5ae438603b64ace39",
                       "Changed release metadata")
    inherited = []
    for name, key in (("bradley-v2", "source_rights"), ("bradley-file-1503990", "file_rights"),
                      ("fw-73-02-alkane-score", "score_rights")):
        path = directory / (name + ".toml")
        require_permission(path.is_file() and not path.is_symlink(), f"Missing rights for {name}")
        raw = path.read_bytes()
        digest = source[key]
        header, _, body = raw.partition(b"\n")
        require_permission(header == f'id = "{digest}"'.encode() and b3(body, rights=True) == digest,
                           f"Unreviewed rights for {name}")
        record = tomllib.loads(raw.decode())
        require_permission(record["subject_id"] == name and record["inherits_from"] == inherited
                           and digests["register"] in record["evidence"], "Wrong release or rights ancestry")
        grants = {g["purpose"] for g in record["grant"] if g["allowed"] and g["scope"] == "Named:FW-73.02-offline"}
        require_permission(grants == {"Obtain", "Retain", "Compute", "Validate"}, "Missing offline purpose")
        inherited = [digest]
        digests[key] = digest
    return digests


def workbook(workspace, name, inputs):
    """Read only the authorized local workbook. A path is never enough to grant use."""
    raw = (HERE / "neighbour_rule.toml").read_bytes()
    require_permission(hashlib.sha256(raw).hexdigest() == RULE, "Unreviewed panel design")
    rule = tomllib.loads(raw.decode())
    require_permission(name in rule["panels"], "Unknown panel")
    inputs.update(permissions(rule, rule["panels"][name]))
    require_permission(name == "alkane_bradley", "Only the Bradley alkane panel has a permitted replay")
    require_permission(workspace is not None, "No permitted local workbook supplied")
    directory = workspace.resolve()
    source = rule["sources"]["bradley"]
    path = directory / "quarantine" / source["file"]
    require_permission(not directory.is_relative_to(ROOT) and path.resolve() == path and path.is_file(),
                       "Expected an offline copy in a separate quarantine directory")
    require_permission(path.stat().st_size == 2225265, "Wrong workbook size")
    data = path.read_bytes()
    require_permission(hashlib.sha256(data).hexdigest() == source["sha256"], "Wrong workbook digest")
    inputs["workbook"] = b3(data)
    return data
