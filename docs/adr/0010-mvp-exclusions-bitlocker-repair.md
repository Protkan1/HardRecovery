# ADR-0010: BitLocker and file repair are out of the MVP

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

The MVP must prove safe and honest recovery on a narrow scope.

## Decision

- **BitLocker** (and EFS) volumes are not decrypted or analysed in the MVP.
  The software detects and reports them.
- **File repair** (rebuilding damaged recovered files) is not part of the MVP.
- Other MVP exclusions listed in the recovery research (fragmented carving,
  ReFS, RAID/Storage Spaces, shadow copies, non-Windows device access) remain
  proposals until accepted separately.

## Consequences

- When repair is added later, it works only on recovered copies on the
  destination, keeps the original copy, and reports repaired output as
  repaired, never as intact.
- BitLocker support later needs its own security review.
