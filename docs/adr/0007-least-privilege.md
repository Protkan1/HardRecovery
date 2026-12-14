# ADR-0007: Least privilege; image analysis as a normal user

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Raw physical disk access on Windows requires administrator rights. Parsing
hostile disk data with elevated rights increases the impact of any bug.

## Decision

- **Disk image analysis runs with normal user rights.** It must never require
  or request elevation.
- Elevation is requested only for physical disk access, and only for the
  smallest component that needs it (an engine service process). The GUI and
  CLI front ends do not run elevated for image work.
- The elevated component exposes a minimal command set over a local channel
  restricted to the current user, and validates every input.
- No component holds more rights than its task needs (least privilege).
- Advice for failing or valuable disks: image once to another physical disk,
  then work only on the image.

## Consequences

- The process split adds IPC complexity.
- Physical-disk features are unavailable without administrator rights; the
  software explains why instead of failing silently.
