"""Run the unmodified main QML with a fake bridge. No app build or desktop needed."""
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests" / "quick"


def main():
    if sys.platform != "linux" or not os.getuid() or not os.geteuid():
        raise SystemExit("Require an unprivileged Linux test account.")
    runner = next((shutil.which(name) for name in (
        "qmltestrunner6", "/usr/lib/qt6/bin/qmltestrunner", "/usr/lib/qt6/qmltestrunner",
        "qmltestrunner",
    ) if shutil.which(name)), None)
    if not runner:
        raise SystemExit("Qt 6 qmltestrunner not found.")
    with tempfile.TemporaryDirectory(prefix="caeloset-quick-") as directory:
        home = Path(directory)
        module = home / "imports/io/github/desquerteur/caeloset"
        module.mkdir(parents=True)
        (module / "qmldir").write_text(
            "module io.github.desquerteur.caeloset\nSessionProbe 1.0 SessionProbe.qml\n"
        )
        canary = "fixture-" + secrets.token_hex(16)
        data = (ROOT / "core/catalog.json").read_text(encoding="utf-8")
        fixture = (FIXTURES / "SessionProbe.qml.in").read_text(encoding="utf-8")
        fixture = fixture.replace("@CATALOG@", json.dumps(data)).replace("@CANARY@", canary)
        (module / "SessionProbe.qml").write_text(fixture, encoding="utf-8")
        shutil.copyfile(ROOT / "app/qml/main.qml", home / "main.qml")
        for name in ("ReviewFlow.js", "ReviewSheet.qml"):
            shutil.copyfile(ROOT / "app/qml" / name, home / name)
        shutil.copyfile(FIXTURES / "MockReview.js", home / "MockReview.js")
        case = home / "tst_Shell.qml"
        shutil.copyfile(FIXTURES / case.name, case)
        env = {
            "PATH": "/usr/bin:/bin", "HOME": directory, "LANG": "C.UTF-8",
            "XDG_RUNTIME_DIR": directory, "XDG_CONFIG_HOME": str(home / "config"),
            "XDG_CACHE_HOME": str(home / "cache"), "XDG_STATE_HOME": str(home / "state"),
            "QT_QPA_PLATFORM": "offscreen", "QT_QUICK_BACKEND": "software",
            "QT_FORCE_STDERR_LOGGING": "1", "QML_DISABLE_DISK_CACHE": "1",
        }
        run = subprocess.run(
            [runner, "-input", str(case), "-import", str(home / "imports")],
            cwd=home, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            timeout=60, text=True, errors="replace",
        )
        if canary in run.stdout:
            raise SystemExit("FAIL: fixture detail reached Qt logs; output withheld.")
        print(run.stdout.replace(directory, "<profile>"), end="")
        required = ("test_mockReview()", "test_downloadConsent()", "test_developmentBuild()", "test_soundSnapshot()", "test_deviceSummary()", "test_failureMessage()", "test_navigation(wide)", "test_navigation(drawer)")
        passed = [line for line in run.stdout.splitlines() if line.startswith("PASS")]
        if run.returncode or not all(any(name in line for line in passed) for name in required):
            raise SystemExit("FAIL: Qt Quick checks missing or unsuccessful.")
        if any(term in run.stdout for term in ("ReferenceError", "TypeError", "Binding loop")):
            raise SystemExit("FAIL: Qt diagnostic.")
        print("PASS: mock failure message, no fixture detail in logs, wide and narrow key navigation")


if __name__ == "__main__":
    main()
