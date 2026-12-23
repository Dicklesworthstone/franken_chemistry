"""Test the real merge-lane export with a tiny read-only history on any worker.

For the additional two-device proof run python3 -IB -Werror planning/tools/test_lane_export.py
from main with BUILD_SSD on another volume. Both tests retain their exports under BUILD_SSD/scratch.
"""
from hashlib import sha1
import os
from pathlib import Path
import runpy
import stat
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zlib


ROOT = Path(__file__).resolve().parents[2]
LANE = ROOT / "docs/delivery/records/lane_job.py"
# The second commit has both a changed plan and a parent. Keep this real pack small.
REV = "3f060fa7f90d9c5ff54c29ce371d12abce17562a"
PARENT = "c36ad2feccc70961c1902d08f1004e2d20cfe02d"


def environment():
    # The destination must supply all its own objects, including the old plan.
    return {**{k: v for k, v in os.environ.items() if not k.startswith("GIT_")},
            "GIT_OPTIONAL_LOCKS": "0", "GIT_TERMINAL_PROMPT": "0"}


def git(*args, export=None):
    root, env = ROOT, environment()
    if export is not None:
        root = export
        env.update(GIT_DIR=str(root / "git-input"), GIT_WORK_TREE=str(root))
    return subprocess.check_output(["git", *args], cwd=root, env=env, timeout=90)


def example_history(folder):
    """Two revisions of one text file, without a checkout, git init or a mutable ref."""
    (folder / "refs").mkdir(parents=True)

    def put(name, data):
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("xb") as out:
            out.write(data)
        path.chmod(0o444)

    def loose(kind, data):
        raw = f"{kind} {len(data)}\0".encode() + data
        oid = sha1(raw, usedforsecurity=False).hexdigest()  # Git object format
        put(f"objects/{oid[:2]}/{oid[2:]}", zlib.compress(raw))
        return oid

    def revision(content, parent=None):
        blob = loose("blob", content)
        tree = loose("tree", b"100644 sample\0" + bytes.fromhex(blob))
        headers = f"tree {tree}\n" + (f"parent {parent}\n" if parent else "")
        who = "Fixture <fixture@example.invalid> 1000000000 +0000\n"
        return loose("commit", f"{headers}author {who}committer {who}\nexample\n".encode())

    parent = revision(b"original\n")
    tip = revision(b"changed\n", parent)
    put("config", b"[core]\n\tbare = true\n")
    put("HEAD", (tip + "\n").encode())
    for directory, _, _ in os.walk(folder, topdown=False):
        Path(directory).chmod(0o555)
    return tip, parent


class LaneExport(unittest.TestCase):
    def check_history(self, dest, tip, parent, scratch):
        self.assertFalse((dest / ".git").exists())
        history = dest / "git-input"
        for item in (history, *history.rglob("*")):
            self.assertFalse(item.is_symlink(), item)
            self.assertEqual(item.stat().st_mode & 0o222, 0, item)
        for suffix in ("pack", "idx"):
            item = history / "objects/pack" / f"snapshot.{suffix}"
            self.assertEqual(item.stat().st_dev, scratch.stat().st_dev)
            self.assertGreater(item.stat().st_size, 0)
        self.assertEqual(git("rev-list", "HEAD", export=dest).decode().splitlines(), [tip, parent])
        self.assertEqual(git("remote", export=dest), b"")
        self.assertEqual(git("status", "--porcelain", "-uall", export=dest), b"")
        git("fsck", "--strict", "--no-reflogs", "--no-progress", export=dest)

    def test_stream_carries_parent_and_changed_blob(self):
        scratch = Path(os.environ["BUILD_SSD"]).resolve(strict=True) / "scratch"
        base = Path(tempfile.mkdtemp(dir=scratch, prefix="fchem-stream-export."))
        source, dest = base / "history", base / "source"
        tip, parent = example_history(source)
        export = runpy.run_path(str(LANE))["export"]
        with patch.dict(os.environ, environment(), clear=True):
            self.assertEqual(export(source, dest, tip, None), tip)
        self.check_history(dest, tip, parent, scratch)
        self.assertEqual((dest / "sample").read_bytes(), b"changed\n")
        self.assertEqual(git("show", "HEAD^:sample", export=dest), b"original\n")

    # The named Mac command always runs the physical test, even if the disk is
    # missing. A source-only worker can certify the stream but has no checkout.
    if __name__ == "__main__":
        def test_history_and_blobs_on_another_volume(self):
            scratch = Path(os.environ["BUILD_SSD"]).resolve(strict=True) / "scratch"
            objects = ROOT / os.fsdecode(git("rev-parse", "--git-path", "objects").strip())
            self.assertNotEqual(objects.stat().st_dev, scratch.stat().st_dev,
                                "cross-volume regression needs a separate build SSD")
            branch = git("symbolic-ref", "HEAD")
            self.assertEqual(branch, b"refs/heads/main\n")
            self.assertEqual(git("rev-list", REV).decode().splitlines(), [REV, PARENT])
            dest = Path(tempfile.mkdtemp(dir=scratch, prefix="fchem-lane-export.")) / "source"
            print(f"Retained export at {dest}", flush=True)
            actual = subprocess.check_output(
                [sys.executable, "-IB", "-Werror", str(LANE), "export", str(dest), REV],
                cwd=scratch, env=environment(), timeout=180)
            self.assertEqual(actual.decode().strip(), REV)
            self.assertEqual(git("symbolic-ref", "HEAD"), branch)
            self.check_history(dest, REV, PARENT, scratch)
            # Read every exported byte separately from Git's index and stat cache.
            files = {}
            for entry in git("ls-tree", "-rz", REV).rstrip(b"\0").split(b"\0"):
                fields, path = entry.split(b"\t", 1)
                mode, kind, oid = fields.split()
                self.assertEqual(kind, b"blob")
                name = os.fsdecode(path)
                item = (dest / name).lstat()
                self.assertTrue(stat.S_ISREG(item.st_mode), name)
                self.assertEqual(bool(item.st_mode & 0o111), mode == b"100755", name)
                files[name] = oid
            self.assertEqual(len(files), 128)
            ids = git("hash-object", "--no-filters", "--", *files, export=dest)
            self.assertEqual(ids.splitlines(), list(files.values()))


if __name__ == "__main__":
    unittest.main(verbosity=2)
