# Arch transaction worker — source for review, not deployed

The standalone worker is not the CaeloSet D-Bus service. It has no network
client, installer entry point in the app, privilege escalation, public socket
or package in the app's build. Do **not** make it setuid, expose it as a
service, or authorize it directly via sudo or polkit. There is deliberately
no launch path while review and integration tests are pending.

## Packaging and licensing boundary

Original worker source is MIT ([notice](LICENSE)); no pacman source is copied.
This directory is an independent build unit outside Cargo. Its own package
must install the executable at /usr/lib/caeloset-arch-transaction/worker
(root:root 0700, protected ancestors). Never include it in the app package,
link libalpm into the MIT app or broker, or pass library structures between
the programs. The narrow, versioned protocol below carries only package facts
and one decision. No private client headers or shared objects.

Distribution of the **linked worker** is GPL-2.0-or-later, not MIT-only:
[Arch pacman/libalpm](https://archlinux.org/packages/core/x86_64/pacman/),
[pacutils](https://archlinux.org/packages/extra/x86_64/pacutils/) (MIT).
Before distributing, supply the complete applicable GPL text, copyright and
warranty notices, MIT notices (including pacutils), and prominent dated
modification notices where applicable. Publish complete machine-readable
corresponding source alongside the binary with equivalent access, including
the actual release sources, required library sources, interface definitions,
patches and build/install scripts. Record exact versions, checksums and
independent review. A link to upstream HEAD is not enough. See
[GPL v2 sections 1–3](https://spdx.org/licenses/GPL-2.0-or-later.html).
No binary distribution until the source bundle, terms and separation have
been checked. Process separation alone is not legal clearance. The app and
its existing broker stay MIT.

## One process, one transaction

1. A future trusted system broker must obtain fresh request-specific polkit
   authorization for the **bus-provided unique sender**, never a string from
   a client. No reusable grants. Watch the original connection for loss.
   Independently read the package owner and installed revision, receive only
   four sealed files and verify their private copies via Inputs::receive.
   Require both signed objects, pinned primary and current signing subkey,
   exact digest, size, archive identity and a strict upgrade. Do not start
   the worker on failure. No client path, shell or root network request.
2. After checking protected executable, configuration and keyring ancestry,
   create a private Unix stream socketpair as root. Spawn exactly one child
   directly with no arguments, clean environment, null standard streams,
   only its socket on fd 3, and the fresh root 0700 verified scratch directory
   as cwd. Keep the directory private and alive through child exit. No file
   name travels over the socket. The worker checks peer uid and parent PID,
   derives the local artifact name and works against the real root only.
   [SO_PEERCRED](https://man7.org/linux/man-pages/man7/unix.7.html) identifies
   the socket creator, not the later executable or the D-Bus client. The
   broker owns both original endpoints until spawn, closes its copy of the
   child end, keeps the original child handle and binds this review to one
   unique sender on one bus connection. Never reuse a channel. Run blocking
   I/O off the bus event loop and monitor loss of that connection separately.
3. ASCII, single spaces, LF, at most 255 bytes per frame including LF.
   No free-form fields, pipelining, duplicate requests or reconnect.
   PREPARE1 uses canonical positive decimal u32 revisions, strictly increasing.
   SHA is 64 lowercase hex; NONCE is fresh 32 lowercase hex. OLD/NEW are
   exact Arch versions 0.1.0preview.N-1. Last field is the removal count.

       PREPARE1 FROM TO SHA
       PLAN1 NONCE caeloset-preview x86_64 OLD NEW SHA 0
       COMMIT1 NONCE caeloset-preview x86_64 OLD NEW SHA 0

4. The worker reads system policy through pacutils (including hook dirs);
   no sync DBs, fetching, key imports or additional package operations.
   Unknown options, nonstandard root/database, NoExtract or NoUpgrade are
   unsupported. Check configuration parity on target before deployment.
   Require a separately approved 0700 root-only public verification home
   /etc/caeloset/preview/alpm, only the approved project signer and mandatory
   trusted local signature. No edits to pacman.conf or global trust.
   If a site requires additional policy, do not enable this backend.
5. [libalpm](https://man.archlinux.org/man/libalpm_trans.3.en) holds one
   ordinary transaction from init through prepare, review and commit/release.
   No questions accepted. Check the actual singleton add pointer, no removals,
   local and new identity, ignore rules, no replacements/provides/scriptlets,
   digest and lock before and after consent. Show the complete validated row
   to the original user, including old/new version, SHA and zero removals.
   Download approval is not installation approval. Require a separate
   affirmative action on that exact plan, still-authorized same sender and
   same live session. Cancellation, bus loss, denial or expiry closes the
   channel before dispatch. Rust starts its 60-second budget before PREPARE1;
   C starts a separate 60-second budget before PLAN1, including suspend.
   Both must remain valid. After the first attempt to send COMMIT1, reconcile
   even if the sender disappears. NotSent means no decision was written;
   Uncertain includes write errors, unexpected output and EOF wait timeout.
   SentAwaitingVerification means the frame was sent and the peer closed.
   The 180-second EOF wait is not a transaction deadline.
6. Never kill a committing package manager. Reap the original child even if
   the client disconnects. EOF, timeout, nonzero exit, errors during hooks or
   lost status do not prove rollback. Record an uncertain result, inspect
   package state and logs, and require recovery review rather than retrying.
   Even exit 0 requires independent readback and a successful restart.

The MIT endpoint is in core/src/preview/transaction.rs. The existing broker
still only implements CheckAccess. No Install action, policy or startup of
this worker is wired. See [trial gates](TRIAL.md).
