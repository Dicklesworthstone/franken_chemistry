"""Run offline research tests and any explicitly requested local source replays."""
import argparse
import io
import json
import os
import subprocess
import sys
import unittest
import xml.etree.ElementTree as ET
from concurrent.futures import ProcessPoolExecutor
from hashlib import sha256
from math import isfinite
from pathlib import Path
from time import monotonic

ROOT = Path(__file__).resolve().parents[2]
DIRECTORIES = ("docs/delivery/BD-554", "docs/delivery/FW-50", "docs/delivery", "planning/tools")
PHASE = ROOT / "docs/delivery/BD-554/origin"
FOAM = ROOT / "docs/delivery/FW-73"
COATING = ROOT / "docs/delivery/FW-82"
VOI = ROOT / "docs/delivery/FW-78/test_voi.py"
BOOK = ROOT / "docs/lab-notebook"
THERMAL = BOOK / "thermal-memory/extension"
MIXTURES = ("acoustic", "liquid-response", "ternary-response")
REPLAYS = {
    **{key: BOOK / key / "replay.py" for key in MIXTURES},
    "surface": ROOT / "docs/delivery/BD-554/surface_replay.py",
    "contact": ROOT / "docs/delivery/BD-554/contact_replay.py",
    "thermal": THERMAL / "replay.py",
    "pressure-transfer": ROOT / "docs/delivery/BD-554/pressure_transfer.py",
    "pressure-missing": ROOT / "docs/delivery/BD-554/pressure_transfer.py",
    "pressure-branches": ROOT / "docs/delivery/BD-554/pressure_transfer.py",
    "pressure-joint": ROOT / "docs/delivery/BD-554/pressure_transfer.py",
    "clearing": ROOT / "docs/delivery/BD-554/clearing_score.py",
    "clearing-transfer": ROOT / "docs/delivery/BD-554/clearing_transfer.py",
    "clearing-order": ROOT / "docs/delivery/BD-554/route_order.py",
    "clearing-offsets": ROOT / "docs/delivery/BD-554/route_offsets.py",
    "clearing-exchange": ROOT / "docs/delivery/BD-554/route_exchange.py",
    "clearing-reciprocity": ROOT / "docs/delivery/BD-554/route_reciprocity.py",
    "clearing-stability": ROOT / "docs/delivery/BD-554/route_liquid_split.py",
    "clearing-heat-panel": ROOT / "docs/delivery/BD-554/route_heat_panel.py",
    "density-pressure": ROOT / "docs/delivery/BD-554/route_pressure.py",
    "lipid": ROOT / "docs/delivery/BD-554/lipid_score.py",
    "lipid-window": ROOT / "docs/delivery/BD-554/lipid_window.py",
    "lipid-physics": ROOT / "docs/delivery/BD-554/lipid_physics.py",
    "wax": ROOT / "docs/delivery/BD-554/wax_transfer.py",
    "wax-contrast": ROOT / "docs/delivery/BD-554/wax_transfer.py",
    "wax-bath": ROOT / "docs/delivery/BD-554/wax_transfer.py",
    "wax-ternary": ROOT / "docs/delivery/BD-554/wax_ternary.py",
    "wax-weights": ROOT / "docs/delivery/BD-554/wax_ternary.py",
    "wax-order": ROOT / "docs/delivery/BD-554/wax_ternary.py",
    "solute": ROOT / "docs/delivery/BD-554/solvent_score.py",
    "solute-order": ROOT / "docs/delivery/BD-554/solvent_score.py",
    "solute-heat": ROOT / "docs/delivery/BD-554/solvent_heat.py",
    "transfer": ROOT / "docs/delivery/BD-554/solvent_transfer.py",
    "transfer-recheck": ROOT / "docs/delivery/BD-554/solvent_transfer.py",
    "transfer-order": ROOT / "docs/delivery/BD-554/solvent_transfer.py",
    "transfer-anchor": ROOT / "docs/delivery/BD-554/solvent_transfer.py",
    "bath": ROOT / "docs/delivery/BD-554/solvent_bath.py",
    "bath-audit": ROOT / "docs/delivery/BD-554/solvent_bath.py",
    "bath-compare": ROOT / "docs/delivery/BD-554/solvent_bath.py",
    "bath-direct": ROOT / "docs/delivery/BD-554/solvent_bath.py",
    "blend-score": ROOT / "docs/delivery/BD-554/solvent_blend.py",
    "blend-plateau": ROOT / "docs/delivery/BD-554/solvent_blend.py",
    "blend-saturation": ROOT / "docs/delivery/BD-554/solvent_blend.py",
    "blend-challenge": ROOT / "docs/delivery/BD-554/solvent_challenge.py",
    "blend-carrier": ROOT / "docs/delivery/BD-554/solvent_challenge.py",
    "ties-score": ROOT / "docs/delivery/BD-554/solvent_ties.py",
    "ties-diagnostic": ROOT / "docs/delivery/BD-554/solvent_ties.py",
    "ties-consistency": ROOT / "docs/delivery/BD-554/solvent_ties.py",
    "ties-transfer": ROOT / "docs/delivery/BD-554/solvent_ties.py",
    "ties-uncertainty": ROOT / "docs/delivery/BD-554/solvent_ties.py",
    "cloud-score": ROOT / "docs/delivery/BD-554/solvent_cloud.py",
    "cloud-shape": ROOT / "docs/delivery/BD-554/solvent_cloud.py",
    "cavity-score": ROOT / "docs/delivery/BD-554/solvent_contact.py",
    "cavity-diagnostic": ROOT / "docs/delivery/BD-554/solvent_contact.py",
    "vapor-score": ROOT / "docs/delivery/BD-554/solvent_vapor.py",
    "vapor-replication": ROOT / "docs/delivery/BD-554/solvent_vapor.py",
    "vapor-entropy": ROOT / "docs/delivery/BD-554/solvent_vapor.py",
    "vapor-chords": ROOT / "docs/delivery/BD-554/solvent_vapor.py",
    "vapor-equilibrium": ROOT / "docs/delivery/BD-554/solvent_vapor.py",
    "capacity-score": ROOT / "docs/delivery/BD-554/solvent_capacity.py",
    "capacity-diagnostic": ROOT / "docs/delivery/BD-554/solvent_capacity.py",
    "phase-score": ROOT / "docs/delivery/BD-554/solvent_phase.py",
    "phase-diagnostic": ROOT / "docs/delivery/BD-554/solvent_phase.py",
    "density-score": ROOT / "docs/delivery/BD-554/solvent_density.py",
    "density-second-score": ROOT / "docs/delivery/BD-554/solvent_density.py",
    "density-diagnostic": ROOT / "docs/delivery/BD-554/solvent_density.py",
    "density-replication": ROOT / "docs/delivery/BD-554/solvent_compression.py",
    "density-curvature": ROOT / "docs/delivery/BD-554/solvent_curvature.py",
    "density-affine": ROOT / "docs/delivery/BD-554/solvent_affine.py",
    "density-resolution": ROOT / "docs/delivery/BD-554/solvent_resolution.py",
    "density-screen": ROOT / "docs/delivery/BD-554/solvent_resolution.py",
    "density-calibration": ROOT / "docs/delivery/BD-554/solvent_resolution.py",
    "density-recheck": ROOT / "docs/delivery/BD-554/solvent_recheck.py",
    "density-coordinates": ROOT / "docs/delivery/BD-554/solvent_coordinates.py",
    "crystal": THERMAL / "crystal_score.py",
    "acid": THERMAL / "acid_equilibrium.py",
    "acid-sources": THERMAL / "acid_equilibrium.py",
    "acid-lineage": ROOT / "docs/delivery/BD-554/acid_lineage.py",
    "acid-endpoints": ROOT / "docs/delivery/BD-554/acid_endpoints.py",
    "acid-heat": ROOT / "docs/delivery/BD-554/acid_endpoints.py",
    "acid-comparison": ROOT / "docs/delivery/BD-554/acid_comparison.py",
    "acid-calorimetry": ROOT / "docs/delivery/BD-554/acid_calorimetry.py",
    "acid-contrast": ROOT / "docs/delivery/BD-554/acid_contrast.py",
    "acid-crystal": ROOT / "docs/delivery/BD-554/acid_crystal.py",
    "diacid": ROOT / "docs/delivery/BD-554/diacid_design.py",
    "alcohol": ROOT / "docs/delivery/BD-554/alcohol_score.py",
    "alcohol-stability": ROOT / "docs/delivery/BD-554/alcohol_stability.py",
    "alcohol-forms": ROOT / "docs/delivery/BD-554/alcohol_stability.py",
    "alcohol-groups": ROOT / "docs/delivery/BD-554/alcohol_stability.py",
    "alcohol-events": ROOT / "docs/delivery/BD-554/alcohol_events.py",
    "alcohol-branches": ROOT / "docs/delivery/BD-554/alcohol_branches.py",
    "alcohol-transfer": ROOT / "docs/delivery/BD-554/alcohol_branches.py",
    "lattice-transfer": ROOT / "docs/delivery/BD-554/lattice_transfer.py",
    "triester": ROOT / "docs/delivery/BD-554/triester_score.py",
    "triester-hold": ROOT / "docs/delivery/BD-554/triester_hold.py",
    "triester-readout": ROOT / "docs/delivery/BD-554/triester_hold.py",
    "triester-assay": ROOT / "docs/delivery/BD-554/triester_hold.py",
}

# Exact reports include every miss and separate the locked comparison from
# later diagnostics. Each scorer also checks its own source and prediction locks.
REPORT_HASHES = {
    "acid-sources": "a97dc3b55a9fe52f62e6a8ce15decc88aab6546c71f9b46d55f4aba952e9f87b",
    "acid-lineage": "7a27aa11838af12f1747e6847e29053ef442d9e41a77f54874f71c9fcec6e96a",
    "acid-endpoints": "563d5d8c7dba96c75a7007810765ffa33bc9999243a98002197771eef47e7710",
    "acid-heat": "8cfc875276500950471d012c9a7f962cbe08cb202766457b79bc3526303b2eeb",
    "acid-comparison": "dd83fe1748e6a09ad15d11c180032f9fe3266714f48abff05bda183ec49145c3",
    "acid-calorimetry": "934c31592b0a05542700f11b0a2af7036c36375aee34c8e20addd0d9f8af3f10",
    "acid-contrast": "8734c9cefd4cd106ad83239a17c7a82e66d3d3a082969ba56ac01719781da3fb",
    "acid-crystal": "7e0135a2116b3a8a468df2ce7d3bec88015e03309e04517fd12be8478ce0dfa2",
    "diacid": "bec13d40f9deb88b6b6985bd478e2810f009a3b2629c9d3b7e485a8a4e5eb5f5",
    "pressure-transfer": "15ff54d068c89da8fe2440b79bb65f014958854cddb4f0fdaa924fccbf155bec",
    "pressure-missing": "bf7f80a1861e597067f8b795e3f142abc491c96ddabe388fc0f24d80dfee3f48",
    "pressure-branches": "ae341caf5584b24c3660c8f4f873f1649767186240fa1c979da8ca22098a8115",
    "pressure-joint": "d21ad59069caefde8087b623e54673c550f84a4b2851dcc8580e339e25c24320",
    "clearing": "390a4178be71044e0e5bed982840af66f5bbe3a8933fd5b675cd9a6d9613c24c",
    "clearing-transfer": "29c3b9536d355518915b937f4d3ce878157d7e71d5d2e86769ae93f2037c0060",
    "clearing-order": "eb33c5bfb95e5d5a96773b34cc947a54754bde507ff017fd443369d425325a5b",
    "clearing-offsets": "e883193d1fb5fed879889f253637e4196319944e24ed4d8bd37dbb8ff5d670ed",
    "clearing-exchange": "6b80242b60d9dada2fde70072cb96175e922887888a6675511be07165f0503e5",
    "clearing-reciprocity": "44915ac837540c75b28e16818eaa9e65b2edbca33b10932f2860a10920a2bcf7",
    "clearing-stability": "a804ec21754aa36e12e42192cc78a8bcaec50098f047454ba4950705b6aa3143",
    "clearing-heat-panel": "084ec4d2bd51912bb3e69aa56b176323bc15afd9f5e234c40e7283ec0c67621f",
    "density-pressure": "51d3fde400f648e295183a1f656188f6da0c767c065e8949961c874b22d9ceab",
    "lipid": "65be3ccdcb6a2e494396bfac70949414ec943983c4b6fda83488acefb8f64346",
    "lipid-window": "45690f376523ef25c32f9290855c6107c44c58b271c6c3f0fafc8db36ac81c8b",
    "lipid-physics": "edc8c5196ad415df49a9355f1b32f64fe0c8f58b9f0cbf385a3b7ea67ef8b04b",
    "wax": "ca987101f875d90cde5c887e4a33817f167db8ac904e8248fbbaa0f219dfb28c",
    "wax-contrast": "63b74e810a961b8f113dc5afe2a87d1a4fae8b91b5a9d7af04ecede8ed45d333",
    "wax-bath": "b0abb9fb2ee79b619dbe30240b64c31bc173000a898375c177d87faf57aa26c3",
    "wax-ternary": "4d0fd3c943bfdefd99d63702106f3d49e365039bd1427c536ffdcbd71e214294",
    "wax-weights": "b06c1216b2e51b7e2dab2c35ad8dda2549fb217ac45a601827dec9a7ec08121b",
    "wax-order": "8c166ba42090760bff5185e986832e260e9dced59a3576d923ac63ddcec964e9",
    "solute": "37f59858df203a58c5db7f9b65f0b0fb75124b374b03b3495189452a4818c859",
    "solute-order": "94238d82f46d1477401cb7e1b3193d3db155b3c9154d92b2b173583e22cabc42",
    "solute-heat": "a36ff729902634f7b45bac4ee76d1a90be50e41913cdc3de3c9edb6d6e020226",
    "transfer": "dd9b834abe081799cafff1b34655a913f1b939d568f35d53193b6d8426a03138",
    "transfer-recheck": "6140dc8551cd678362a9cb1260f71a7ccd2afde3a31dd8bf5276bb98a3981da3",
    "transfer-order": "eca4721d5a3f435fddb5e7b45b3747f368c1fb1954e5596988994fbfc72cef6e",
    "transfer-anchor": "6df2d69e44aba254281993d63ec157c63f95b6f5ea73a7ac42cbc52cbf3042c0",
    "bath": "efb053723a15b114564d08c5e402d7bd87c92201490245635df7c766b76ba6b9",
    "bath-audit": "a82cf9d0a46722d868a37505b08a0e2ea454ed5432d8a65a6c149faff9e4518a",
    "bath-compare": "6cc446a470a330224772b655dca109a2607964f8ada9e0662d4b4f87afee843f",
    "bath-direct": "ab264b360cd11cc45caba95b904832f43cf1c113fcd91d557619a668d4709eb3",
    "blend-score": "41f2905bded80d4290871ceb6f513de4adca4c377d7dd921e1c3d4a421cce8ad",
    "blend-plateau": "a9f85c919f89e1d566b1f190ea7c840dbcc2dc16dd65b224c91d515036019271",
    "blend-saturation": "742087d61c3367df30e9d3f30c2750c5d476718cabecaab7eba758ef7e628fba",
    "blend-challenge": "b7ad6124aeb00944628d83c0c13f64a44d1fdf3c1f375ac6912964107e810b9c",
    "blend-carrier": "4bbcdc4c99e1d42dd355245cecbc4c5710bcacc8eef32b32d43b76bcc1cbd79a",
    "ties-score": "40af01a4b4444fc12cdf84d8aeb7e4f111ac348d64a807b35123936c9e749957",
    "ties-diagnostic": "5f9ef22399d2c14b8fb9128406209a89a633114e5f87d3c8959b4c39fb1fba8b",
    "ties-consistency": "d2c07e64c8507a6647b67f01e1b970faf57262f67382f1e90b51aa460168d83f",
    "ties-transfer": "2a4eace3ae874d6f893e725fd7f694d8be69ca01e8e818f6b55861d435152412",
    "ties-uncertainty": "19cb2db0b8605fbe1b5f165dc09a7372f972561ea870fc9c9b1b74278e81d8e9",
    "cloud-score": "24448774f3441d0342c1a3a8eae509dee5b0c5489221c409cb2da1c182bb47ef",
    "cloud-shape": "c91c3fd205257b40f2defe7245f9cc82d2c60bcdeddfc09437c4c3628c9222d2",
    "cavity-score": "4b1f74d6373dc602b8cb0a8cb7915a4c0240d71a2d8546301810123e9aedd294",
    "cavity-diagnostic": "5758746e7acbadc57e29ef516e8d8aa8486214638901e6db00b2c7876dcfcb03",
    "vapor-score": "3caecbcfec4c7f2a782f7d3b69ef35eef7913263e5ba68e5073edd9ed1773ffd",
    "vapor-replication": "01fccce815ced3bc41518335ca9b4d002e423976d4d1b0d3a987182e626a1c50",
    "vapor-entropy": "8397d3cb547bff64d43681f3c6089be4d0200e695bc9e874236dcce58b866e16",
    "vapor-chords": "796ff546443594ac11838e04c27c5af91b2ae29712f612e1501f6362d3a029f5",
    "vapor-equilibrium": "84fb86d91b618199dd7af17828a65458f03a5af28075b62507b0e3718aecbc83",
    "capacity-score": "1e7d6de02795ac905d2ef8a1a1c2b22f3f8e7f1d39a2ddcec7f1f1bc52647b29",
    "capacity-diagnostic": "0f8585279bcd89ee20a7cb2f5fe303a12cbd63facd90bed4d97167975475694f",
    "phase-score": "1923f31e407d16fbfc8c56b65fc8bcf0f4eb8b72927d6d8224d2766e43ca42b7",
    "phase-diagnostic": "101c996fd10e498290bc7eb03ca11be7d85b51299306d7089f7a6fe3696746f9",
    "density-score": "4fbf74c7761f03cea108aed11a551d7f9af278ee82580d3e789c4b14e4d30ffc",
    "density-second-score": "bd78aefb25294872862170ea4a8c47c9d5c4a380a8be32876a00e5a020e74e1c",
    "density-diagnostic": "719e4816e7bb3a3d4f0b505bd7f411f8e5cbc0a7cdba0f0b19d6c417321adfdc",
    "density-replication": "2d7524ad0817901d172639a8cc770dc8263347a03f45c360233b68fefad20eb5",
    "density-curvature": "2333a90ef77fcfd3e8db8b4eb50583a72fe87c1e2973d70a6d47d12416914442",
    "density-affine": "b5ef11bd63b9a66b244b7ca53808fc696c6fe70393629743762041413f6f3781",
    "density-resolution": "7af6dbbc261a5229d1392c11bcf76715cb2b78608e1e8f0cea3fe7c71974ac60",
    "density-screen": "44470109f38fe508739a63375a9f3cceb7b4368462ff2d0c448cf8dc7c0e6e4c",
    "density-calibration": "90889ffef29eb76cc06a669bd50b63348f64a804d6bceb1738fed0875d017b03",
    "density-recheck": "13c6979113f3d893028bb2e58215a54cbfb45565287760d9e5363bd3be1afe43",
    "density-coordinates": "10288d9127bc7bd6a529430c7e6c79ea39701c598b73df8552582bbbb95d6169",
    "alcohol": "b7117c0c741b1d20cac46a52cf8a3aefbef7673621290ef1ad385d682f28a994",
    "alcohol-stability": "355ace8fc9b36b511f482977ca6cc7dc2f9f5136861a6a293a262ee08dd03173",
    "alcohol-forms": "61256639c2019c0ddf0ecef318f6e9da1ad67d7a3010990d8b7d28620a240cc9",
    "alcohol-groups": "c363bf1b84b7531c9b51067b00daf877f1c4eb9c67b5979c8a4a4e110d77e67c",
    "triester": "926fe48985133d7994216902bfdb014f60998a4516ad64ab3eb733056ec15034",
    "triester-hold": "2cce4a6c5999416462c949220660f97d1c489d7a0a2f6852c28ef9f61eda289c",
    "triester-readout": "a78b8777e44c127a6c8c81519b496ce85367e93f24c2906ad65c48dcae1eea8b",
    "triester-assay": "02b9dedafc23aa005f56c246440e73e4248e7d6554fae10c6ed90a45bde8a5cf",
    "alcohol-events": "586c9d633ac2233be6b41d1b47a7858c2328207b1e08d5af50c3ba79795e5c09",
    "alcohol-branches": "436384fdb1fe19da98a5c16654bdc3062067c9df473cff5b7ce2f7b118e59b67",
    "alcohol-transfer": "18a0f76d55a9b65aff0b6d781b4563c8bf4329d6ee0a9c7c75c108020bcec2b5",
    "lattice-transfer": "dea4bce44aefe89abaaa6c8a9a3c0fcbc8e79084047a59295deb433f01c26947",
}


def read_report(raw):
    """Keep repeated evidence keys and nonfinite numbers out of comparisons."""
    def unique(pairs):
        result = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError("repeated report key")
        return result

    def finite(token):
        # Also reject finite-looking decimal tokens which overflow on decoding.
        value = float(token)
        if not isfinite(value):
            raise ValueError("nonfinite report value")
        return value

    return json.loads(raw, object_pairs_hook=unique, parse_float=finite, parse_constant=finite)


def compare_archive(report, path, name):
    """Object order is immaterial, but a count is never a boolean flag."""
    try:
        archived = read_report(path.read_bytes())
        if json.dumps(report, sort_keys=True, allow_nan=False) != json.dumps(archived, sort_keys=True, allow_nan=False):
            return f"{name} replay differs from the archived calibration or scores"
    except (OSError, ValueError, TypeError, RecursionError):
        return f"unreadable {name} evidence or non-finite result"
    return None


def check_contact(report):
    """A new numerical fit cannot inherit the recorded transfer decision."""
    contact = BOOK / "contact"
    try:
        locks = [line.partition("  ")[0] for line in (contact / "original/frozen.sha256").read_text().splitlines()
                 if line.partition("  ")[2] == "quarantine/blind.json"]
        if report.get("matches_frozen_bytes") is not True or locks != [report.get("forecast_sha256")]:
            return "contact forecast differs from the single frozen prediction"
    except (OSError, ValueError):
        return "unreadable contact forecast lock"
    return compare_archive(report, contact / "robot.json", "contact")


def check_diacid(report):
    """Preserve the original structured-data failures separately from the abstract comparison."""
    if (report.get("design_sha256") != "e67d23636f4ae74a37c7a7eb482963b24ab4f7b4025d80a564f6904817bce808"
            or report.get("forecast_sha256") != "6880745900b61c502ea6bac2fb6dc8d18960377e9e8ab6072e2ebc7c01fddc59"):
        return "diacid input or forecast differs from its original lock"
    try:
        pairs = report["pairs"]
        rows = [row for pair in pairs for row in pair["rows"]]
        inside = [row for row in rows if row["endpoint"] is False]
        if (len(pairs) != 9 or len(inside) != 121 or sum(row["endpoint"] is True for row in rows) != 18
                or len({(r["group"], r["index"]) for r in rows}) != len(rows) or len(rows) != 139):
            return "diacid observation set changed"
        for arm, hits in (("ideal", 116), ("group", 112)):
            scores = report["interior"][arm]
            misses = sorted(p["carbons"] for p in pairs if abs(p["signed_eutectic_K"][arm]) > 3)
            if (scores["passed"] is not False or scores["n"] != 121 or scores["within_3K"] != hits
                    or sum(abs(row["error_K"][arm]) <= 3 for row in inside) != hits
                    or scores["species_correct"] != 121
                    or any(r["candidates"][arm] != [r["assigned"]] for r in inside)
                    or scores["eutectics"]["n"] != 9 or scores["eutectics"]["within_3K"] != 6
                    or scores["secondary_abstract_K"]["within_3K"] != 7
                    or misses != [[7, 9], [7, 10], [8, 10]]):
                return f"diacid {arm} results differ from the original comparison"
        audit = report["numerical_audit"]
        if audit["n"] != 121 or audit["excluded"] != [] or audit["unresolved"] != []:
            return "diacid chemical potential comparison incomplete"
        experiment = report["post_reveal_experiment"]
        signal = experiment["primary_mass"]
        if (experiment["carbons"] != [6, 10] or signal["colour"] != "Estimated"
                or signal["admitted"] is not False or signal["grants"] != []
                or not 0 < signal["target"]["minimum_primary_mass_fraction"]
                < signal["maximin"]["minimum_primary_mass_fraction"] < 1):
            return "unexpected diacid post-reveal design"
    except (KeyError, TypeError, ValueError):
        return "incomplete diacid results"
    return None


def replay_sources(name, workspace):
    """Return only a public diagnostic. Child output may contain paths or source material."""
    command = [sys.executable, "-IB", "-Werror", str(REPLAYS[name])]
    if name in MIXTURES:
        # Without --raw the original scripts would download the studies.
        command.extend(["--raw", str(workspace / "quarantine")])
    elif name == "surface":
        command.append(str(workspace))
    elif name == "contact":
        command.append(str(workspace / "quarantine/robot_study/test"))
    elif name == "acid-sources":
        command.append("--sources")
    elif name == "acid-heat":
        command.append("--heat")
    elif name == "acid-crystal":
        command.append("--controls")
    elif name == "diacid":
        command.append("--audit")
    elif name in ("clearing-order", "clearing-offsets", "clearing-exchange", "clearing-reciprocity",
                  "clearing-stability", "clearing-heat-panel"):
        command.append("--exposed")
    elif name in ("wax", "wax-ternary", "solute", "solute-heat", "transfer", "bath", "blend-challenge"):
        command.append("score")
    elif name in ("bath-audit", "bath-compare", "bath-direct"):
        command.append(name.removeprefix("bath-"))
    elif name in ("blend-score", "blend-plateau", "blend-saturation", "blend-carrier"):
        command.append(name.removeprefix("blend-"))
    elif name in ("ties-score", "ties-diagnostic", "ties-consistency", "ties-transfer", "ties-uncertainty"):
        command.append(name.removeprefix("ties-"))
    elif name in ("cloud-score", "cloud-shape"):
        command.append(name.removeprefix("cloud-"))
    elif name in ("cavity-score", "cavity-diagnostic"):
        command.append(name.removeprefix("cavity-"))
    elif name in ("vapor-score", "vapor-replication", "vapor-entropy", "vapor-chords", "vapor-equilibrium"):
        command.append(name.removeprefix("vapor-"))
    elif name in ("capacity-score", "capacity-diagnostic"):
        command.append(name.removeprefix("capacity-"))
    elif name in ("phase-score", "phase-diagnostic"):
        command.append(name.removeprefix("phase-"))
    elif name in ("density-score", "density-second-score", "density-diagnostic", "density-screen", "density-calibration"):
        command.append(name.removeprefix("density-"))
    elif name in ("density-replication", "density-curvature"):
        command.append("score")
    elif name in ("transfer-recheck", "transfer-anchor"):
        command.append(name.removeprefix("transfer-"))
    elif name in ("wax-contrast", "wax-bath"):
        command.append(name.removeprefix("wax-"))
    elif name == "wax-weights":
        command.append("diagnose")
    elif name in ("wax-order", "solute-order", "transfer-order"):
        command.append("order")
    elif name in ("pressure-missing", "pressure-branches", "pressure-joint"):
        command.append("--" + name.removeprefix("pressure-"))
    elif name in ("alcohol-forms", "alcohol-groups", "alcohol-transfer"):
        command.append("--" + name.removeprefix("alcohol-"))
    elif name == "triester-readout":
        command.append("--readout")
    elif name == "triester-assay":
        # Synthetic same-specimen repeats on the exposed trial. No measured solid mass.
        command.extend(["--assay", "0.06", "0.07", "--assay-error", ".01", "--identified-solid", "1-dodecanol"])
    try:
        result = subprocess.run(command, cwd=workspace, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.DEVNULL, timeout=300, check=False)
    except subprocess.TimeoutExpired:
        return "source replay timed out"
    except OSError:
        return "could not start the replay in the private workspace"
    if result.returncode:
        return f"original replay exited {result.returncode}, check inputs and dependencies in the private workspace"
    if not result.stdout.strip():
        return "replay produced no result"
    return check_output(name, result.stdout)


# These five original drivers perform their own comparisons and produce console output.
SELF_CHECKING = frozenset({"thermal", "crystal", "acoustic", "liquid-response", "ternary-response"})


def check_output(name, raw):
    """Preserve substantive comparisons as well as full-report locks."""
    if name not in REPLAYS:
        return "unknown replay"
    if name in REPORT_HASHES or name in ("acid", "surface", "contact"):
        try:
            report = read_report(raw)
        except (ValueError, RecursionError):
            return f"invalid {name} report"
        if not isinstance(report, dict) or report.get("admitted") is not False or report.get("grants") != [] \
                or report.get("colour") != "Estimated":
            return f"{name} replay exceeded its evidence"
        if name == "contact":
            return check_contact(report)
        if name == "diacid":
            problem = check_diacid(report)
            if problem:
                return problem
        if name == "acid-sources" and (report.get("matched_book_rows") != 3
                                       or report.get("independently_identified_lots") != 0):
            return "expected three source rows with no independently identified lots"
        if name in REPORT_HASHES and sha256(raw).hexdigest() != REPORT_HASHES[name]:
            return f"{name} comparison differs from the recorded replay"
        if name == "surface":
            expected = {}
            for lock, output in (("freeze", "forecast"), ("phase", "bubbles"), ("transfer", "transfer"), ("opt", "opt")):
                name_json = output + ".json"
                try:
                    lines = (BOOK / "surface/original" / (lock + ".sha256")).read_text().splitlines()
                except (OSError, ValueError):
                    return "unreadable surface forecast lock"
                hashes = [line.split()[0] for line in lines if line.endswith("  " + name_json)]
                if len(hashes) != 1:
                    return "missing or ambiguous surface forecast lock"
                expected[name_json] = hashes[0]
            if report.get("forecasts") != expected or report.get("independent_custody_verified") is not False:
                return "expected the four original surface forecasts under retrospective masking"
        if name == "acid":
            return compare_archive(report, THERMAL / "acid-checks.json", "acid")
    elif name not in SELF_CHECKING:
        return f"missing recorded replay for {name}"
    return None


def run_replays(selected, output):
    start = monotonic()
    suite = ET.Element("testsuite", name="source-replays", tests=str(len(selected)))
    failed = 0
    for name, workspace in selected.items():
        when = monotonic()
        problem = replay_sources(name, workspace)
        path = REPLAYS[name].relative_to(ROOT).as_posix()
        case = ET.SubElement(suite, "testcase", file=path, name=name, time=str(monotonic() - when))
        if problem:
            failed += 1
            ET.SubElement(case, "failure").text = problem
            print(f"FAILED {name} ({path}): {problem}", file=sys.stderr)
        else:
            print(f"Reproduced {name} ({path})")
    if output:
        suite.attrib.update(time=str(monotonic() - start), failures=str(failed), errors="0", skipped="0")
        with (output / "source-replays.xml").open("xb") as report:
            ET.ElementTree(suite).write(report, encoding="utf-8", xml_declaration=True)
    print(f"{len(selected)} local source replays, {failed} failed. These are previously exposed results.")
    return failed


class TimedResult(unittest.TextTestResult):
    """Keep subtest failures attached to their containing test in JUnit."""

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.xml = ET.Element("testsuite")

    def startTest(self, test):
        self.started = monotonic()
        self.case = ET.SubElement(self.xml, "testcase", classname=type(test).__qualname__,
                                  name=test.id().split(".")[-1])
        super().startTest(test)

    def stopTest(self, test):
        self.case.set("time", str(monotonic() - self.started))
        super().stopTest(test)

    def addFailure(self, test, err):
        ET.SubElement(self.case, "failure").text = str(err[1])
        super().addFailure(test, err)

    def addUnexpectedSuccess(self, test):
        ET.SubElement(self.case, "failure").text = "unexpected success"
        super().addUnexpectedSuccess(test)

    def addSubTest(self, test, subtest, err):
        if err:
            ET.SubElement(self.case, "failure").text = f"{subtest}: {err[1]}"
        super().addSubTest(test, subtest, err)

    def addError(self, test, err):
        # A class/module setup error can occur before the first startTest.
        if not isinstance(test, unittest.TestCase):
            self.case = ET.SubElement(self.xml, "testcase", name=str(test))
        ET.SubElement(self.case, "error").text = str(err[1])
        super().addError(test, err)

    def addSkip(self, test, reason):
        if not isinstance(test, unittest.TestCase):
            self.case = ET.SubElement(self.xml, "testcase", name=str(test))
        ET.SubElement(self.case, "skipped", message=reason)
        super().addSkip(test, reason)


def run_file(task):
    path, output = task
    start = monotonic()
    stream = io.StringIO()
    suite = unittest.TestLoader().discover(str(path.parent), pattern=path.name)
    result = unittest.TextTestRunner(stream=stream, resultclass=TimedResult).run(suite)
    name = path.relative_to(ROOT).as_posix()
    if not len(result.xml):
        # A green empty XML report would contradict the command's failure.
        case = ET.SubElement(result.xml, "testcase", name="discovery")
        ET.SubElement(case, "error").text = "No tests discovered"
        stream.write("No tests discovered\n")
    if output:
        for case in result.xml:
            case.set("file", name)
        result.xml.attrib.update(name=name, time=str(monotonic() - start), tests=str(len(result.xml)))
        for tag, count in (("failure", "failures"), ("error", "errors"), ("skipped", "skipped")):
            result.xml.set(count, str(sum(case.find(tag) is not None for case in result.xml)))
        with (output / (name.replace("/", ".") + ".xml")).open("xb") as report:
            ET.ElementTree(result.xml).write(report, encoding="utf-8", xml_declaration=True)
    ok = result.wasSuccessful() and result.testsRun > 0 and not result.skipped
    return name, result.testsRun, ok, stream.getvalue()


def offline_files(coating=COATING):
    files = []
    for directory in DIRECTORIES:
        group = sorted((ROOT / directory).glob("test_*.py"))
        if not group:
            raise ValueError(f"no tests discovered under {directory}")
        files.extend(group)
    # Only the synthetic and public examples. No specimen data or blind scoring.
    for name in ("test_inspections.py", "test_dma.py", "test_hold.py", "test_superpose.py",
                 "test_shift_laws.py", "test_dma_prediction.py", "test_modulus_bounds.py", "test_permanent.py",
                 "test_storage_grid.py", "test_recovery.py", "test_firmness.py", "test_cycling.py",
                 "test_breathe.py", "test_operating_window.py", "test_soft_feel.py", "test_loaded_touch.py",
                 "test_contact_balance.py", "test_hot_shape.py", "test_paired_tack.py", "test_dry_shear.py",
                 "test_extraction.py", "test_light_tack.py"):
        path = coating / name
        if not path.is_file():
            raise ValueError(f"missing coating tests in {path}")
        files.append(path)
    return files


def phase_files(folder):
    """The off-graph calculators use NumPy, SciPy and Node in addition to the core dependencies."""
    checks = [folder / f for f in ("check_review.py", "check_diagnostics.py")]
    tests = sorted(folder.glob("test_*.py"))
    if folder / "test_frozen.py" not in tests or not all(path.is_file() for path in checks):
        raise ValueError("missing phase tests or numerical checks")
    return checks + tests


def foam_files(folder):
    tests = sorted(folder.glob("test_*.py"))
    for name in ("test_accuracy.py", "test_decision.py", "test_neighbour.py", "test_replay.py"):
        if not (folder / name).is_file():
            raise ValueError(f"missing foam tests in {folder / name}")
    return tests


def phase_suite(phase=PHASE, foam=FOAM, voi=VOI):
    # Only the offline information calculation belongs here. Forecast release and
    # blind scoring in the same directory have separate authorization requirements.
    if not voi.is_file():
        raise ValueError(f"missing value-of-information tests in {voi}")
    return [*phase_files(phase), *foam_files(foam), voi]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-j", type=int, default=4, choices=range(1, 5), help="parallel test files (default 4)")
    parser.add_argument("--junit", type=Path, help="write one XML report per file to a new directory")
    parser.add_argument("--with-phase", action="store_true",
                        help="include phase, frozen forecasts, foam decisions and value of information "
                             "(NumPy, SciPy, Node and b3sum)")
    parser.add_argument("--replay", action="append", default=[], metavar="STUDY=DIR",
                        help="also replay local sources (surface uses DIR/inputs and DIR/src, others DIR/quarantine), "
                             "repeat for " + ", ".join(REPLAYS))
    args = parser.parse_args()
    selected = {}
    for choice in args.replay:
        name, _, folder = choice.partition("=")
        if name not in REPLAYS or not folder or name in selected:
            parser.error("each --replay needs a distinct study and a directory, see --help")
        workspace = Path(folder).resolve()
        for subdir in (("inputs", "src") if name == "surface" else ("quarantine",)):
            raw = workspace / subdir
            if not raw.is_dir() or raw.resolve().is_relative_to(ROOT):
                parser.error(f"{name} needs a {subdir}/ directory outside the repository")
        selected[name] = workspace
    volume = os.getenv("BUILD_SSD")
    if not volume or not (Path(volume) / "scratch").is_dir():
        parser.error("set BUILD_SSD to a volume with a scratch/ directory for the Git history fixtures")
    # A pool of tests should not also start a pool per numerical library.
    for variable in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "VECLIB_MAXIMUM_THREADS", "MKL_NUM_THREADS",
                     "BLIS_NUM_THREADS", "NUMEXPR_NUM_THREADS"):
        os.environ[variable] = "1"
    try:
        files = offline_files()
        if args.with_phase:
            files.extend(phase_suite())
    except ValueError as error:
        parser.error(str(error))
    if args.junit:
        try:
            args.junit.mkdir()
        except OSError as error:
            parser.error(f"cannot create a fresh JUnit directory: {error}")
    start = monotonic()
    total = failed = 0
    # One interpreter per file keeps sys.path edits and imported study modules local.
    with ProcessPoolExecutor(max_workers=args.j, max_tasks_per_child=1) as pool:
        for name, count, ok, log in pool.map(run_file, [(path, args.junit) for path in files]):
            total += count
            if not ok:
                failed += 1
                print(f"FAILED {name}\n{log}", file=sys.stderr)
    print(f"{total} tests in {len(files)} files, {failed} files failed or skipped, {monotonic() - start:.2f}s")
    if selected:
        failed += run_replays(selected, args.junit)
    return int(failed != 0)


if __name__ == "__main__":
    raise SystemExit(main())
