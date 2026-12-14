# ADR-0013: Third-party dependency license policy

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Dependencies must be compatible with distributing HardRecovery under the
PolyForm Noncommercial license, and with possible future licensing choices.

## Decision

- This policy covers **third-party dependencies only**. HardRecovery's own
  crates are licensed under PolyForm-Noncommercial-1.0.0 (ADR-0012); that
  license is not an allowed dependency license.
- **Allowed without approval:** MIT, Apache-2.0,
  Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib,
  Unicode-3.0, Unlicense, CC0-1.0. The LLVM exception only adds permissions
  to Apache-2.0 (it relaxes attribution for compiled forms), so it is at
  least as permissive as Apache-2.0 and common in the Rust ecosystem.
- **Needs developer approval:** MPL-2.0 and any license not listed above.
- **Not allowed:** GPL, LGPL and AGPL (any version), SSPL, and licenses that
  restrict use in a way that conflicts with the project license. Code from
  GPL tools such as TestDisk/PhotoRec must not be copied, translated or
  ported. Running such tools separately to compare results on synthetic
  images is allowed.
- Enforced in CI with `cargo-deny` (`.github/deny.toml`, pinned release
  binary verified by SHA-256), which also checks security advisories,
  unsound and unmaintained crates, yanked versions, wildcard versions and
  crate sources. Only crates.io is an allowed source; git dependencies need
  approval.
- Release builds must ship the license texts and notices required by
  dependencies (for example Apache-2.0 `NOTICE` files).
- JavaScript dependencies of the Tauri front end follow the same policy; a
  check for them is added when the front end exists.

## Consequences

- Transitive dependencies are checked automatically; exceptions are recorded
  in `deny.toml` with a reason.
- exFAT has a separate patent licensing question (see open review items).
