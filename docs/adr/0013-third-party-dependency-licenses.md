# ADR-0013: Third-party dependency license policy

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Dependencies must be compatible with distributing HardRecovery under the
PolyForm Noncommercial license, and with possible future licensing choices.

## Decision

- **Allowed without approval:** MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause,
  ISC, Zlib, Unicode-3.0, Unlicense, CC0-1.0.
- **Needs developer approval:** MPL-2.0 and any license not listed above.
- **Not allowed:** GPL, LGPL and AGPL (any version), SSPL, and licenses that
  restrict use in a way that conflicts with the project license. Code from
  GPL tools such as TestDisk/PhotoRec must not be copied, translated or
  ported. Running such tools separately to compare results on synthetic
  images is allowed.
- Enforced in CI with `cargo-deny` (`.github/deny.toml`), which also checks
  security advisories and crate sources.
- Release builds must ship the license texts and notices required by
  dependencies (for example Apache-2.0 `NOTICE` files).
- JavaScript dependencies of the Tauri front end follow the same policy; a
  check for them is added when the front end exists.

## Consequences

- Transitive dependencies are checked automatically; exceptions are recorded
  in `deny.toml` with a reason.
- exFAT has a separate patent licensing question (see open review items).
