"""Reconcile one complete merge log with the candidate's compiled control inventory.

The caller supplies the checked xtask, immutable Git inputs and verified journey
filings. This checks identities, coverage and recorded outcomes. Neither an output
digest nor a dry run proves a command executed.
"""

from collections import Counter
import functools
from hmac import compare_digest
from pathlib import Path
import re
import subprocess


REGISTRY = "xtask/src/ci/registry.rs"
TERMINAL = "ci/lane/merge"
WEB = "FW-68.01/web-gates"
DIRS = ("planted", "honest")
KINDS = {"battery", "bridge", "xtask", "in-process", "journeys", "web-gates"}
B3 = re.compile(r"b3:[0-9a-f]{64}")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def schedule(toml):
    """The candidate declares the journey and profile denominator, including J-A-01."""
    planned = {}
    for entry in toml("data/journeys/INDEX.toml")["journey"]:
        if entry["cadence"] != "EveryMerge":
            continue
        spec = toml(f"data/journeys/{entry['dir']}/journey.toml")
        name = entry["id"]
        require(spec["id"] == name and spec["cadence"] == "EveryMerge", f"inconsistent journey {name}")
        for profile in spec.get("profiles") or [None]:
            stage = f"ci-journeys/{name}" + (f"/{profile}" if profile else "")
            require(stage not in planned, f"duplicate scheduled stage {stage}")
            planned[stage] = (name, profile)
    require(planned, "no EveryMerge journeys")
    return planned


def inventory(binary, expected, vi, loads, env, verifier=None):
    """Never infer the active checks from the log under review."""
    path = Path(binary).resolve(strict=True)
    identity = vi.b3_file(path)
    require(verifier is None or matches_digest(verifier, identity), "different xtask for gate and merge checks")
    proc = subprocess.run([str(path), "ci", "--lane", "merge", "--list", "--json"],
                          capture_output=True, env=env, timeout=60, check=False)
    if proc.returncode:
        raise RuntimeError(f"xtask ci --list --json unavailable (exit {proc.returncode})")
    require(matches_digest(vi.b3_file(path), identity), "xtask changed during inventory")
    listing = loads(proc.stdout.decode(), "xtask ci --list --json")
    return Inventory(listing, expected, vi, identity)


class Inventory:
    """Checked registry projection. Hash short labels in process, once per identity."""

    def __init__(self, listing, expected, vi, verifier):
        require(listing["schema"] == "fchem.ci-inventory.v1" and listing["lane"] == "merge",
                "expected a v1 merge inventory")
        require(matches_digest(listing["registry_b3"], expected), "compiled registry differs from the candidate")
        self.registry_b3 = expected
        self.verifier = verifier
        self.digest = functools.lru_cache(maxsize=1024)(lambda s: "b3:" + vi._b3_pure_hex(s.encode()))
        self.checks = {}
        self.arms = {}
        self.steps = {"ci/merge/registry": "registry", "ci/merge/config": "config"}
        for entry in listing["checks"]:
            name = entry["name"]
            require(re.fullmatch("[a-z0-9-]+", name) and name not in self.checks, f"invalid or repeated check {name}")
            require(entry["kind"] in KINDS and all(isinstance(entry[k], str) and entry[k]
                                                   for k in ("invocation", "ids", "owner")), f"incomplete check {name}")
            self.checks[name] = entry
            directions = set()
            for arm in entry["arms"]:
                stage, package = arm["stage"], arm["package"]
                match = re.fullmatch(f"ci/{name}/([^/:]+)::([^/]+)/(planted|honest)", stage)
                require(match and stage not in self.arms and re.fullmatch("[a-z0-9_-]+", package),
                        f"invalid or duplicate arm {stage}")
                target, test, direction = match.groups()
                require(matches_digest(arm["arm"], self.digest(f"{package}/{target}/{test}")),
                        f"wrong arm digest for {stage}")
                directions.add(direction)
                self.arms[stage] = arm
                if entry["kind"] not in ("battery", "bridge"):
                    self.steps[f"ci/merge/arms/{package}"] = f"arms:{package}"
            require(directions == set(DIRS), f"missing control direction for {name}")
        require(self.checks["journeys"]["kind"] == "journeys" and self.checks["web-gates"]["kind"] == "web-gates",
                "missing merge child checks")


def digest(value):
    return isinstance(value, str) and B3.fullmatch(value) is not None


def matches_digest(value, expected):
    """Compare canonical BLAKE3 labels. Malformed or missing labels never match one another."""
    return digest(value) and digest(expected) and compare_digest(value, expected)


def fields(value):
    return value if isinstance(value, dict) else {}


def counts_match(actual, expected):
    return (isinstance(actual, list) and all(type(n) is int for n in actual) and actual == expected)


def envelope(row):
    budget = fields(row.get("budget"))
    caps = {"wall_s": 3600, "rss_mib": 16384, "cores": 8}
    return (all(type(budget.get(k)) is int and 0 < budget[k] <= cap for k, cap in caps.items())
            and type(row.get("elapsed_ms")) is int and 0 <= row["elapsed_ms"] <= 3_600_000)


def timed(row):
    """wall_ms is for this command, elapsed_ms for the whole merge at the time of logging.

    A killed command can take longer than its deadline to return a failure.
    A PASS cannot spend more time than the recorded budget.
    """
    wall = row.get("wall_ms")
    limit = fields(row.get("budget")).get("wall_s")
    return (type(wall) is int and 0 <= wall <= 3_600_000 and type(limit) is int
            and (row.get("outcome") != "PASS" or wall <= 1000 * limit))


class Review:
    def __init__(self, inv, revision, lines, journeys):
        self.inv = inv
        self.revision = revision
        self.differences = []
        self.rows = {}
        self.outputs = {}
        self.counts = Counter()
        self.journeys = journeys
        self.filed = {}
        self.out_root = None
        self.expected = {TERMINAL: "BD-027.03", WEB: "BD-001", "ci/merge/registry": "BD-027.02",
                         "ci/merge/config": "BD-027.03"}
        self.expected.update(dict.fromkeys(inv.arms, "BD-027.05"))
        self.expected.update(dict.fromkeys(inv.steps.keys() - self.expected.keys(), "BD-027.05"))
        self.expected.update(dict.fromkeys(journeys, "BD-068.01"))
        for name in inv.checks:
            self.expected[f"ci/{name}"] = "BD-027.01"
            self.expected[f"ci/registry/{name}"] = "BD-027.02"
        for row in lines:
            stage = row["stage"]
            require(isinstance(stage, str), "non-string stage")
            self.check(stage not in self.rows, stage, "duplicate stage")
            self.rows[stage] = row
        self.missing = sorted(self.expected.keys() - self.rows.keys())
        self.unexpected = sorted(self.rows.keys() - self.expected.keys())
        self.check(lines and lines[-1]["stage"] == TERMINAL, TERMINAL, "missing final summary")
        self.failed = []
        self.unavailable = []
        run = self.get(TERMINAL).get("run")
        self.check(isinstance(run, str) and run, TERMINAL, "missing run")
        for stage, row in self.rows.items():
            self.check(row.get("git_rev") == revision, stage, "wrong revision")
            self.check(row.get("bead") == self.expected.get(stage) and envelope(row), stage, "bead or run envelope")
            self.check(row.get("grants") == [] and row.get("colour") is None and row.get("policy") is None,
                       stage, "unexpected authority on a CI result")
            if stage == WEB:
                self.check(row.get("run") == f"web-gates-{row.get('ts')}", stage, "site run")
            else:
                self.check(row.get("run") == run and row.get("crate") == "xtask", stage, "mixed runs")
            outcome = row.get("outcome")
            if outcome == "FAIL":
                self.failed.append(stage)
            elif outcome == "Unavailable":
                self.unavailable.append(stage)
            else:
                self.check(outcome == "PASS", stage, "unknown outcome")
                self.check(row.get("refusal") is None, stage, "PASS with refusal")

    def get(self, stage):
        return self.rows.get(stage, {})

    def check(self, ok, stage, why):
        if not ok:
            self.differences.append(f"{stage}: {why}")

    def result(self):
        complete = not (self.missing or self.unexpected or self.differences)
        outcome = "FAIL" if self.failed else "Unavailable" if self.unavailable or not complete else "PASS"
        return dict(registry_b3=self.inv.registry_b3, verifier=self.inv.verifier, candidate=self.revision,
                    outcome=outcome, complete=complete, missing=self.missing, unexpected=self.unexpected,
                    differences=self.differences, failed=self.failed, unavailable=self.unavailable,
                    checks=len(self.inv.checks), expected=len(self.expected), observed=len(self.rows),
                    directions={d: [self.counts["passed", d], self.counts["total", d]] for d in DIRS},
                    journeys=list(self.journeys), receipts=self.filed)

    def step(self, stage):
        row = self.get(stage)
        self.check(digest(fields(row.get("inputs")).get("output")), stage, "missing output digest")
        if stage not in ("ci/merge/config", "ci/merge/registry"):
            self.check(timed(row), stage, "command wall time")
        if row.get("outcome") == "PASS":
            self.check(row.get("cause") == "pass", stage, "contradictory cause")

    def registration(self, name, entry):
        stage = f"ci/registry/{name}"
        row = self.get(stage)
        self.check(row.get("lane") == "merge" and all(row.get(k) == entry[k] for k in ("kind", "ids", "owner")),
                   stage, "registry metadata")
        invocation = row.get("invocation")
        if not isinstance(invocation, str):
            self.check(False, stage, "missing invocation")
            return
        template = entry["invocation"]
        if name == "web-gates":
            pattern = re.escape(template).replace(re.escape("<out-root>"), "(.+)")
            match = re.fullmatch(pattern, invocation)
            if match:
                self.out_root = match[1].rstrip("/")
                template = invocation
        self.check(invocation == template, stage, "wrong invocation")
        binding = self.inv.digest(f"{name}|merge|{invocation}|{entry['owner']}")
        self.check(matches_digest(fields(row.get("inputs")).get("entry"), binding), stage, "entry digest")
        primary = self.get(f"ci/{name}")
        self.check(matches_digest(fields(primary.get("inputs")).get("invocation"), self.inv.digest(invocation)),
                   f"ci/{name}", "invocation digest")

    def controls(self, name, entry):
        # Battery and bridge checks execute their own tests. Other checks
        # share the concatenated output for their set of arm packages.
        group = name if entry["kind"] in ("battery", "bridge") else tuple(sorted({a["package"] for a in entry["arms"]}))
        passed, total = Counter(), Counter()
        for arm in entry["arms"]:
            stage = arm["stage"]
            direction = stage.rsplit("/", 1)[1]
            total[direction] += 1
            row = self.get(stage)
            inputs = fields(row.get("inputs"))
            bound = row.get("package") == arm["package"] and matches_digest(inputs.get("arm"), arm["arm"])
            self.check(bound, stage, "arm identity")
            output = inputs.get("arm_run_output")
            coherent = digest(output) and matches_digest(output, self.outputs.setdefault(group, output))
            self.check(coherent, stage, "arm transcript")
            if row.get("outcome") == "PASS":
                ok = row.get("libtest") == "ok" and not matches_digest(output, self.inv.digest(""))
                self.check(ok, stage, "no passing libtest")
                if bound and coherent and ok:
                    passed[direction] += 1
        stage = f"ci/{name}"
        row = self.get(stage)
        arms = fields(row.get("arms"))
        self.check(set(arms) == set(DIRS), stage, "missing or unknown direction")
        for d in DIRS:
            self.check(counts_match(arms.get(d), [passed[d], total[d]]), stage, f"{d} counts")
            self.counts["passed", d] += passed[d]
            self.counts["total", d] += total[d]
        if row.get("outcome") == "PASS":
            self.check(row.get("check_run") == "pass" and passed == total, stage, "contradictory control summary")

    def web(self):
        row = self.get(WEB)
        detail = fields(row.get("detail"))
        self.check(detail.get("command") == self.get("ci/registry/web-gates").get("invocation")
                   and detail.get("fw_bead") == "FW-68.01" and digest(detail.get("site_digest")), WEB, "site identity")
        if row.get("outcome") == "PASS":
            codes = fields(detail.get("exit_codes"))
            self.check(counts_match([detail.get(k) for k in ("exit_code", "caught", "expected")], [0, 4, 4])
                       and all(type(code) is int for code in codes.values())
                       and codes == dict(baseline=0, claims=1, language=1, priority=1, module=1), WEB, "site controls")

    def journey(self, stage, name, profile, receipts):
        row = self.get(stage)
        self.check(row.get("journey_id") == name and "profile" in row and row["profile"] == profile,
                   stage, "journey or profile")
        if row.get("outcome") != "PASS":
            return
        self.check(row.get("cause") == "pass" and row.get("reasons") == [], stage, "contradictory journey cause")
        inputs = fields(row.get("inputs"))
        if not all(digest(inputs.get(k)) for k in ("journey_output", "receipt", "spec_hash")):
            self.check(False, stage, "journey inputs")
            return
        suffix = f".{profile}" if profile else ""
        filename = f"{inputs['spec_hash'][3:]}{suffix}.{self.revision[:12]}.json"
        path = f"ledger/journeys/{name}/{filename}"
        self.check(row.get("receipt_path") == f"{self.out_root}/{path}", stage, "receipt path")
        if receipts is not None:
            body = fields(receipts.get(path))
            valid = (matches_digest(body.get("digest"), inputs["receipt"]) and body.get("journey") == name
                     and "profile" in body and body["profile"] == profile and body.get("revision") == self.revision
                     and body.get("phase") == "M0" and body.get("verdict") in ("green", "neither")
                     and body.get("spec") == inputs["spec_hash"][3:] and body.get("current") is True
                     and body.get("accounted") is True and isinstance(body.get("refusals"), dict)
                     and all(isinstance(code, str) and code.startswith("FCHEM-") for code in body["refusals"].values()))
            self.check(valid, stage, "missing or mismatched filed receipt")
            if valid:
                self.filed[stage] = body

    def summary(self):
        terminal = self.get(TERMINAL)
        names = list(self.inv.checks)
        self.check(terminal.get("partial") is False, TERMINAL, "partial or unspecified scope")
        self.check(timed(terminal), TERMINAL, "lane wall time")
        self.check(type(terminal.get("jobs")) is int and 1 <= terminal["jobs"] <= 8, TERMINAL, "job count")
        self.check(terminal.get("checks") == names and
                   matches_digest(fields(terminal.get("inputs")).get("checks"), self.inv.digest(",".join(names))),
                   TERMINAL, "wrong check list or digest")
        failed = [n for s, n in self.inv.steps.items() if s in self.failed]
        failed.extend(n for n in names if f"ci/{n}" in self.failed)
        unavailable = [n for n in names if f"ci/{n}" in self.unavailable]
        self.check(terminal.get("failed") == sorted(failed) and terminal.get("unavailable") == unavailable,
                   TERMINAL, "failed or unavailable list")
        expected = "FAIL" if failed else "Unavailable" if unavailable else "PASS"
        self.check(terminal.get("outcome") == expected, TERMINAL, "contradictory lane result")
        if expected == "PASS":
            self.check(not self.failed and not self.unavailable, TERMINAL, "unsuccessful stage")


def reconcile(inv, revision, lines, journeys, *, receipts):
    """Pass receipts=None only to inspect an unfiled run. It cannot support a positive exit decision."""
    review = Review(inv, revision, lines, journeys)
    for stage in inv.steps:
        review.step(stage)
    for name, entry in inv.checks.items():
        review.registration(name, entry)
        review.step(f"ci/{name}")
        review.controls(name, entry)
    review.web()
    for stage, (name, profile) in journeys.items():
        review.journey(stage, name, profile, receipts)
    review.summary()
    result = review.result()
    result["filed"] = receipts is not None and len(review.filed) == len(journeys)
    if not result["filed"] and result["outcome"] == "PASS":
        result["outcome"] = "Unavailable"
    return result
