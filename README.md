# CaeloSet

Native settings for CachyOS, targeting Hyprland and Caelestia first. MIT. This is a **Phase 2 source preview**, not an installer. The app started offscreen on Ubuntu and CachyOS Server. The target Hyprland desktop, Caelestia integration and real hardware remain untested. See the [implementation record](FEATURES.md), [architecture](ARCHITECTURE.md), [style](style.md), [roadmap](ROADMAP.md) and [dependency inventory](THIRD_PARTY.md).

The Qt Quick interface connects to a Rust core through CXX-Qt. The preview includes bilingual navigation and search. Most settings are still planned. This is an independent community project, not an official CachyOS or Caelestia product.

## Downloads and updates

The first installable build and subsequent versions will appear under [GitHub Releases](https://github.com/desquerteur/caeloset/releases). No package has been released yet. An in-app update is a requirement for the first preview, not yet available. Commits on main are development snapshots, not releases.

## Preparing an unsigned review candidate

Maintainers only: from a clean, reviewed checkout use Python 3.11+ and `python3 tools/prepare_preview.py 1 freeze /path/to/new-directory`. The [recipe](packaging/preview/PKGBUILD.in) pins a source archive from the exact commit and excludes the live audio adapter. Pre-fetch [locked Cargo dependencies](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html) from that archive in a clean, unprivileged x86-64 CachyOS build environment. Set the supplied source epoch, a clean Cargo target directory under the extracted source tree and project-only packager metadata. Use makepkg without installing, signing or skipping tests. Do not distribute this unsigned build.

Inspect the built package, metadata, runtime dependencies, licence notices and file list independently. Only then use `python3 tools/prepare_preview.py 1 manifest PATH-TO-PACKAGE --en "Notes" --de "Hinweise"`. The tool records size and SHA-256, not trust or provenance. The reviewer must match the commit and package to the build record. Separate authorization and detached signatures on the package and exact manifest bytes are required. No signing keys belong in the build environment.

Managed preview builds can check for updates on request. Only the matching pacman-owned executable is eligible. The check contacts GitHub’s public release index and, for a candidate, retrieves the manifest and detached signature over HTTPS. Choose **Download and verify** to retrieve the package separately. The app checks the same offer again, then verifies the package signature, size and digest in temporary storage. After verification, discard the download, check again or exit normally to remove it. Interrupting a transfer by terminating the process can leave temporary files behind. No installer is connected yet. A development checkout has no update channel.

## Disposable signature checks

Only in an authorized throwaway guest, use a separately provisioned public keyring at `/etc/caeloset/preview/release.gpg` and a sibling `fingerprints` file (full primary then current signing subkey, one uppercase fingerprint per line). Both and their containing directories must be root-owned and not writable by group or others. Never put a private key in this environment.

Provide the unsigned review inputs with separate signatures in `/var/lib/caeloset-trial`: `caeloset-preview.json` and `caeloset-preview-0.1.0preview.2-1-x86_64.pkg.tar.zst`, each with a matching `.sig` and an unrelated signer's `.foreign.sig`. As the unprivileged test user run `CAELOSET_SIGNED_TRIAL=1 cargo test --locked -p caeloset-core -- --ignored --exact preview::delivery::tests::signed_trial_artifacts`. Require one passing test, not zero. This exercises verification, not installation. No production trust or proof of an in-app upgrade follows from a fixture test.

### Transaction contract (not enabled)

The [independent Arch worker](standalone/arch-transaction/README.md) is source for review, not part of the MIT app package. Its linked executable requires GPL-2.0-or-later distribution. The [MIT protocol endpoint](core/src/preview/transaction.rs) does not launch the worker. The [isolated trial](standalone/arch-transaction/TRIAL.md) and live integration are pending.

Run `python3 -B tests/test_arch_worker_contract.py` for synthetic protocol vectors and source checks, then `python3 -B tests/test_preview_transaction.py` for the expected same-transaction behavior. The fixture never launches pacman. It requires the same locked handle, original sender, exact package, versions, digest and explicit confirmation. A changed plan, another transaction, lost authorization, disconnect or timeout must cancel. A separate printout, a terminal prompt or a hook alone does not establish this contract. No production backend has been approved.

### Inactive confirmation fixture

Run `node tests/test_review_client.cjs` (Node 26, no external modules) for the
[client transitions](app/qml/ReviewFlow.js) and an [in-memory mock](tests/quick/MockReview.js).
There is no D-Bus connection or polkit grant in this fixture. Only the fake broker
checks a simulated authority and consumes a simulated transaction. The test-only
[review sheet](app/qml/ReviewSheet.qml) and its JavaScript are absent from
the app build and frozen preview. The Linux Quick runner exercises the sheet
separately. Neither a simulated delivery nor a closed sheet verifies installation.

### Preview transition trial

In a separately approved disposable guest only, keep private keys outside the guest. Obtain both source revisions and executable hashes from independent review, not the installed files. Set `CAELOSET_SIGNED_TRIAL=1`. After installing the signed first build and running `python3 tools/check_upgrade.py save`, run `python3 tools/check_preview_transition.py baseline COMMIT_A BINARY_SHA256_A`. Preserve the baseline independently. The following steps require the real app and approved installer; they are not yet runnable as a complete trial.

1. Exercise cancellation, modified package and unrelated signer separately through the UI. After each, require the expected rejection or cancellation and run the same checker with `unchanged COMMIT_A BINARY_SHA256_A`. Any failure stops the trial.
2. Initiate the approved update from the UI with the same profile. Retain the UI, authorization and package transaction evidence. Never substitute a manual upgrade.
3. Before relaunch, run the checker with `upgraded COMMIT_B BINARY_SHA256_B`, then `python3 tools/check_upgrade.py load`. Require both checks and independently compare release identity, full effective policy and transaction records. The checker compares installed state and the main pacman configuration file only; it cannot prove the update route, trust configuration or absence of transient changes.

## Development checks

Use an isolated Linux environment with Rust 1.89 or newer (check resolved dependency requirements), Cargo, a C++17 compiler, shared libpulse with development headers and shared Qt 6.5+ development tools with Qt Core, Gui, Qml, Quick, Quick Controls, Layouts and QtCore QML imports. Prefer the current supported Qt 6 release. Python 3.11+ runs the source audit and UI test scripts. No helper installation is required to open the UI.

1. Run `python3 tools/check_sources.py` for catalogue, manifest, policy and reference checks.
2. Use the committed `Cargo.lock` for repeatable dependency resolution. Run `cargo deny check licenses` using cargo-deny; inspect native libraries and plugins separately.
3. Run `cargo test --locked -p caeloset-core -p caeloset-helper`, then `QT_VERSION_MAJOR=6 cargo build --locked -p caeloset`. See the verification record for the exact revisions tested.
4. For a headless check, run `python3 tools/startup_check.py` as a regular user with the Qt offscreen plugin installed. This checks QML startup and navigation with isolated session data, not hardware.
5. In a disposable graphical session, run `./target/debug/caeloset` as a regular user. Check Ctrl+F, EN/DE searches, drawer and keyboard access, palette changes, missing-service states, expert details and preference persistence. Never run the UI as root.

To exercise service detection without contacting the system bus, run `dbus-run-session -- env CAELOSET_PRIVATE_BUS_TEST=1 cargo test --locked -p caeloset-core private_bus_lists_only_requested_active_names -- --ignored` in the test environment. Confirm the test actually ran; this fixture does not test polkit.

The helper is a separate, check-only prototype. Do not install its policy files on a daily-use system. No update, driver or RGB writes exist.

## Sound inventory development

The Sound page reads the local Unix socket under the session runtime directory on demand. A development test requires a disposable, unprivileged session with no physical audio devices, two virtual outputs described as `CaeloSetA` and `CaeloSetB`, no non-monitor inputs and two active playback clients named `PlayerA` and `PlayerB`. Only in that environment, run `CAELOSET_AUDIO_FIXTURE=1 cargo test --locked -p caeloset -- --ignored --exact bridge::tests::virtual_inventory` and check that one test ran. This tests the read adapter, not routing or volume changes.

## Additional isolated checks

On an isolated Linux test machine as an unprivileged user, run:

- `python3 -B tools/check_quick.py` with Qt Quick Test and the offscreen plugin installed. This loads the same QML file against a fake session bridge in a temporary directory. It checks the search field's accessible name and keyboard navigation at two widths, a synthetic error and whether a test marker reached the logs. It is not a screen reader or compositor test.
- `cargo test --locked -p caeloset-helper -- --ignored --exact private_bus::private_authority_checks_the_actual_caller` with dbus-daemon available. The test runs two clients against the check-only method and an isolated mock authority on a newly spawned private bus. It never installs policy or starts the system service. Check that one test actually ran.
