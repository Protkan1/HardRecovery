# ADR-0012: License and distribution model

- **Status:** Accepted; the repository visibility point is superseded by
  [ADR-0014](0014-public-repository.md)
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

The developers want recovery to be free and unlimited for users while
restricting commercial use by third parties.

## Decision

- HardRecovery is licensed under the **PolyForm Noncommercial License 1.0.0**
  (SPDX: `PolyForm-Noncommercial-1.0.0`). The full, unmodified text is in
  `LICENSE`.
- HardRecovery is **source-available, not open source**. The license is not
  OSI-approved.
- Recovery is **free and unlimited**. There are no paid features,
  subscriptions or advertising.
- Voluntary support is planned through **Buy Me a Coffee**. GitHub Sponsors is
  not used.
- The repository stays private until the final release stage (immutable rules
  3 and 4).

## Consequences

What the license allows, in summary (the `LICENSE` text is authoritative):

- Use for any **noncommercial purpose**.
- **Personal use** for research, experiment, testing, personal study, private
  entertainment, hobby projects, amateur pursuits or religious observance,
  without any anticipated commercial application.
- Use by **charitable organisations, educational institutions, public research
  organisations, public safety or health organisations, environmental
  protection organisations and government institutions**, regardless of
  funding.
- Distribution and changes are allowed for permitted purposes, with the
  license terms and any `Required Notice:` lines passed on.

What it does not allow: use for a commercial purpose by others, for example a
company using it in its business or a paid data recovery service, unless the
licensor grants a separate license. Fair-use rights are not limited.

Open points (see `docs/architecture/open-review-items.md`):

- The licensor and copyright holder(s) are not yet stated. No
  `Required Notice:` line exists yet.
- Contributions from several people raise the question of who the licensor is
  and how contributions are licensed (for example a contributor agreement).
- This is not legal advice; legal review is recommended before release.
