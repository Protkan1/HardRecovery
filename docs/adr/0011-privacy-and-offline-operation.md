# ADR-0011: Privacy and offline operation

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Disk contents are highly sensitive personal data. Users must be able to trust
that nothing leaves their computer.

## Decision

- The software works **fully offline**. No feature requires an internet
  connection.
- **No telemetry, analytics, crash upload, advertising or hidden tracking.**
- No update check or other network access happens without an explicit user
  action; any future network feature needs a privacy review and a new ADR.
- Logs are local, contain no file contents, and minimise or mask file names
  and paths.

## Consequences

- Diagnostics depend on users sharing reports voluntarily.
- Dependencies are reviewed for unexpected network access.
