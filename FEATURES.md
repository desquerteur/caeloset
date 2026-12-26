# CaeloSet — implementation record

Updated 2026-12-26. **Source** means written, without a behavior-specific runtime check. **Verified** requires a recorded test result and platform. **Planned** does not imply support. Update this ledger in the same change as every implementation, including limitations and how it was checked.

| Area | State | Implementation / remaining work |
|---|---|---|
| Window and navigation | Startup verified | [QML](app/qml/main.qml): 17 category routes plus app preferences, narrow drawer, keyboard search and planned-page explanations. No system-changing controls. Keyboard search passed at two widths with a mock bridge. Full focus order, scaling and screen readers remain open. |
| Search and language | Search and saved language verified | [Catalogue](core/catalog.json) and [Rust search](core/src/lib.rs): EN/DE titles, summaries and aliases including Device Manager, RGB, audio and input; app preferences persisted via Qt Settings. The [offscreen upgrade test](tools/check_upgrade.py) verified German UI language, dark theme selection and expert mode across two installed builds in a disposable profile. |
| Appearance | Preference persistence verified | Light/dark and automatic palette, bounded Caelestia colour reads, last good data retained on transient parse errors. Polls every 10 seconds in automatic mode while focused; directory watcher, contrast validation, reduced motion and typography review pending. |
| Session evidence | Private bus and unit tests passed | Worker → [CXX-Qt](app/src/bridge.rs); desktop/session hints, same-user Quickshell process heuristic, optional battery evidence and active system bus names. An opt-in private-bus test verified absent and active test services without touching the system bus. No proof of hardware compatibility; non-standard launchers may be missed. First target: CachyOS + Hyprland + Caelestia. |
| Device summary | Source, Phase 2 | [Linux reads](core/src/system.rs) on the existing worker: operating system, first reported CPU model, usable memory and kernel release. Refreshed at startup and on request. Missing values are not zero. Distinguish unavailable service/battery reads from a completed scan. No persistent device identifiers. Parser and Qt fixture checks added, not run yet. |
| Expert view | Preference persistence verified | Session type, running known services and battery evidence on System. No admin controls or command execution. |
| Logs | Synthetic failure checked | Fixed error identifiers for root UI, QML load and worker creation; no command lines or user input logged by these events. A synthetic service detail did not reach captured Qt output. Full activity history and production logging checks pending. |
| Privilege boundary | Mock authority verified | [Helper](helper/src/main.rs) and [policy drafts](helper/policy): non-interactive CheckAccess only, sender from the message header, deny on errors or challenges, no privileged mutations. No deployment, UI integration or authorization cache. Real polkit and deployment tests in a disposable VM are required before installation. |
| Tests | Partial | [Source audit](tools/check_sources.py) and UI smoke passed at the revision below. The Rust unit tests, helper compilation and private-bus fixture passed on CachyOS Server. The [Qt Quick fixture](tools/check_quick.py) for keyboard search and failure handling and the [mock authority test](helper/src/private_bus.rs) passed with the limitations below. Assistive technology and real hardware remain open. |
| App mixer | Planned, Phase 2 | Change one app without affecting another or the output device. |
| Package lifecycle | Verified on CachyOS Server | Installed A, started it offscreen, upgraded with pacman, started B with the same preferences, then removed the package and checked for leftovers. Test packages only. |
| CaeloSet self-updates | Planned, Phase 3 | Check for a newer version in the app, show changes, obtain consent, download and install through a trusted channel, confirm version after restart. No manual release download. No update channel or installer yet. |
| Autostart | Planned, Phase 4 | Per-app switches only on supported desktops; verify after sign-in. |
| Keyboard layout | Planned, Phase 5 | Select and switch layouts without changing CaeloSet's display language. |
| RGB lighting | Planned, Phase 5 | Optional [OpenRGB integration](https://openrgb.org/sdk.html) under Personalisation. Exact devices unverified. |
| Other settings | Planned | See [roadmap](ROADMAP.md). Searchability is not implementation. |

## Validation record

On 2026-12-26 the Python 3.13 source audit passed for manifests, 18 routes, EN/DE catalogue, aliases, policy XML and local links.

**Build and [offscreen startup](tools/startup_check.py) passed at [6626136](https://github.com/desquerteur/caeloset/commit/6626136e39f14ae97221088d59014cc855abd61c).** Ubuntu 26.04 LTS x86-64, Rust/Cargo 1.93.1 and Qt 6.10.2. Only the UI and core were included in the test workspace. The serial debug build completed in 10m 56s despite a CXX-Qt linker warning about GNU ld.bfd. The application returned exit 0 with one success marker. It received isolated worker data, counted 18 routes, searched for “Device Manager” and navigated to Drivers. This did not test every route or the appearance of a real window.

Qt warned that only the first standard Find binding was registered. The follow-up uses [Shortcut.sequences](https://doc.qt.io/qt-6/qml-qtquick-shortcut.html#sequences-prop) and treats that warning as a smoke failure.

**CachyOS Server package trial, 2026-12-26.** Two local development packages built serially on x86-64-v3 with Rust 1.101.0 and Qt 6.12.1: [A, 0.1.0-1](https://github.com/desquerteur/caeloset/commit/55434f8578e71e9a780c5fdaf1925341f8705ad5) and [B, 0.1.0-2](https://github.com/desquerteur/caeloset/commit/7ea46d4894f7939ea9e91eb717df2569d5348b19). Three core tests, one helper decision test and one separate private D-Bus test passed. The helper compiled but was not packaged, installed or activated. Both packages were unsigned local fixtures, not release artifacts. Namcap reported missing maintainer metadata, unstripped binaries and a loader reference to review before release.

Pacman installed A under the existing local-package policy. All nine tracked entries and the executable checksum passed. The first save harness failed: both success markers reached the guest journal, not the captured process output, and the original application exit status was not recorded. The [upgrade check](tools/check_upgrade.py) and [startup check](tools/startup_check.py) now request Qt stderr logging and report the child exit code. This is a test harness change, not a change to the packaged application.

**Installed package checks passed.** The [corrected harness](https://github.com/desquerteur/caeloset/commit/8d0283ec6288aaca7e89ab24aa2502eab18da517) captured both Qt success markers and application exit 0 on each launch. In a fresh profile A saved German, dark theme and expert mode. Pacman upgraded only CaeloSet to B without a signature policy change. The preferences checksum matched before and after the upgrade, and B read back all three values. Both executables matched their build checksums. Removal restored the original package list, removed the executable, launcher and licence, and preserved the user preferences. The [Cargo lockfile](Cargo.lock) records the dependencies used for this test.

This verifies a manual package-manager upgrade, **not** an update initiated by CaeloSet. The app ran as a regular user with Qt offscreen and isolated worker data.

**Isolated Phase 1 checks passed at [74c4af9](https://github.com/desquerteur/caeloset/commit/74c4af90a6a6362bbce0916642e5492829202ff4), 2026-12-26.** One serial, unprivileged run on CachyOS (Qt 6.12.1, Rust 1.101.0, D-Bus 1.16.6) exited 0 in 53 seconds. No application rebuild or package trial was needed.

- [Qt Quick](tests/quick/tst_Shell.qml) loaded the application QML offscreen with a mock session bridge. At widths of 1100 and 360 px, Ctrl+F focused the named search field, typing “driv” and pressing Enter opened Drivers and cleared the query. A simulated service failure displayed the generic error without displaying the synthetic detail or logging it to captured Qt output. Three test cases plus setup and cleanup passed. This does not certify screen reader support or all log paths.
- **Open warning:** after cleanup Qt reported that two items were still being created at engine destruction. The cause is not established. Check fixture teardown and compare against a real window before treating shutdown as warning-free.
- The [private D-Bus test](helper/src/private_bus.rs) exercised the helper’s check-only method with two distinct callers and a mock authority. The authority saw the expected sender each time. Only an explicit grant passed; denial, an authentication challenge and a simulated service error returned false. No system bus, real polkit or privileged action was involved.

**Not verified:** a live Hyprland session, Caelestia integration, real hardware, privileged operations or in-app updates. A successful offscreen startup is not a release test.
