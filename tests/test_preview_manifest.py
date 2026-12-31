"""Exercise the unsigned preview writer with a one-byte stand-in, not an Arch package."""
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from prepare_preview import manifest


class ManifestSize(unittest.TestCase):
    # 199 bytes of fixed JSON plus 8192 bytes of escaped quotes,
    # 7990 bytes of escaped backslashes and three UTF-8 bytes for the suffix.
    en = '"' * 4096
    de = "\\" * 3995 + "\u00e4x"

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.package = Path(directory.name) / "caeloset-preview-0.1.0preview.2-1-x86_64.pkg.tar.zst"
        self.package.write_bytes(b"x")
        self.output = self.package.with_name("caeloset-preview.json")

    def test_exact_limit_including_any_line_ending(self):
        manifest(2, self.package, self.en, self.de)
        data = self.output.read_bytes()
        self.assertEqual(len(data), 16384)
        self.assertTrue(data.endswith(b"}"))
        self.assertEqual(json.loads(data)["notes_de"], self.de)

    def test_one_byte_over_creates_nothing(self):
        with self.assertRaisesRegex(SystemExit, "16384"):
            manifest(2, self.package, self.en, self.de + "x")
        self.assertFalse(self.output.exists())

    def test_rejection_preserves_existing_manifest(self):
        self.output.write_bytes(b"reviewed")
        with self.assertRaisesRegex(SystemExit, "16384"):
            manifest(2, self.package, self.en, self.de + "x")
        with self.assertRaises(FileExistsError):
            manifest(2, self.package, "Changes", "Updates")
        self.assertEqual(self.output.read_bytes(), b"reviewed")


if __name__ == "__main__":
    unittest.main()
