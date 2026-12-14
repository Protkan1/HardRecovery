# ADR-0003: Read-only SourceReader and prohibition of source writes

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Immutable project rule 5: the recovery engine must never write to the source
disk. Any write can destroy the data the user is trying to recover.

## Decision

- All access to a source (physical disk, volume or image file) goes through a
  **`SourceReader`** type that offers **no write operation**.
- The PAL opens sources read-only only: `GENERIC_READ` on Windows, `O_RDONLY`
  on POSIX. No API returns a writable handle to a source.
- The software never mounts, repairs, locks, dismounts, formats or trims a
  source, and never runs file system repair tools on it.
- Memory-mapping of source disks is not used.
- **Bounds checks are centralised.** Every read is validated with checked
  arithmetic against the source size in one place before any backend is
  called. Backends cannot be reached without that check, and every backend
  must pass the same shared contract tests.
- **A failed exact read invalidates the caller's buffer** for that request.
  Its contents must not be used. Retry and salvage logic belongs to a higher
  layer, which records unreadable ranges instead of filling them.

## Consequences

- Tests hash every synthetic source image before and after each run; any
  change fails the test.
- Code review treats any new way of opening a source as security-relevant.
- A read-only handle does not stop Windows or other programs from writing to a
  mounted source; see ADR-0006 for the system disk and the image-first advice.
