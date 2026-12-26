# CaeloSet — third-party inventory

Phase 2 source, 2026-12-26. No binary, bundled library, icon or font distribution yet. The [workspace lockfile](Cargo.lock) records the Rust dependencies from the CachyOS Server trial. Review transitive licences, native dynamic dependencies and plugins before shipping.

| Dependency | Version | Licence / use |
|---|---|---|
| [Qt](https://doc.qt.io/qt-6/licensing.html) | System Qt 6.5+ | Shared Core, Gui, Qml, Quick, Controls Basic, Layouts and QtCore QML types. Require LGPL-compatible distro builds, review loaded plugins, provide notices, licence texts and replacement rights; no static Qt. |
| [cxx-qt](https://crates.io/crates/cxx-qt/0.10.0), [cxx-qt-build](https://crates.io/crates/cxx-qt-build/0.10.0), [cxx-qt-lib](https://crates.io/crates/cxx-qt-lib/0.10.0) | =0.10.0 | MIT OR Apache-2.0; QObject bridge, generator, Qt bindings. [KDAB guide](https://github.com/KDAB/cxx-qt/tree/v0.10.0/examples/cargo_without_cmake) consulted for API usage. Retain applicable notices for generated components. |
| [cxx](https://crates.io/crates/cxx) | 1.x; locked 1.0.206 | MIT OR Apache-2.0; Rust/C++ interop |
| [serde_json](https://crates.io/crates/serde_json) | 1.x; locked 1.0.157 | MIT OR Apache-2.0; catalogue and bounded palette parsing |
| [rustix](https://crates.io/crates/rustix) | 1.x; locked 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT; UID checks and file flags |
| [zbus](https://crates.io/crates/zbus/6.8.0) | =6.8.0 | MIT; system bus services, check-only helper |
| [zbus_polkit](https://crates.io/crates/zbus_polkit/7.1.0) | =7.1.0 | MIT; polkit subject and authorization proxy |
| [libpulse](https://packages.cachyos.org/package/extra/x86_64/libpulse) | Distro shared library | LGPL-2.1-or-later; [asynchronous audio inventory](https://freedesktop.org/software/pulseaudio/doxygen/introspect_8h.html) against the session’s local Pulse socket. No bundled daemon or static client. Include licence and replacement information before distribution. |
| [GnuPG](https://man.archlinux.org/man/gpg.1.en), [coreutils](https://www.gnu.org/software/coreutils/) | Distro tools | External executables only, not linked or redistributed. Preview requires GnuPG with --assert-signer and machine-readable signature status, plus sha256sum. |
| [curl](https://curl.se/docs/manpage.html), [pacman](https://man.archlinux.org/man/pacman.8.en) | Distro tools | External executables only. HTTPS release retrieval and local package ownership/version checks. No libalpm linkage or bundled executables. |
| [bsdtar](https://man.archlinux.org/man/bsdtar.1.en) | Distro libarchive tool | External executable only. Reads signed package metadata to stdout; no archive library linkage or redistribution. |
| [cargo-deny](https://embarkstudios.github.io/cargo-deny/) | Developer tool, not bundled | MIT OR Apache-2.0; run the allowlist in deny.toml, review failures rather than broadening the list automatically. |

The separate `standalone/arch-transaction` build uses [libalpm](https://archlinux.org/packages/core/x86_64/pacman/) and [pacutils](https://archlinux.org/packages/extra/x86_64/pacutils/). Original sources remain MIT; distribute the linked worker separately under GPL-2.0-or-later with full notices, licence texts and corresponding source, including required build and installation inputs. It is not part of the application package or its dependency graph.

No shell or GPL project source imported. OpenRGB (GPLv2), Monique, pacman, paru/yay and chwd are potential separately installed external programs only. Check actual versions and licences before enabling optional integrations. System fonts only. Keep the applicable copyright and licence notices with every distributed component.
