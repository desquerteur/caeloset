"""Lightweight repository checks. Does not compile or execute CaeloSet."""
import json
from pathlib import Path
import re
import tomllib
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]


def read(path):
    return (ROOT / path).read_text(encoding="utf-8-sig")


def check(ok, description):
    if not ok:
        raise SystemExit(f"FAILED: {description}")


workspace = tomllib.loads(read("Cargo.toml"))["workspace"]
for crate in workspace["members"]:
    tomllib.loads(read(f"{crate}/Cargo.toml"))
    check(any((ROOT / crate / "src").glob("*.rs")), crate)
tomllib.loads(read("deny.toml"))
catalog = json.loads(read("core/catalog.json"))
routes = catalog["sections"]
check(len(routes) == len({row["id"] for row in routes}) == 18, "route count and IDs")
check(routes[0]["id"] == "system", "start route")
check(catalog["de"].keys() == catalog["en"].keys(), "message parity")
check(catalog["de"]["updateStates"].keys() == catalog["en"]["updateStates"].keys(), "update message parity")
for row in routes:
    for locale in ("en", "de"):
        check(len(row[locale]) == 2 and all(row[locale]), row["id"])
ui = read("app/qml/main.qml")
for key in set(re.findall(r"\btrText\.(\w+)", ui)):
    check(all(catalog[lang].get(key) for lang in ("de", "en")), key)
for term, route in [
    ("Device Manager", "drivers"), ("Tastaturlayout", "input"),
    ("Lautstärke pro App", "sound"), ("Autostart", "apps"),
    ("OpenRGB", "personalisation"), ("in-app update", "updates"),
]:
    row = next(item for item in routes if item["id"] == route)
    check(term.lower() in " ".join(row["en"] + row["de"] + [row["tags"]]).lower(), term)
helper = read("helper/src/main.rs")
policy = ET.fromstring(read("helper/policy/io.github.desquerteur.caeloset.policy"))
check(policy.find("action").get("id") in helper, "polkit action")
check(policy.findtext("action/defaults/allow_active") == "auth_admin", "active policy")
for field in ("allow_any", "allow_inactive"):
    check(policy.findtext(f"action/defaults/{field}") == "no", field)
bus = ET.fromstring(read("helper/policy/io.github.desquerteur.CaeloSet.Helper1.conf"))
rule = bus.find("policy/allow[@send_member='CheckAccess']")
check(rule is not None, "bus method")
for key in ("send_interface", "send_destination", "send_path"):
    check(rule.get(key) in helper, key)
for doc in ["README.md", "FEATURES.md", "ARCHITECTURE.md", "ROADMAP.md", "style.md"]:
    for link in re.findall(r"\]\(([^)#]+)\)", read(doc)):
        if "://" not in link:
            check((ROOT / link).exists(), f"{doc}: {link}")
print("PASS: manifests, 18 routes, EN/DE catalogue, aliases, policy XML and local links")
