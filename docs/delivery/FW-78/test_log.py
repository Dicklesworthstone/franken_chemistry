#!/usr/bin/env python3
"""FW-78.08 tests: RFC 6962 empty/1/2/3/4/5/8 hand-computed roots, all (m,n) 1<=m<=n<=8 inclusion &
consistency proofs, metamorphic properties, and all 4 planted defects."""

from __future__ import annotations

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

FW78_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(FW78_DIR))
import log as mlog  # type: ignore  # noqa: E402


def h0(b: bytes) -> bytes:
    return hashlib.sha256(b"\x00" + b).digest()


def h1(a: bytes, b: bytes) -> bytes:
    return hashlib.sha256(b"\x01" + a + b).digest()


class TestFW7808MerkleLog(unittest.TestCase):
    def setUp(self) -> None:
        self.raw = [f"leaf-{i}".encode("utf-8") for i in range(8)]
        self.lh = [h0(x) for x in self.raw]

    def test_unit_empty_and_hand_computed_roots_1_2_3_4_5_8(self) -> None:
        # Empty tree == SHA-256(b"") (RFC 6962 §2.1).
        self.assertEqual(
            mlog.merkle_tree_hash([]).hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        )
        L = self.lh
        # Hand-computed RFC 6962 binary splits:
        r1 = L[0]
        r2 = h1(L[0], L[1])
        r3 = h1(r2, L[2])
        r4 = h1(r2, h1(L[2], L[3]))
        # Honest control: hand-computed 5-leaf tree -> split at k=4: h1(r4, L[4])
        r5 = h1(r4, L[4])
        r8 = h1(r4, h1(h1(L[4], L[5]), h1(L[6], L[7])))

        for n, expected in [(1, r1), (2, r2), (3, r3), (4, r4), (5, r5), (8, r8)]:
            self.assertEqual(
                mlog.merkle_tree_hash(self.raw[:n]),
                expected,
                f"hand-computed RFC 6962 root mismatch at n={n}",
            )

    def test_unit_all_inclusion_and_consistency_proofs_1_to_8(self) -> None:
        roots = {n: mlog.merkle_tree_hash_from_leaves(self.lh[:n]) for n in range(1, 9)}
        for n in range(1, 9):
            for idx in range(n):
                pf = mlog.inclusion_proof(self.lh, idx, n)
                self.assertTrue(
                    mlog.verify_inclusion(self.lh[idx], idx, n, pf, roots[n]),
                    f"inclusion proof failed for index={idx}, n={n}",
                )
        for m in range(1, 9):
            for n in range(m, 9):
                cpf = mlog.consistency_proof(self.lh, m, n)
                self.assertTrue(
                    mlog.verify_consistency(m, n, roots[m], roots[n], cpf),
                    f"consistency proof failed for (m={m}, n={n})",
                )

    def test_property_append_prefix_invariance_1byte_tamper_and_leaf_order(self) -> None:
        # 1. Appending never changes an earlier head's root recomputed from first m leaves.
        r3_before = mlog.merkle_tree_hash(self.raw[:3])
        extended = self.raw[:3] + [b"extra-1", b"extra-2", b"extra-3"]
        r3_after = mlog.merkle_tree_hash(extended[:3])
        self.assertEqual(r3_before, r3_after)

        # 2. Consistency proof m->n verifies, and FAILS if leaf i < m changes by 1 byte.
        lh_ext = [h0(x) for x in extended]
        r3 = mlog.merkle_tree_hash_from_leaves(lh_ext[:3])
        r6 = mlog.merkle_tree_hash_from_leaves(lh_ext[:6])
        cpf = mlog.consistency_proof(lh_ext, 3, 6)
        self.assertTrue(mlog.verify_consistency(3, 6, r3, r6, cpf))

        tampered = list(extended)
        tampered[1] = b"leaf-X"  # 1 byte change at index 1 < m=3
        r6_tampered = mlog.merkle_tree_hash(tampered)
        self.assertFalse(mlog.verify_consistency(3, 6, r3, r6_tampered, cpf))

        # 3. Leaf order matters: swapping two leaves changes the root.
        swapped = list(self.raw[:5])
        swapped[1], swapped[2] = swapped[2], swapped[1]
        self.assertNotEqual(mlog.merkle_tree_hash(self.raw[:5]), mlog.merkle_tree_hash(swapped))

    def test_planted_defects_all_four_caught(self) -> None:
        # Planted defect #4: leaf and node hashes computed WITHOUT 0x00 / 0x01 prefixes fail hand-computed roots.
        def unprefixed_mth(items: list[bytes]) -> bytes:
            if len(items) == 1:
                return hashlib.sha256(items[0]).digest()
            k = mlog.largest_pow2_less_than(len(items))
            return hashlib.sha256(unprefixed_mth(items[:k]) + unprefixed_mth(items[k:])).digest()

        self.assertNotEqual(unprefixed_mth(self.raw[:5]), mlog.merkle_tree_hash(self.raw[:5]))

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            bodies = root / "bodies"
            bodies.mkdir()
            log_dir = root / "log"
            ev_log = root / "merkle_log.jsonl"

            files = []
            for i in range(5):
                p = bodies / f"body_{i}.json"
                p.write_text(json.dumps({"i": i}, sort_keys=True), encoding="utf-8")
                files.append(p)

            # First append (head 0: size=3), second append (head 1: size=5)
            h0_rec = mlog.append_files(log_dir, files[:3], base_dir=root, event_log=ev_log)
            h1_rec = mlog.append_files(log_dir, files[3:], base_dir=root, event_log=ev_log)
            self.assertEqual(h0_rec["tree_size"], 3)
            self.assertEqual(h1_rec["tree_size"], 5)
            self.assertEqual(h1_rec["witness_status"], "none")
            self.assertEqual(mlog.verify_log(log_dir, base_dir=root, event_log=ev_log), [])

            # Planted defect #1: earlier leaf (index 1) edited after head committed -> verify fails naming index 1.
            orig_bytes = files[1].read_bytes()
            files[1].write_bytes(orig_bytes + b" ")
            errs_edit = mlog.verify_log(log_dir, base_dir=root)
            self.assertTrue(
                any("index 1" in e or "[1]" in e for e in errs_edit),
                f"expected edit failure naming index 1, got {errs_edit}",
            )
            # Also appending while an existing leaf is edited is refused!
            extra = bodies / "body_extra.json"
            extra.write_text('{"i":99}', encoding="utf-8")
            with self.assertRaises(ValueError):
                mlog.append_files(log_dir, [extra], base_dir=root)
            files[1].write_bytes(orig_bytes)

            # Planted defect #2: a leaf removed from leaves.tsv -> verify fails.
            leaves_orig = (log_dir / "leaves.tsv").read_text(encoding="utf-8")
            leaves_lines = leaves_orig.splitlines()
            (log_dir / "leaves.tsv").write_text("\n".join(leaves_lines[:-1]) + "\n", encoding="utf-8")
            errs_rm = mlog.verify_log(log_dir, base_dir=root)
            self.assertTrue(errs_rm, "removing a leaf must fail verify")
            (log_dir / "leaves.tsv").write_text(leaves_orig, encoding="utf-8")

            # Planted defect #3: forged head that does not extend previous head -> consistency proof fails.
            heads = mlog.read_heads_tsv(log_dir)
            forged = list(heads)
            forged[-1] = dict(forged[-1], root="00" * 32)
            mlog.write_heads_tsv(log_dir, forged)
            errs_forge = mlog.verify_log(log_dir, base_dir=root)
            self.assertTrue(
                any("consistency proof failed" in e for e in errs_forge),
                f"forged head must fail consistency proof, got {errs_forge}",
            )

            # Check §56.0 event log format (one line per append/verify).
            ev_lines = ev_log.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(ev_lines), 3)
            for line in ev_lines:
                obj = json.loads(line)
                self.assertEqual(obj["fw_bead"], "FW-78.08")
                self.assertEqual(obj["stage"], "FW-78.08/log")
                self.assertIn("size", obj)
                self.assertIn("root", obj)
                self.assertIn("proof_kind", obj)
                self.assertIn("result", obj)


if __name__ == "__main__":
    unittest.main(verbosity=2)
