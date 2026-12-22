# ADR-0009: Common recovery result states

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B (revised in HR-0003-B-FIX)

## Context

Immutable project rule 11: technically impossible, incomplete or unverified
recoveries must never be shown as verified success. The two research reports
proposed different state names. This ADR replaces both proposals.

## Decision

Every recovered item carries exactly one state, the reasons that led to it,
and the evidence it was derived from:

| State | Meaning |
|-------|---------|
| `Verified` | The size is confirmed, the content is complete and genuine, and adequate format and integrity checks passed (integrity may be explicitly not applicable). This does **not** guarantee a byte-for-byte match with the original unless that is separately proven. |
| `RecoveredUnverified` | Content was recovered but not fully verified. Includes complete content whose format validation failed, and confirmed empty files. The reasons are recorded. |
| `Partial` | Some genuine content was recovered. The result carries the list of missing ranges and the reason for each. |
| `Failed` | No usable content was recovered. |

### Rules for deriving the state

1. **The state is derived from evidence, never set directly.** The outcome and
   its evidence cannot be changed after derivation.
2. **Metadata alone is not recovered content.** A file whose record was found
   but for which no content bytes were recovered is `Failed`. If only part of
   its content was recovered, it is `Partial`. Recovered content whose
   integrity cannot be confirmed is `RecoveredUnverified` (rules 5 and 6),
   never `Verified`.
3. **A checksum alone is not verification.** A checksum may be damaged,
   recomputed or cover only part of the file. `Verified` also needs the
   applicable format checks to pass.
4. **`Verified` requires all of:**
   - a size confirmed by trustworthy evidence (metadata or a format structure
     that defines the end of the file), not an estimate;
   - complete content: no missing ranges;
   - only genuine source bytes counted: no padding, duplicates, unrelated or
     unreadable bytes;
   - format check passed, and integrity check passed or explicitly not
     applicable.
5. **Unknown size never yields `Verified`.** Content of unknown size is at
   most `RecoveredUnverified`.
6. **Complete content with a failed format check** is `RecoveredUnverified`,
   with the validation failure recorded as a reason. It is not hidden and not
   upgraded.
7. **Missing ranges:** `Partial` carries a list of missing byte ranges. Ranges
   are validated with checked arithmetic, lie inside the confirmed size, and
   overlapping or duplicate ranges are never counted twice.
8. **Genuine zeros versus padding:** bytes added by the software (padding,
   filler for unreadable sectors) are never counted as recovered content and
   make the affected range a missing range.
9. **Zeros read from the source are not automatically original content.**
   After TRIM, a wipe or a format, many devices return zeros for blocks whose
   data is gone (see the recovery research, §8). Such zeros are bytes the
   source delivered, but they are not evidence of the original content.
   - Zero bytes count as genuine original content only when other evidence
     supports them, for example a format check that requires zeros there, an
     integrity check that covers them, or metadata such as a sparse-file map.
   - Unexplained zero-filled ranges, especially whole blocks or the whole
     file, must not lead to `Verified`; the engine records them so the state
     and reasons can reflect that content may be lost. Signs of TRIM or
     wiping are reported.
10. **Readable source bytes are not proof of ownership.** That bytes can be
    read from the location metadata points to does not prove that they still
    belong to the original file: the clusters may have been reallocated and
    overwritten. Allocation state and format validation are evidence, not
    proof, and are recorded as such.
11. **Confirmed empty files:** a file that trustworthy metadata shows to be
   genuinely empty is `RecoveredUnverified` with the reason `ConfirmedEmpty`.
   It is distinct from a file whose content was lost (`Failed`) and from a
   file of unknown size.
12. Unreadable ranges are recorded and never silently filled.
13. Only `Verified` may be presented as a success in the GUI, CLI and reports.
    All other states show their reasons.

## Consequences

- Format plugins must provide validation, not only detection, and say whether
  their structure confirms the end of the file.
- The engine API exposes the state, reasons and missing ranges as part of its
  public contract.
- Validators and evidence producers need their own tests; a correct state
  derivation cannot compensate for wrong evidence.
- The research documents use older state names; this ADR is authoritative.
