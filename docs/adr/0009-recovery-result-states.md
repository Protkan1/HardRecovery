# ADR-0009: Common recovery result states

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Immutable project rule 11: technically impossible recoveries must never be
shown as successful. The two research reports proposed different state names.
This ADR replaces both proposals.

## Decision

Every recovered item carries exactly one state and a reason:

| State | Meaning |
|-------|---------|
| `Verified` | Passed all applicable integrity and format checks. This does **not** guarantee a byte-for-byte match with the original unless that is separately proven. |
| `RecoveredUnverified` | Content was recovered, but its integrity could not be fully verified. |
| `Partial` | Only part of the content was recovered; missing, unreadable or damaged ranges are listed. |
| `Failed` | No usable content could be recovered. |

Rules:

- **Finding metadata is not a successful recovery.** A file whose record was
  found but whose content is missing, overwritten or unproven is `Failed` or
  `Partial`, never `Verified`.
- **A checksum match alone is not proof of a verified recovery.** A checksum
  may be recomputed, forged or cover only part of the file. `Verified` needs
  the applicable format checks as well.
- All-zero or wiped ranges are never reported as recovered content unless
  zeros are proven to be the valid content.
- Unreadable ranges are recorded and never silently filled.
- Only `Verified` may be presented as a success in the GUI, CLI and reports.

## Consequences

- Format plugins must provide validation, not only detection.
- The engine API exposes the state as part of its public contract.
