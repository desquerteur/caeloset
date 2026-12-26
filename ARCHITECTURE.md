# CaeloSet — Architecture

Phase 1 in progress. See [feature status](FEATURES.md) for implementation and verification.

## Scope and processes

CachyOS first, Hyprland + Caelestia as first acceptance target. Detect compositor, shell, hardware and services independently. Caelestia is optional; Noctalia matters for stock CachyOS but dedicated integration does not block launch. Niri, KDE Plasma and GNOME use independent adapters. Generic fallback exposes only verified capabilities.

- **Qt 6/QML app** runs as the regular user. View models hold presentation, search, localization and job progress, not system policy.
- **Rust Core** owns feature contracts, validation, transaction plans, adapter selection, job state and readback. It has no Qt dependency.
- **Desktop/system adapters** isolate format, version and protocol differences.
- **Rust user service** shares the core and runs opt-in automation while the app is closed, with one writer per operation.
- **Rust system D-Bus helper** handles only privileged actions not already mediated by existing system daemons. It is not a general command runner.

**Recommendation: thin CXX-Qt bridge.** Expose view models and async job state as QObjects; run blocking work off the Qt GUI thread and marshal results back. A Rust session D-Bus façade for every action would isolate crashes and builds, but adds IPC contracts and lifecycle/recovery work even for ordinary reads. Reconsider if Phase 1 build/lifecycle tests fail. The background service and privileged D-Bus boundary stay separate either way. See [CXX-Qt](https://github.com/KDAB/cxx-qt) and [Qt D-Bus](https://doc.qt.io/qt-6/qdbusconnection.html).

Qt is dynamically linked through LGPL-available distro modules; verify exact modules/plugins before release and observe [Qt LGPL obligations](https://www.qt.io/development/open-source-lgpl-obligations). No GPL source reuse, linking (including libalpm), or bundling GPL tools in the app or D-Bus broker. Only the [separately built transaction worker](standalone/arch-transaction/README.md) may link libalpm; it is independently installed and the linked work is distributed under GPL-2.0-or-later. See [inventory](THIRD_PARTY.md).

## Feature contract

Each feature detects, reads, validates, applies, and reverts where possible. The plan describes targets, effects, prerequisites, permission, restart needs and rollback limits; reject stale plans and confirm destructive actions explicitly. Serialize overlapping writes, show progress and cancellation only where safe; verify real state after apply, revert, interruption or timeout. Never blindly retry writes. On managed files, validate, back up and replace atomically; preserve user content and comments using explicit managed includes, check for concurrent edits, never auto-rewrite arbitrary Lua.

Use stable setting IDs with EN/DE labels, synonyms (e.g. Device Manager → Drivers), category, capabilities and Expert flag. Simple and Expert share the same guardrails; Expert shows effects and paths, not arbitrary execution. Centralize branding in the application catalogue. Redact passwords, keys and sensitive payloads from logs/errors; no telemetry.

## Privileged boundary

Prefer services that enforce their own polkit policy (outside our application's prompt preference); helper methods are typed, independently validated, allowlisted and authorized for the actual D-Bus caller. No arbitrary commands, scripts, unit names, paths, flags or environment from the UI. Candidate helper duties: approved packages/drivers and narrowly scoped firewall/logind, Snapper, display-manager and printer operations only if the installed backend requires it.

Modes: always ask; ask when needed with brief bounded reuse (default); bounded to app session; low-frequency prompting with clear warning. Changing mode always needs fresh admin authentication. Reuse must be server-owned, scoped to live caller/session and action set, and revoked on disconnect, expiry or policy change. No blanket admin-group rules. If a safe implementation is not validated, keep prompting. Always-auth operations bypass reuse; destructive operations also need explicit consent. Plugins inherit nothing.

Extensions describe pages in a bounded declarative manifest. Sandbox their logic in another process with no direct helper access and no ambient file/network access. Validate integrity and permissions, re-prompt on escalation; only the trusted app accepts approved operation requests and asks the user. Test isolation before exposing third-party sources.

## Adapters and evidence

| Area | Preferred boundary |
|---|---|
| Connections | NetworkManager, BlueZ, udev and CUPS; detect VPN, radio and proxy capabilities individually |
| Sound | Native PipeWire/WirePlumber; application playback-stream volume separate from device volume; verified tools only for operations lacking a suitable API |
| Storage/power | UDisks2/udev, UPower and installed compatible profile daemon |
| Accounts/time/language/services | AccountsService and relevant systemd D-Bus services where available |
| Firmware/apps/privacy | fwupd, Flatpak and desktop/portal interfaces; no unsupported global toggles |
| CachyOS | External pacman/chwd, user-context paru/yay, scx_loader D-Bus, supported Snapper interface |
| Displays/input | Per-compositor adapters; do not infer capability from desktop name alone |

Compare backend behavior with [Hyprland](https://wiki.hypr.land/), [Caelestia](https://github.com/caelestia-dots/shell) and [Monique](https://github.com/torvaldz/monique). Recheck installed APIs and authorization before enabling writes.

Detect the active Hyprland provider/path; use Lua first and legacy hyprlang only when the running compositor accepts it. Separate runtime and persistence with readback. Shell-only Caelestia options may hand off to Nexus; read theme state, not shell code. Use Niri's documented IPC at arm's length, not a GPL-linked crate. Gate KDE and GNOME on installed capabilities.

## Interaction requirements

Keep these functions inside their existing categories.

- **Input:** Select keyboard input languages and layout variants, see the active layout, and switch between configured layouts from the Input page. Where supported, expose the desktop's layout-switch shortcut. This is separate from application display language. Verify selection, switching and persistence on supported sessions; explain unavailable capabilities.
- **Sound:** Show independently adjustable volume for applications with active playback streams, separate from output-device volume. Verify that changing one application leaves a second application and the device volume unchanged. Show an empty state when no applications are playing audio.
- **Apps:** List applications that start on sign-in and provide plain-language per-app enable/disable controls. Verify the current desktop's autostart support before allowing changes, confirm the effective state after edits, and explain unsupported sessions without showing a misleading toggle. Test enabling and disabling across new sign-ins on supported desktops.

## Displays/Monique

Optional separate Monique adapter for compatible installations: listing/detection/switching and daemon integration where proven. No Monique GUI, GPL linking or copied code. No stable headless create/edit API. Options: upstream a documented machine interface (preferred durable path); a narrow, version-gated profile format bridge (only after VM compatibility checks); own profile storage fallback (may lose daemon compatibility). Start with diagnostics and proven reads. Independently review actual packaging; do not use a package configuration that installs broad passwordless display-manager write authorization. Turning sync off in settings does not remove a policy.

Before writing, capture live outputs and affected files independently of Monique's recorded active profile. Arbitrate automatic writers; require an out-of-UI watchdog and 15-second confirmation (or a validated equivalent native flow, never a competing dialog), restore the actual prior state on timeout/rejection/UI death and verify it. If capture or recovery is not proven, withhold writes. Automation is opt-in and separately gated on recovery tests.

## Updates

Default checks then prompt; manual and opt-in automation are separate policies. Check important distro news, storage including boot space, package database locks and recovery support. Show a resolved plan/size/reboot hints; stop for intervention notices or unexpected prompts. Never partial-upgrade or delete locks automatically. AUR packages are community software: reviewed build files/diffs, build as regular user, keep privileged installation distinct. Show snapshot limits before applying; delegate disruptive rollback to distro recovery until validated.

See the [polkit authorization interface](https://polkit.pages.freedesktop.org/polkit/eggdbus-interface-org.freedesktop.PolicyKit1.Authority.html). The Phase 1 probe has one action and no cache: its private-bus test checks the actual caller on every request. It cannot establish expiry, reconnect or cross-action behavior. Before introducing a cache or another action, test expiry and reconnect and prove that always-auth actions cannot reuse an authorization from a different action.

## Playback mixer

Prefer the asynchronous [libpulse client for PipeWire’s Pulse server](https://pipewire.pages.freedesktop.org/pipewire/page_module_protocol_pulse.html) for the initial adapter. Use [sink inputs](https://freedesktop.org/software/pulseaudio/doxygen/structpa__sink__input__info.html), not process IDs, capture streams or output devices. Keep distinct streams separate even if application labels match. An unavailable server is not an empty mixer.

Invalidate stream keys on removal and connection reset. Reject stale or read-only requests, scale [channel volumes](https://github.com/pulseaudio/pulseaudio/blob/master/src/pulse/volume.h) together, and never unmute implicitly. A gain of zero loses relative balance; raising an all-zero stream uses equal levels. A server index is not an atomic identity guarantee: do not retry by name or on a new connection. Read back the live state before confirming. Validate against two playback clients and virtual sinks in an isolated session before exposing controls.

## Device summary

Read the display name from [os-release](https://man.archlinux.org/man/os-release.5.en) without executing it. Prefer the local file and consult the vendor file only when absent. Use the first [x86 model name](https://github.com/torvalds/linux/blob/master/arch/x86/kernel/cpu/proc.c), [MemTotal](https://docs.kernel.org/filesystems/proc.html) (usable RAM, not installed capacity), and [kernel release](https://docs.kernel.org/admin-guide/sysctl/kernel.html#osrelease-ostype-version). Unsupported labels, missing fields and read failures stay unavailable. Collect neither hardware serials nor host names.

## Updating CaeloSet itself (Phase 3)

The first preview brings forward only CaeloSet’s own update path. [GitHub prereleases](https://docs.github.com/en/rest/releases/releases) do not appear as the latest stable release. Inspect the first 30 release entries for published preview tags of the form `v0.1.0-preview.N`, comparing positive revision numbers numerically. Ignore drafts, other channels and release-body URLs. A newer tag is a candidate only. Require a separately authenticated manifest bound to that version and target, then verify the exact artifact size and digest before any installation. The metadata parser alone is not a trust decision. Do not silently switch preview lines.

Packaging target: `caeloset-preview`, Arch package version `0.1.0preview.N-1`, architecture `x86_64`. The candidate must not include the experimental audio transport, a test profile or any private signing material. The proposed trust bootstrap requires the full primary OpenPGP fingerprint through an independent channel, explicit consent and verification of the currently authorized signing subkey for both package and manifest. Restrict any dedicated keyring to the approved transaction. Never weaken the system’s signature policy or grant a project key global trust. Stop if dependencies or trust are missing. This bootstrap is not yet validated.

After package verification, read the internal [PKGINFO](https://man.archlinux.org/man/PKGINFO.5.en) through bsdtar with a time and output limit. Require exactly one matching name, full version and architecture. This does not certify the payload or authorize installation.

Use [pacman](https://man.archlinux.org/man/pacman.8.en) queries to establish local ownership and revision separately from the running UI version. For a local upgrade, a successful printout with format `%n|%v|%a|%l` must contain exactly one matching name, version, architecture and absolute file location. This is a preliminary rejection check only. It cannot certify the absence of removals or lock the package database across separate invocations. Do not authorize installation based on a printout alone.

The [inactive client](app/qml/ReviewFlow.js) uses one session per offer. A future adapter must derive the caller, connection lifetime, service and authority unique names from trusted transport state, not reply fields. Monitor [owner changes](https://dbus.freedesktop.org/doc/dbus-specification.html#bus-messages-name-owner-changed) before initiating a request, invalidate on any loss or replacement, and supply a fresh correlation ID and suspend-aware elapsed clock. Only the broker authorizes the sender; never trust a permission boolean from the UI. Bind the immutable row to the worker nonce, old and new versions, package, architecture, digest and zero removals. Respond only to a separate affirmative action within the review window. Pre-dispatch cancellation abandons the request once. The adapter retains the session independently of the sheet: confirmationRequested means only a client decision. NotSent, Uncertain and SentAwaitingVerification describe broker delivery, never installation. Lost or malformed responses after a decision require reconciliation, not resubmission. The mock supplies no real transport, signatures or authorization. Keep the existing probe and authority policy unchanged.

The proposed installation call carries the target revision, approved SHA-256 and four [sealed memory files](https://man7.org/linux/man-pages/man2/memfd_create.2.html): the manifest, its detached signature, the package and its detached signature. No caller path or command is accepted. Require fresh authorization and an independently determined installed version before receiving bytes. Require write, grow, shrink and seal locks. Read at explicit offsets, verify the manifest first, then bound the package by its signed size and independently verify both signatures and the digest in private storage. These checks do not authorize a transaction or replace pacman's own checks. No installation method is deployed yet.

The Updates page must check for, download and install updates to CaeloSet itself without asking users to fetch a new release manually. The default is automatic discovery with explicit consent before installation. Show installed and offered versions, source, release notes, download size, other affected packages, restart requirements and recovery options before applying. Keep the existing manual and opt-in automatic modes.

Detect package ownership and installation origin. Publish versioned artifacts, checksums and change notes via GitHub Releases. Use the package manager and signature verification appropriate to each installation source. A GitHub release alone is not proof of package authenticity. No signed distribution channel is active yet. Use a package-manager transaction through the approved backend, not a running executable overwriting itself. Never silently add a repository or trust key, change channels, disable signature checks or perform a partial upgrade. For a required full system upgrade, show the complete plan and let the user decline. For a development tree, unsupported source or a missing trusted channel, identify the reason and do not offer a nonfunctional Install button.

Keep progress and recovery independent of the UI process being replaced. On restart compare the installed package and running version with the target before reporting success. Cover no update, offline, cancellation, bad signatures, downgrade, conflicting source, locked package manager, partial failure, preserved preferences and successful relaunch in isolated test fixtures. See [Arch system maintenance](https://wiki.archlinux.org/title/System_maintenance#Partial_upgrades_are_unsupported).
