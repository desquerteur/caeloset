# Isolated acceptance plan — not authorization

Fail closed. No activation on a workstation. Require a reviewed commit, a
separate test-host approval and operator, snapshots, resource/time limits,
and teardown evidence. Stop at the first unexpected outcome. Never reuse
the unsigned c328feb packages or report a mock as an update.

## A. No signing or privilege

1. Freeze exact app A and B commits with revision 1 and 2, worker commit,
   recipes and input manifests. Record package, binary and source SHA-256,
   byte sizes, version/architecture and toolchain. Build separately as an
   ordinary user in an approved clean x86_64 CachyOS guest. Record pacman,
   pacutils, libalpm, GnuPG and hook versions. Check installed headers against
   all APIs; use `make -C standalone/arch-transaction worker` separately
   with C17, warnings as errors, libpacutils and libalpm. No privileged execution in this stage.
2. Run the Python protocol and model tests, Rust workspace tests including
   preview::transaction::tests::wire_consent_is_exact_and_one_shot, private
   bus and offscreen Qt tests. Python only checks models and source text;
   require the Rust socket test to actually run, not just compile. Inspect both app ELF files and broker:
   no libalpm or libpacutils and no worker bundled. Inspect the worker
   separately: no setuid, capabilities, public activation or client policy.
   Verify no test trust, fixture channel or experimental audio in release.
3. Before B, independently review actual broker launch, live sender loss,
   fresh noncached polkit decisions, trusted executable and directory checks,
   restricted descriptor inheritance, signed input verification, user-facing
   plan and explicit confirmation. No test until those integrations exist.

## B. Separately authorized signed rehearsal

1. Independent custodian supplies externally generated disposable signatures
   for both manifests and packages, plus unrelated signatures and public
   certificates. No secret keys in guest, CI or repository. Independently
   confirm full primary and authorized subkey fingerprints. Validate each
   root-owned scoped verification store, effective policy, hook directories
   and protected ancestor paths against the host baseline. No global imports.
   Confirm no implicit dependencies or key retrieval. Record policy and
   inventory snapshots outside the guest.
2. Follow the [signed fixture and transition commands](../../README.md#disposable-signature-checks)
   exactly, checking test counts. Use a disposable isolated test feed only
   in a reviewed trial build. Install trusted A through approved bootstrap,
   save preferences and baseline with A's externally recorded binary hash.
3. From A, test altered package, changed manifest, foreign signature on each,
   expired/revoked key, wrong architecture, extra package/removal, ignored
   target, missing dependency, busy lock, unsealed descriptor, denial,
   cancellation, sender loss, different sender, replay, timeout and stale
   installed revision. Use isolated profiles and snapshots per baseline.
   Require rejection before dispatch, no commit and no package or trust
   changes. For ordinary revision-1 cases, inspect the trace, wait for
   lock release and require the unchanged checker. For a busy lock, first
   verify that the unrelated holder retained the same lock, then wait for
   its normal release before checking revision 1. Never remove its lock.
   For a stale revision, compare against that fixture's independent version,
   hashes, inventory and preferences, not the revision-1 checker.
   Separately simulate post-dispatch sender loss, timeout, lost child status
   and unexpected output: retain and reap the child, then reconcile actual
   state without claiming cancellation or retrying.
4. Trigger B from A. Capture download consent, fresh authorization, actual
   one-row PLAN1, confirmation for exactly that row and the same child,
   nonce, lock and prepared transaction through commit. No manual upgrade.
   Require successful exit, independent postconditions, no other package,
   effective policy or keyring change, and correct B version and binary.
   Run upgraded before restart, then load under the same profile. Require
   language, theme and expert settings preserved. Retain sanitized receipts.
   Test uncertain outcomes separately with mocks: no silent retry or rollback
   claim. Teardown only after evidence verification.

## C. Production gate

Repeat acceptance for separately reviewed exact production artifacts and real
signer through the actual release channel; no trial-only shortcuts. Require
approved custody and recovery, valid bundle and matching distribution source,
independent verification of signed bytes and fingerprints, and explicit
release review. Any input change invalidates the affected evidence.
