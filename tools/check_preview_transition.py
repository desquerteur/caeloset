"""Read-only postconditions for an authorized, disposable preview update trial.

Run after check_upgrade.py save and before check_upgrade.py load. This does not
perform an update or establish its origin. Retain the independent UI, backend
and package-manager records for each transition.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from check_upgrade import APP, PROFILE, require, snapshot

NAME = "caeloset-preview"
REVISION = Path("/usr/share/doc/caeloset-preview/REVISION")
BASELINE = PROFILE / "preview-baseline.json"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inventory(data, revision):
    rows = data.splitlines()
    current = [line for line in rows if line.split(" ", 1)[0] == NAME]
    require(current == [f"{NAME} 0.1.0preview.{revision}-1"], "unexpected preview version")
    others = sorted(line for line in rows if line not in current)
    require(others and all(re.fullmatch(r"[^\s]+ [^\s]+", row) for row in others),
            "invalid package inventory")
    return digest("\n".join(others).encode())


def query(*args):
    return subprocess.check_output(
        ["/usr/bin/pacman", *args], env={"LC_ALL": "C", "PATH": "/usr/bin"},
        stdin=subprocess.DEVNULL, timeout=30, text=True,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("baseline", "unchanged", "upgraded"))
    parser.add_argument("commit", help="Reviewed source commit for the expected installed build")
    parser.add_argument("binary", help="SHA-256 of usr/bin/caeloset from independent package review")
    args = parser.parse_args()
    require(sys.platform == "linux" and os.getuid() and os.geteuid(), "non-root Linux only")
    require(os.getenv("CAELOSET_SIGNED_TRIAL") == "1", "requires isolated trial")
    require(re.fullmatch("[0-9a-f]{40}", args.commit) and re.fullmatch("[0-9a-f]{64}", args.binary),
            "invalid review inputs")
    require(PROFILE.is_dir() and not PROFILE.is_symlink() and PROFILE.stat().st_uid == os.getuid()
            and not PROFILE.stat().st_mode & 0o077, "require private preferences fixture")
    require(not Path("/var/lib/pacman/db.lck").exists(), "package transaction still active")
    revision = 2 if args.step == "upgraded" else 1
    for path in (APP, REVISION):
        require(path.is_file() and not path.is_symlink() and path.stat().st_uid == 0
                and not path.stat().st_mode & 0o022, "unexpected file ownership")
        require(query("-Qqo", str(path)) == NAME + "\n", "unexpected package owner")
    require(REVISION.read_bytes() == f"{args.commit}\n0.1.0-preview.{revision}\n".encode(),
            "installed source or revision mismatch")
    require(digest(APP.read_bytes()) == args.binary, "installed executable differs from review")
    prefs = snapshot()
    require(len(prefs) == 1 and list(prefs.values()) == [(PROFILE / "prefs.sha256").read_text()],
            "preference receipt mismatch")
    state = {
        "other_packages": inventory(query("-Q"), revision),
        "preferences": prefs,
        "pacman_conf": digest(Path("/etc/pacman.conf").read_bytes()),
    }
    receipt = {"state": state, "binary": args.binary, "commit": args.commit}
    if args.step == "baseline":
        with BASELINE.open("x", encoding="utf-8") as stream:
            json.dump(receipt, stream, sort_keys=True)
    else:
        require(BASELINE.is_file() and not BASELINE.is_symlink(), "missing baseline")
        previous = json.loads(BASELINE.read_text(encoding="utf-8"))
        require(previous["state"] == state, "package inventory, preferences or pacman.conf changed")
        if args.step == "unchanged":
            require(previous == receipt, "rejected update changed the original build")
        else:
            require(previous["binary"] != args.binary, "upgrade did not change executable")
    print(f"PASS: preview {args.step} {args.commit} {args.binary}")


if __name__ == "__main__":
    main()
