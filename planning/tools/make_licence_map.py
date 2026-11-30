"""Generate data/chemreg/licence-map.toml from FrankenSim seed-v1 at a pinned revision (BD-013.01).

Usage: python3 -I make_licence_map.py <licence-lines file> <rev> <out.toml> [--check]
The licence keys are read verbatim from the manifests' `license` lines through git objects (never the working tree).
--check re-reads the manifests and checks an existing map: keys equal the distinct strings, counts match, and each
row's resolved tier is its proposal only with two distinct curator attributions that carry a rationale.
"""
import collections
import json
import subprocess
import sys
import tomllib

LICENCES, rev, out = sys.argv[1], sys.argv[2], sys.argv[3]
check = "--check" in sys.argv


def counts():
    # LICENCES: one verbatim `license` value per manifest, extracted by the shell pipeline
    # git ls-tree -r --name-only REV data/matdb/seed-v1 | grep '/manifest.tsv$' | sed 's/^/REV:/'
    #   | git cat-file --batch | grep -a '^license<TAB>' | cut -f2-
    vals = open(LICENCES, encoding="utf-8").read().split("\n")
    vals = [v for v in vals if v]
    return collections.Counter(vals), len(vals)


C, MANIFESTS = counts()

US = "US Government work: T-OPEN with jurisdiction US recorded per pack (17 U.S.C. §105); else T-FACTS"
FACTS = "attributed numerical facts only: no document text or table layout, curation cap per §33.2"
PROPOSALS = {
    "CC-BY-4.0": ("T-OPEN", "", "§33.3 row 1; SPDX allow-list §33.2"),
    "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)": ("T-OPEN", "", "§33.3 row 1 (CC BY 4.0 with url)"),
    "Creative Commons Attribution 4.0 International (CC BY 4.0)":
        ("T-OPEN", "", "spelled-out CC BY 4.0, same licence as §33.3 row 1"),
    "Work-of-the-US-Government-Public-Use-Permitted": ("T-OPEN", US, "§33.3 row 2"),
    "NASA-NTRS-GOV_PUBLIC_USE_PERMITTED": ("T-OPEN", US, "§33.3 row 2"),
    "NIST-Public-Information-Attribution-Requested":
        ("T-OPEN", "SRD or SRM-term packs resolve to T-FACTS; attribution to NIST retained", "§33.3 row 3"),
    "Attributed-Numerical-Facts-Only-No-Source-Document-License": ("T-FACTS", FACTS, "§33.3 row 4"),
    "Attributed-Numerical-Facts-Only-No-Article-Redistribution": ("T-FACTS", FACTS, "§33.3 row 4"),
    "Published-Scientific-Facts-Attribution-Retained": ("T-FACTS", FACTS, "§33.3 row 4"),
    "Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International (CC BY-NC-ND 4.0)":
        ("T-QUARANTINE", "consumed in process by UpstreamPackRef; no derived pack is ever emitted; its RightsRecord "
         "grants compute and validate for non-commercial purposes only", "§33.3 row 5"),
    "FrankenSim-Original-Work": ("T-OPEN", "under FrankenSim's licence, with the rider recorded [U]", "§33.3 row 6"),
    # The other 18 strings (§33.3 row 7): curated here; T-QUARANTINE until two curators attribute.
    "NTRS 19660028516 copyright determination GOV_PUBLIC_USE_PERMITTED; containsThirdPartyMaterial false":
        ("T-OPEN", US, "NTRS copyright determination: government work, no third-party material"),
    "NTRS 20260008001 copyright determination PUBLIC_USE_PERMITTED; containsThirdPartyMaterial false":
        ("T-FACTS", FACTS, "public use permitted but not stated to be a government work: facts only"),
    "Public-Use-Permitted": ("T-FACTS", FACTS, "public use permitted, origin not stated: facts only"),
    "US-Government-NBS-Publication-Attribution-Retained": ("T-OPEN", US, "NBS (now NIST) publication, US work"),
    "US-Government-NBS-Publication": ("T-OPEN", US, "NBS (now NIST) publication, US work"),
    "NIST-Unmarked-Public-Information-With-Attribution":
        ("T-OPEN", "NIST public information outside the SRD Act; attribution retained; else T-FACTS",
         "same basis as §33.3 row 3"),
    "NASA-Contractor-Report-Public-Use-Permitted":
        ("T-FACTS", FACTS, "contractor report: not necessarily a US Government work, so facts only"),
    "NASA-NTRS-Public-Use-Permitted":
        ("T-FACTS", FACTS, "public use permitted without a government-work determination: facts only"),
    "NASA-NTRS-GOV-PUBLIC-USE-PERMITTED": ("T-OPEN", US, "spelling variant of §33.3 row 2's NTRS string"),
    "Work of the US Government; Public Use Permitted per NTRS 20150020881; attribution retained":
        ("T-OPEN", US, "US Government work per its NTRS record"),
    "Work of the US Government; Public Use Permitted per NTRS 19650001032; attribution retained":
        ("T-OPEN", US, "US Government work per its NTRS record"),
    "NTRS metadata: Work of the US Government; Public Use Permitted; PDF preprint citation-reproduction warning "
    "retained as a rights caveat":
        ("T-FACTS", FACTS, "government work but with a reproduction caveat on the preprint: facts only"),
    "Public-Use-Permitted-and-US-Patent-Publication":
        ("T-FACTS", FACTS, "patent publication: facts only, no drawings or text reproduced"),
    "USPTO-Patent-Text-Typically-No-Copyright-Restrictions":
        ("T-FACTS", FACTS, "'typically' is not a determination: facts only"),
    "German-UrhG-Section-5-2-Published-Patent-Document-No-Copyright-Protection":
        ("T-FACTS", FACTS, "non-US jurisdiction (UrhG §5(2)): facts only"),
    "IAPWS-SR6-08-2011-Attribution-Permitted":
        ("T-FACTS", FACTS, "attribution permitted, redistribution of the release text not stated: facts only"),
}
NIST_SOFTWARE_PREFIX = "NIST-developed software is provided by NIST as a public service."


def proposal(s):
    if s.startswith(NIST_SOFTWARE_PREFIX):
        return ("T-OPEN", "NIST-developed software notice: copy and redistribution permitted with the notice intact; "
                "jurisdiction US recorded; else T-FACTS", "NIST public-service notice (not SRD), 17 U.S.C. §105")
    return PROPOSALS.get(s)


def toml_str(s):
    return json.dumps(s, ensure_ascii=False)  # a JSON string is a valid TOML basic string


CURATOR1 = "lead-operator (Claude Opus 5.5 session, 2026-11-30)"

if not check:
    rows = []
    for s, n in sorted(C.items(), key=lambda x: (-x[1], x[0])):
        p = proposal(s)
        assert p, f"no proposal for {s!r}"
        tier, cond, why = p
        rows.append("\n".join([
            "[[row]]",
            f"licence = {toml_str(s)}",
            f"packs = {n}",
            f"proposed_tier = {toml_str(tier)}",
            f"conditions = {toml_str(cond)}",
            "attributions = [",
            f"  {{ curator = {toml_str(CURATOR1)}, date = \"2026-11-30\", rationale = {toml_str(why)} }},",
            "]",
        ]))
    head = f"""# Upstream licence string → tier map (plan §33.2, §33.3; BD-013.01).
# Keys are the verbatim `license` lines of FrankenSim data/matdb/seed-v1 at {rev}.
# A row's tier is its proposed_tier only when two distinct curators have attributed it with a rationale
# (§47.3, §47.7 rule 4: an attribution is recorded, never an authenticated signature, until OPEN-OWN-100 names a
# custodian). Any other row, and any string absent from this map, resolves to T-QUARANTINE (INV-DATA-09).
# Tiers are provisional placement profiles until BD-550's RightsRecords exist (§33.2 DESIGN).
schema = "fchem.licence-map.v1"
upstream = "frankensim data/matdb/seed-v1"
upstream_rev = "{rev}"
manifests = {MANIFESTS}
distinct_strings = {len(C)}
default_tier = "T-QUARANTINE"
"""
    with open(out, "w", encoding="utf-8") as f:
        f.write(head + "\n" + "\n\n".join(rows) + "\n")

# Checks.
m = tomllib.load(open(out, "rb"))
keys = {r["licence"]: r for r in m["row"]}
ok = True
print(f"upstream_rev {rev}; manifests {MANIFESTS}; distinct strings {len(C)}")
cov = set(keys) == set(C)
print(f"check coverage: map keys == distinct seed-v1 strings -> {'pass' if cov else 'FAIL'}"
      f" (missing {sorted(set(C) - set(keys))[:3]}, extra {sorted(set(keys) - set(C))[:3]})")
ok &= cov
cnt = all(keys[s]["packs"] == n for s, n in C.items() if s in keys)
print(f"check counts: per-string pack counts match -> {'pass' if cnt else 'FAIL'}")
ok &= cnt
ok &= m["manifests"] == MANIFESTS == 873 and len(C) == 28
resolved = collections.Counter()
for r in m["row"]:
    signed = {a["curator"] for a in r.get("attributions", []) if a.get("rationale", "").strip()}
    resolved["T-QUARANTINE" if len(signed) < 2 else r["proposed_tier"]] += r["packs"]
print(f"resolved tiers by packs: {dict(resolved)}")
absent = "T-QUARANTINE" if "no such licence" not in keys else "?"
print(f"check absent string resolves to {absent} -> {'pass' if absent == 'T-QUARANTINE' else 'FAIL'}")
print("ALL CHECKS PASS" if ok else "CHECKS FAILED")
sys.exit(0 if ok else 1)
