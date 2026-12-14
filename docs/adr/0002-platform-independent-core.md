# ADR-0002: Platform-independent core

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Windows is the first target; Linux and macOS are planned. OS-specific code
spread through the engine would make later ports expensive and risky.

## Decision

- The core (partition and file system parsing, carving, validation, result
  handling) depends only on a byte-level source abstraction: read bytes at an
  offset, size and sector size.
- All OS access goes through a **Platform Abstraction Layer (PAL)** with one
  implementation per OS (`pal/windows` first).
- The PAL exposes capabilities, not OS names.

## Consequences

- A new OS needs a new PAL implementation, not a new engine.
- Windows-only code is compiled only on Windows, so CI must lint and build on
  Windows as well as Linux (see the CI workflow).
