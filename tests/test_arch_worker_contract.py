"""Synthetic wire oracle and structural checks. Never execute the worker or pacman."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
WORKER = (ROOT / "standalone/arch-transaction/worker.c").read_text(encoding="utf-8")
ENDPOINT = (ROOT / "core/src/preview/transaction.rs").read_text(encoding="utf-8")
HASH = b"ab" * 32
NONCE = b"42" * 16


def transcript(old, new, digest=HASH, nonce=NONCE):
    if (type(old) is not int or type(new) is not int or not 0 < old < new <= 2**32 - 1
            or not re.fullmatch(rb"[0-9a-f]{64}", digest)
            or not re.fullmatch(rb"[0-9a-f]{32}", nonce)):
        raise ValueError("noncanonical offer")
    row = b"%s caeloset-preview x86_64 0.1.0preview.%d-1 0.1.0preview.%d-1 %s 0\n" % (
        nonce, old, new, digest)
    return (b"PREPARE1 %d %d %s\n" % (old, new, digest), b"PLAN1 " + row, b"COMMIT1 " + row)


def accepts(messages, explicit, elapsed, same_sender, live):
    return (explicit is True and 0 <= elapsed < 60 and same_sender and live
            and messages == transcript(1, 2))


class Protocol(unittest.TestCase):
    def test_exact_consent(self):
        frames = transcript(1, 2)
        self.assertTrue(accepts(frames, True, 59, True, True))
        for args in [(False, 1, True, True), (1, 1, True, True), (True, 60, True, True),
                     (True, 1, False, True), (True, 1, True, False)]:
            self.assertFalse(accepts(frames, *args))

    def test_each_frame_is_exact(self):
        frames = transcript(1, 2)
        for i, frame in enumerate(frames):
            for bad in [frame[:-1], frame + frame, frame.replace(b" ", b"\t", 1),
                        frame + b"\0", frame.upper(), b"/tmp/file\n",
                        transcript(1, 3)[i], transcript(1, 2, b"cd"*32)[i]]:
                changed = frames[:i] + (bad,) + frames[i+1:]
                self.assertFalse(accepts(changed, True, 0, True, True))
        for replay in [transcript(1, 2, nonce=b"67"*16)[2], frames[2].replace(b" 0\n", b" 1\n"),
                       frames[2].replace(b"x86_64", b"any"), frames[2].replace(b"preview ", b"other ")]:
            self.assertFalse(accepts(frames[:2] + (replay,), True, 0, True, True))

    def test_bounds_and_tokens(self):
        for args in [(0, 1), (2, 1), (1, 1), (1, 2**32), (True, 3), (1, 2, HASH.upper()),
                     (1, 2, HASH, b"0"*33), (1, 2, HASH + b"\n")]:
            with self.assertRaises(ValueError):
                transcript(*args)
        for frame in transcript(2**32-2, 2**32-1):
            self.assertLessEqual(len(frame), 255)
        for token in ["PREPARE1", "PLAN1 ", "COMMIT1 ", "caeloset-preview", "x86_64"]:
            self.assertIn(token, WORKER)
            self.assertIn(token, ENDPOINT)

    def test_source_has_one_transaction_and_two_inspections(self):
        for name in ["init", "prepare", "commit", "release"]:
            self.assertEqual(WORKER.count(f"alpm_trans_{name}("), 1)
        self.assertIn("alpm_trans_init(h, 0)", WORKER)
        body = WORKER.split("static bool transact(", 1)[1].split("int main(", 1)[0]
        for marker in ["alpm_pkg_load(", "alpm_add_pkg(", "alpm_trans_prepare(",
                       "exact(h, pkg, o)", "consent(o,", "exact(h, pkg, o)",
                       "lock_matches(lock)", "alpm_trans_commit("]:
            self.assertIn(marker, body)
            body = body.split(marker, 1)[1]
        for forbidden in ["ALPM_TRANS_FLAG_", "ALPM_SIG_PACKAGE_OPTIONAL", "system(",
                          "popen(", "execve(", "alpm_register_syncdb("]:
            self.assertNotIn(forbidden, WORKER)

    def test_standalone_not_in_app_build_or_public_bus(self):
        for path in ["Cargo.toml", "app/Cargo.toml", "core/Cargo.toml", "helper/Cargo.toml",
                     "app/build.rs", "packaging/preview/PKGBUILD.in", "tools/prepare_preview.py"]:
            text = (ROOT / path).read_text(encoding="utf-8")
            self.assertNotRegex(text, r"standalone/|libalpm|pacutils|worker\.c")
        self.assertNotIn("Command::", ENDPOINT)
        self.assertNotIn("COMMIT1", (ROOT / "helper/src/main.rs").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
