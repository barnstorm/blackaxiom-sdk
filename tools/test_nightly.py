"""Run with python tools/test_nightly.py. No network, compiler or sibling repositories required."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest import mock

import nightly


class Plan(unittest.TestCase):
    def test_an_untested_python_commit_changes_nothing(self):
        held = {"blackaxiom-python": "p1", "blackaxiom-omen": "o1", "blackaxiom-godot": "g1", "blackaxiom-sigil": "s1"}
        heads = {"blackaxiom-python": "p2", "blackaxiom-godot": "g1", "blackaxiom-sigil": "s1"}
        self.assertEqual(nightly.wanted(held, heads, False, {}), held)
        self.assertEqual(nightly.wanted(held, heads, True, {"blackaxiom-omen": "o2"}),
                         held | {"blackaxiom-python": "p2", "blackaxiom-omen": "o2"})
        self.assertEqual(nightly.wanted(held, heads | {"blackaxiom-godot": "g2"}, False, {}), held | {"blackaxiom-godot": "g2"})

    def test_only_our_own_main_branch_counts_as_tested(self):
        def row(branch="main", source=1, expired=False, name="tested-abc-1"):
            return {"name": name, "expired": expired, "workflow_run": {
                "head_branch": branch, "head_repository_id": source, "repository_id": 1}}
        self.assertTrue(nightly.tested("abc", [row()]))
        for bad in (row(source=2), row(branch="topic"), row(expired=True), row(name="tested-abd-1")):
            self.assertFalse(nightly.tested("abc", [bad]))


class Land(unittest.TestCase):
    def test_only_generated_files_land(self):
        with TemporaryDirectory(ignore_cleanup_errors=True) as tmp, mock.patch.object(nightly, "SDK", Path(tmp) / "sdk"):
            nightly.SDK.mkdir()
            git = lambda *args: nightly.run("git", *args, cwd=nightly.SDK)
            with mock.patch.object(nightly, "git", git):
                git("init", "-q", "-b", "main")
                for key, value in (("user.name", "t"), ("user.email", "t@example.invalid"), ("core.autocrlf", "false")):
                    git("config", key, value)

                def commit(name, text):
                    (nightly.SDK / name).parent.mkdir(exist_ok=True)
                    (nightly.SDK / name).write_text(text)
                    git("add", "-A")
                    git("commit", "-qm", "x")
                    return git("rev-parse", "HEAD")
                base = commit("README.md", "a")
                for name, allowed in (("README.md", False), ("tools/x.py", False), ("schemas/x.json", True)):
                    made = commit(name, "b")
                    bundle = Path(tmp) / "b.bundle"
                    git("bundle", "create", bundle, f"{base}..HEAD")
                    git("reset", "-q", "--hard", base)
                    if allowed:
                        nightly.land(bundle, made)
                        self.assertEqual(git("rev-parse", "HEAD"), made)
                    else:
                        with self.assertRaisesRegex(SystemExit, "may not change"):
                            nightly.land(bundle, made)


if __name__ == "__main__":
    unittest.main()
