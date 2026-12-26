# CaeloSet — Roadmap

Phase 2 is in progress. Phase 1 passed its headless foundation checks. Live Hyprland and Caelestia validation remains open; this is not a release. See [feature status](FEATURES.md) for what has actually been checked.

| Phase | Deliverable and exit check |
|---|---|
| Early preview — parallel release work | Make a minimal verified subset installable with a tested in-app update. Exclude unverified adapters. This is not the full Phase 8 release. |
| 0 — Plan | Architecture, design system, roadmap and feasibility research. |
| 1 — Foundation | Native window, complete route registry, EN/DE search, theme, detection, mock tests and redacted logs. Verify async bridge, accessibility and minimum polkit helper in approved VM. |
| 2 — Connections, Displays, Sound | Basic System, connection/device/print management, displays and audio. Verify that per-app playback volume is independent of other apps and device volume. Probe installed APIs. Test display rollback on timeout, UI death and competing events; independent gates for Monique reads, switches and edits. |
| 3 — Drivers and Updates | Hardware recommendations, upgrades/AUR/firmware/Flatpak/history/mirrors and restore points. Include [CaeloSet self-updates](ARCHITECTURE.md#updating-caeloset-itself-phase-3) with in-app download, consent, trusted installation, recovery and version verification after relaunch. Exercise full-upgrade rules, offline/lock/interruption/low-space paths, reboot guidance and recovery. |
| 4 — Accounts, Storage, Apps | Account administration, disks/mount/health/cleanup, defaults/autostart/permissions. Provide simple per-app autostart toggles, check desktop support, and verify both enabled and disabled states after sign-in. Prove destructive confirmation and authorization in disposable VM; re-read actual state. |
| 5 — Remaining settings | Rest of System, personalization (including optional [OpenRGB lighting](https://openrgb.org/sdk.html)), input, time/language, privacy, security, performance and accessibility. Verify keyboard input language/layout selection and switching without changing app language. Confirm shell optionality, persistence and honest platform-specific fallback. |
| 6 — Automation, Troubleshooting | Opt-in trusted-device reconnection, hardware suggestions and situation profiles; propose fixes and ask before applying; readable redacted activity log. |
| 7 — Extensions | Declarative manifests, reviewed default sources, integrity verification and permission reapproval, sandbox isolation and example extension. Test disabled/removal and host survival on crash. |
| 8 — Release | Security review, PKGBUILD, user/contributor docs, licence inventory, versioned GitHub Releases with verified packages and release notes, supported desktop matrix. Smoke test Hyprland/Caelestia first. |
| 9 — Optional dots gallery | Hyprland-only, default off. VM prototype verifies switching to a reviewed setup and back with state intact, TTY recovery, timed reversion and preserved personal overrides. Exclude if unreliable; never delay release. |

Exit each feature with mocked logic tests, VM/integration confirmation where supported, clean fallback, verified persistence or documented transience, EN/DE search and keyboard accessibility. List untested hardware. Risky changes only in mocks or disposable approved VMs. Keep local checks runnable without hosted CI. Validate interfaces against installed components before enabling writes. Report tested and untested behavior at each milestone.
