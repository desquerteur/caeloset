# CaeloSet — implementation record

Updated 2026-12-26. **Source** means written, without a behavior-specific runtime check. **Verified** requires a recorded test result and platform. **Planned** does not imply support. Update this ledger in the same change as every implementation, including limitations and how it was checked.

| Area | State | Implementation / remaining work |
|---|---|---|
| Window and navigation | Startup verified | [QML](app/qml/main.qml): 17 category routes plus app preferences, narrow drawer, keyboard search and planned-page explanations. No system-changing controls. Check keyboard focus, scaling and screen readers on Qt. |
| Search and language | One search verified | [Catalogue](core/catalog.json) and [Rust search](core/src/lib.rs): EN/DE titles, summaries and aliases including Device Manager, RGB, audio and input; app preferences persisted via Qt Settings. The offscreen upgrade fixture can save and check German, dark theme and expert mode across two launches in a disposable profile. Runtime validation pending. |
| Appearance | Source | Light/dark and automatic palette, bounded Caelestia colour reads, last good data retained on transient parse errors. Polls every 10 seconds in automatic mode while focused; directory watcher, contrast validation, reduced motion and typography review pending. |
| Session evidence | Source | Worker → [CXX-Qt](app/src/bridge.rs); desktop/session hints, same-user Quickshell process heuristic, optional battery evidence and active system bus names. An opt-in private-bus test checks absent and active test services without touching the system bus. No proof of hardware compatibility; non-standard launchers may be missed. First target: CachyOS + Hyprland + Caelestia. |
| Expert view | Source | Session type, running known services and battery evidence on System. No admin controls or command execution. |
| Logs | Partial source | Fixed error identifiers for root UI, QML load and worker creation; no command lines or user input logged by these events. Full activity history and integration checks pending. |
| Privilege boundary | Partial source | [Helper](helper/src/main.rs) and [policy drafts](helper/policy): non-interactive CheckAccess only, sender from the message header, deny on errors or challenges, no privileged mutations. No deployment, UI integration or authorization cache. VM tests required before installation. |
| Tests | Partial | [Source audit](tools/check_sources.py) and UI smoke passed at the revision below. Rust unit tests, helper compilation, private-bus tests, mock service errors, assistive tech and real hardware remain open. |
| App mixer | Planned, Phase 2 | Change one app without affecting another or the output device. |
| CaeloSet self-updates | Planned, Phase 3 | Check for a newer version in the app, show changes, obtain consent, download and install through a trusted channel, confirm version after restart. No manual release download. No update channel or installer yet. |
| Autostart | Planned, Phase 4 | Per-app switches only on supported desktops; verify after sign-in. |
| Keyboard layout | Planned, Phase 5 | Select and switch layouts without changing CaeloSet's display language. |
| RGB lighting | Planned, Phase 5 | Optional [OpenRGB integration](https://openrgb.org/sdk.html) under Personalisation. Exact devices unverified. |
| Other settings | Planned | See [roadmap](ROADMAP.md). Searchability is not implementation. |

## Validation record

On 2026-12-26 the Python 3.13 source audit passed for manifests, 18 routes, EN/DE catalogue, aliases, policy XML and local links.

**Build and [offscreen startup](tools/startup_check.py) passed at [6626136](https://github.com/desquerteur/caeloset/commit/6626136e39f14ae97221088d59014cc855abd61c).** Ubuntu 26.04 LTS x86-64, Rust/Cargo 1.93.1 and Qt 6.10.2. Only the UI and core were included in the test workspace. The serial debug build completed in 10m 56s despite a CXX-Qt linker warning about GNU ld.bfd. The application returned exit 0 with one success marker. It received isolated worker data, counted 18 routes, searched for “Device Manager” and navigated to Drivers. This did not test every route or the appearance of a real window.

Qt warned that only the first standard Find binding was registered. The follow-up uses [Shortcut.sequences](https://doc.qt.io/qt-6/qml-qtquick-shortcut.html#sequences-prop) and treats that warning as a smoke failure. This change has not been rerun on Linux.

**Not verified:** CachyOS, Hyprland, Caelestia integration, real hardware, system changes, the admin helper or an installable package. A successful offscreen startup is not a release test.
