"""Run one offscreen launch of the actual application as an isolated guest user."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "target/debug/caeloset"


def main():
    if sys.platform != "linux" or os.getuid() == 0 or os.geteuid() == 0:
        raise SystemExit("Require the approved Linux guest and an unprivileged user.")
    if not APP.is_file():
        raise SystemExit("Missing debug executable; no startup attempted.")
    with tempfile.TemporaryDirectory(prefix="caeloset-smoke-") as home:
        env = {
            "PATH": "/usr/bin:/bin",
            "HOME": home,
            "LANG": "C.UTF-8",
            "XDG_RUNTIME_DIR": home,
            "XDG_CONFIG_HOME": home + "/config",
            "XDG_CACHE_HOME": home + "/cache",
            "XDG_DATA_HOME": home + "/data",
            "XDG_STATE_HOME": home + "/state",
            "QT_QPA_PLATFORM": "offscreen",
            # Some Qt builds otherwise send the test markers only to journald.
            "QT_FORCE_STDERR_LOGGING": "1",
            "QT_QUICK_BACKEND": "software",
            "QML_DISABLE_DISK_CACHE": "1",
            "CAELOSET_STARTUP_CHECK": "1",
        }
        try:
            run = subprocess.run(
                [str(APP)], cwd=home, env=env, stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT, text=True, errors="replace", timeout=30,
            )
        except subprocess.TimeoutExpired:
            raise SystemExit("FAIL: startup did not exit within 30 seconds.")
        print(run.stdout, end="")
        print(f"Application exit: {run.returncode}")
        if run.returncode != 0:
            raise SystemExit(f"FAIL: application exit {run.returncode}")
        if run.stdout.count("CAELOSET_STARTUP_OK") != 1:
            raise SystemExit("FAIL: startup marker missing or repeated")
        errors = ("CAELOSET_STARTUP_FAILED", "ReferenceError", "TypeError",
                  "Binding loop", "is not a type", "Cannot assign", "Failed to load",
                  "Only binding to one of multiple key bindings",
                  "Unable to assign", "module is not installed")
        if any(message in run.stdout for message in errors):
            raise SystemExit("FAIL: Qt runtime diagnostic; review output.")
        print("PASS: offscreen QML startup, isolated worker, catalogue, search and navigation")


if __name__ == "__main__":
    main()
