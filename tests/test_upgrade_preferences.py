"""Check preference evidence using temporary files only. No app or package manager."""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import check_upgrade as trial


class PreferenceReceipt(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        profile = Path(directory.name)
        override = patch.object(trial, "PROFILE", profile)
        override.start()
        self.addCleanup(override.stop)
        self.prefs = profile / "config" / "preferences.ini"
        self.prefs.parent.mkdir()
        self.prefs.write_bytes(b"theme=2")
        self.receipt = profile / "prefs.sha256"
        trial.finish_launch(self.receipt, None)
        self.original = self.receipt.read_bytes()
        self.before = trial.snapshot()

    def test_unchanged_load_and_no_second_save(self):
        trial.finish_launch(self.receipt, self.before)
        with self.assertRaises(FileExistsError):
            trial.finish_launch(self.receipt, None)
        self.assertEqual(self.receipt.read_bytes(), self.original)

    def test_changed_content_cannot_replace_baseline(self):
        self.prefs.write_bytes(b"theme=1")
        with self.assertRaises(SystemExit):
            trial.finish_launch(self.receipt, self.before)
        self.assertEqual(self.receipt.read_bytes(), self.original)

    def test_same_content_at_different_path(self):
        nested = self.prefs.parent / "other"
        nested.mkdir()
        self.prefs.rename(nested / self.prefs.name)
        with self.assertRaises(SystemExit):
            trial.finish_launch(self.receipt, self.before)

    def test_changed_receipt_during_load(self):
        self.receipt.write_bytes(b"changed")
        with self.assertRaises(SystemExit):
            trial.finish_launch(self.receipt, self.before)


if __name__ == "__main__":
    unittest.main()
