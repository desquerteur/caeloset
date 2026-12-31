"""Freeze reviewed source or describe a separately inspected, unsigned Arch package.

Never builds, installs, signs, uploads, fetches, imports keys or changes pacman policy.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]
INPUTS = """Cargo.toml Cargo.lock LICENSE THIRD_PARTY.md
app/Cargo.toml app/build.rs app/src/main.rs app/src/bridge.rs app/src/no_audio.cpp
app/src/pulse.h app/qml/main.qml core/Cargo.toml core/catalog.json core/src/lib.rs
core/src/audio.rs core/src/system.rs core/src/preview.rs core/src/preview/delivery.rs core/src/preview/check.rs core/src/preview/transfer.rs core/src/preview/package.rs core/src/preview/transaction.rs helper/Cargo.toml
helper/src/main.rs helper/src/private_bus.rs packaging/preview/caeloset.desktop""".split()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def freeze(revision, dest):
    commit = git("rev-parse", "--verify", "HEAD").decode().strip()
    if not re.fullmatch("[0-9a-f]{40}", commit) or git("status", "--porcelain"):
        raise SystemExit("Require a clean checkout at a reviewed commit.")
    epoch = int(git("show", "-s", "--format=%ct", commit))
    files = {path: git("show", f"{commit}:{path}") for path in INPUTS}
    files["REVISION"] = f"{commit}\n0.1.0-preview.{revision}\n".encode()
    template = git("show", f"{commit}:packaging/preview/PKGBUILD.in").decode()
    dest.mkdir(mode=0o700, parents=True, exist_ok=False)
    archive = dest / "caeloset-source.tar"
    with tarfile.open(archive, "x") as tar:
        for path, data in sorted(files.items()):
            item = tarfile.TarInfo("caeloset/" + path)
            item.size, item.mtime, item.mode = len(data), epoch, 0o644
            tar.addfile(item, io.BytesIO(data))
    with tarfile.open(archive) as tar:
        assert len(tar.getmembers()) == len(files)
        for item in tar:
            assert item.isfile() and tar.extractfile(item).read() == files[item.name.removeprefix("caeloset/")]
    recipe = template.replace("@REVISION@", str(revision)).replace("@SHA256@", sha(archive))
    (dest / "PKGBUILD").write_bytes(recipe.encode())
    (dest / "SOURCE_DATE_EPOCH").write_bytes(f"{epoch}\n".encode())
    print(commit, sha(archive), sha(dest / "PKGBUILD"))


def manifest(revision, package, notes_en, notes_de):
    expected = f"caeloset-preview-0.1.0preview.{revision}-1-x86_64.pkg.tar.zst"
    if package.name != expected or package.is_symlink() or not package.is_file():
        raise SystemExit("Expected the reviewed regular package file.")
    size = package.stat().st_size
    if not 0 < size <= 268435456:
        raise SystemExit("Invalid package size.")
    for notes in [notes_en, notes_de]:
        if not notes.strip() or len(notes.encode()) > 4096 or not notes.isprintable():
            raise SystemExit("Provide a short single-line release note in each language.")
    data = {"schema": "caeloset-preview-v1", "target": "cachyos-x86_64",
            "version": f"0.1.0-preview.{revision}", "sha256": sha(package), "size": size,
            "notes_en": notes_en, "notes_de": notes_de}
    # Escaping quotes and backslashes can exceed the client's manifest limit
    # even when both release notes pass their individual UTF-8 checks.
    payload = json.dumps(data, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    if len(payload) > 16384:
        raise SystemExit("Manifest exceeds 16384 bytes. Shorten the release notes.")
    output = package.with_name("caeloset-preview.json")
    with output.open("xb") as stream:
        stream.write(payload)
    print(data["sha256"], sha(output))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision", type=int)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("freeze").add_argument("dest", type=Path)
    describe = commands.add_parser("manifest")
    describe.add_argument("package", type=Path)
    describe.add_argument("--en", required=True)
    describe.add_argument("--de", required=True)
    args = parser.parse_args()
    if not 1 <= args.revision < 2**32:
        parser.error("Revision must be a positive 32-bit integer.")
    if args.action == "freeze":
        freeze(args.revision, args.dest)
    else:
        manifest(args.revision, args.package, args.en, args.de)
