# CaeloSet

Native settings for CachyOS, targeting Hyprland and Caelestia first. MIT. This is a **Phase 1 source preview**, not an installer. The UI and core built and started in an isolated Ubuntu test; the target CachyOS desktop and hardware remain untested. See the [implementation record](FEATURES.md), [architecture](ARCHITECTURE.md), [style](style.md), [roadmap](ROADMAP.md) and [dependency inventory](THIRD_PARTY.md).

The Qt Quick interface connects to a Rust core through CXX-Qt. The preview includes bilingual navigation and search. Most settings are still planned. This is an independent community project, not an official CachyOS or Caelestia product.

## Downloads and updates

The first installable build and subsequent versions will appear under [GitHub Releases](https://github.com/desquerteur/caeloset/releases). No package has been released yet. In-app updates are planned for Phase 3. Commits on main are development snapshots, not releases.

## Development checks

Use an isolated Linux environment with Rust 1.89 or newer (check resolved dependency requirements), Cargo, a C++17 compiler and shared Qt 6.5+ development tools with Qt Core, Gui, Qml, Quick, Quick Controls, Layouts and QtCore QML imports. Prefer the current supported Qt 6 release. Python 3.11+ is needed only for the source audit. No helper installation is required to open the UI.

1. Run `python3 tools/check_sources.py` for catalogue, manifest, policy and reference checks.
2. On the first build resolve the workspace with `cargo generate-lockfile`; review and retain Cargo.lock before distributing anything. Run `cargo deny check licenses` using cargo-deny; inspect native libraries and plugins separately.
3. Run `cargo test --locked -p caeloset-core -p caeloset-helper`, then `QT_VERSION_MAJOR=6 cargo build --locked -p caeloset`. See the verification record for which checks have run; the full workspace has not yet been tested.
4. For a headless check, run `python3 tools/startup_check.py` as a regular user with the Qt offscreen plugin installed. This checks QML startup and navigation with isolated session data, not hardware.
5. In a disposable graphical session, run `./target/debug/caeloset` as a regular user. Check Ctrl+F, EN/DE searches, drawer and keyboard access, palette changes, missing-service states, expert details and preference persistence. Never run the UI as root.

To exercise service detection without contacting the system bus, run `dbus-run-session -- env CAELOSET_PRIVATE_BUS_TEST=1 cargo test --locked -p caeloset-core private_bus_lists_only_requested_active_names -- --ignored` in the test environment. Confirm the test actually ran; this fixture does not test polkit.

The helper is a separate, check-only prototype. Do not install its policy files on a daily-use system. No update, driver or RGB writes exist.
