"""Verify the installed application across a package upgrade in a disposable Linux VM."""
from pathlib import Path
import argparse
import hashlib
import os
import subprocess
import sys

APP = Path("/usr/bin/caeloset")
PROFILE = Path(__file__).resolve().parents[1] / "target" / "upgrade-profile"


def require(condition, reason):
    if not condition:
        raise SystemExit(f"FAIL: {reason}")


def snapshot():
    return {
        str(path.relative_to(PROFILE)): hashlib.sha256(path.read_bytes()).hexdigest()
        for path in (PROFILE / "config").rglob("preferences.ini")
        if path.is_file() and not path.is_symlink()
    }


def finish_launch(receipt, before):
    after = snapshot()
    require(len(after) == 1, "expected exactly one preferences file")
    if before is None:
        with receipt.open("x", encoding="ascii") as stream:
            stream.write(next(iter(after.values())))
    else:
        require(after == before and list(after.values()) == [receipt.read_text(encoding="ascii")],
                "preferences or receipt changed during relaunch")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("save", "load", "removed"))
    step = parser.parse_args().step
    require(sys.platform == "linux" and os.getuid() and os.geteuid(), "non-root Linux only")
    if step == "save":
        PROFILE.mkdir(mode=0o700, parents=True, exist_ok=False)
    require(PROFILE.is_dir() and not PROFILE.is_symlink(), "invalid profile directory")
    require(PROFILE.stat().st_uid == os.getuid() and not PROFILE.stat().st_mode & 0o077,
            "profile must be private")
    receipt = PROFILE / "prefs.sha256"
    before = None if step == "save" else snapshot()
    if before is not None:
        require(len(before) == 1 and list(before.values()) == [receipt.read_text(encoding="ascii")],
                "preferences were modified between launches")
    if step == "removed":
        require(not APP.exists() and not APP.is_symlink(), "executable still installed")
        print("PASS: binary removed and user preferences preserved")
        return
    require(APP.is_file() and not APP.is_symlink(), "missing installed application")
    env = {
        "PATH": "/usr/bin:/bin", "HOME": str(PROFILE), "LANG": "C.UTF-8",
        "XDG_RUNTIME_DIR": str(PROFILE), "XDG_CONFIG_HOME": str(PROFILE / "config"),
        "XDG_CACHE_HOME": str(PROFILE / "cache"), "XDG_DATA_HOME": str(PROFILE / "data"),
        "XDG_STATE_HOME": str(PROFILE / "state"), "QML_DISABLE_DISK_CACHE": "1",
        "QT_QPA_PLATFORM": "offscreen", "QT_QUICK_BACKEND": "software",
        # Some Qt builds otherwise send the test markers only to journald.
        "QT_FORCE_STDERR_LOGGING": "1",
        "CAELOSET_STARTUP_CHECK": "1", "CAELOSET_PREFERENCE_CHECK": step,
    }
    run = subprocess.run([str(APP)], env=env, cwd=PROFILE, timeout=30, text=True,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, errors="replace")
    print(run.stdout, end="")
    print(f"Application exit: {run.returncode}")
    require(run.returncode == 0 and run.stdout.count("CAELOSET_STARTUP_OK") == 1
            and run.stdout.count(f"CAELOSET_PREFERENCES_OK {step}") == 1,
            "startup or preference check")
    require(not any(term in run.stdout for term in
                    ("CAELOSET_STARTUP_FAILED", "TypeError", "ReferenceError", "Binding loop", "Cannot assign",
                     "Only binding to one of multiple key bindings")), "Qt diagnostic")
    finish_launch(receipt, before)
    print(f"PASS: installed application {step} in private profile")


if __name__ == "__main__":
    main()
