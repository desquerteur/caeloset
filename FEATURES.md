# CaeloSet — implementation record

Updated 2026-12-26. **Source** means written, not built or run. **Verified** requires a recorded test result and platform. **Planned** does not imply support. Update this ledger in the same change as every implementation, including limitations and how it was checked.

| Area | State | Implementation / remaining work |
|---|---|---|
| Window and navigation | Source | [QML](app/qml/main.qml): 17 category routes plus app preferences, narrow drawer, keyboard search and planned-page explanations. No system-changing controls. Check keyboard focus, scaling and screen readers on Qt. |
| Search and language | Source | [Catalogue](core/catalog.json) and [Rust search](core/src/lib.rs): EN/DE titles, summaries and aliases including Device Manager, RGB, audio and input; app preferences persisted via Qt Settings. Verify locale switching and reopen. |
| Appearance | Source | Light/dark and automatic palette, bounded Caelestia colour reads, last good data retained on transient parse errors. Polls every 10 seconds in automatic mode while focused; directory watcher, contrast validation, reduced motion and typography review pending. |
| Session evidence | Source | Worker → [CXX-Qt](app/src/bridge.rs); desktop/session hints, same-user Quickshell process heuristic, optional battery evidence and active system bus names. No proof of hardware compatibility; non-standard launchers may be missed. First target: CachyOS + Hyprland + Caelestia. |
| Expert view | Source | Session type, running known services and battery evidence on System. No admin controls or command execution. |
| Logs | Partial source | Fixed error identifiers for root UI, QML load and worker creation; no command lines or user input logged by these events. Full activity history and integration checks pending. |
| Privilege boundary | Partial source | [Helper](helper/src/main.rs) and [policy drafts](helper/policy): non-interactive CheckAccess only, sender from the message header, deny on errors or challenges, no privileged mutations. No deployment, UI integration or authorization cache. VM tests required before installation. |
| Tests | Written, not run | Rust unit cases in core and helper. [Source audit](tools/check_sources.py) checks data and references only; see below. Linux compile, Qt startup, private-bus tests, mock service errors, assistive tech and real hardware remain open. |
| App mixer | Planned, Phase 2 | Change one app without affecting another or the output device. |
| CaeloSet self-updates | Planned, Phase 3 | Check for a newer version in the app, show changes, obtain consent, download and install through a trusted channel, confirm version after restart. No manual release download. No update channel or installer yet. |
| Autostart | Planned, Phase 4 | Per-app switches only on supported desktops; verify after sign-in. |
| Keyboard layout | Planned, Phase 5 | Select and switch layouts without changing CaeloSet's display language. |
| RGB lighting | Planned, Phase 5 | Optional [OpenRGB integration](https://openrgb.org/sdk.html) under Personalisation. Exact devices unverified. |
| Other settings | Planned | See [roadmap](ROADMAP.md). Searchability is not implementation. |

## Validation record

2026-12-26: Python 3.13 source audit passed for manifests, 18 routes, EN/DE catalogue, aliases, policy XML and local links. The serial build and [isolated offscreen check](tools/startup_check.py) are prepared, not run. No Linux build, Rust test run, VM session or device test yet. Hyprland, Caelestia integration and real hardware are separate, untested checks. Do not treat this preview as a usable system configurator.
