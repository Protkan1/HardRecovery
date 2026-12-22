# ADR-0004: Recovery output only through OutputSink

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

If several components can write files, it becomes hard to prove that nothing
writes to the source or to an unsafe destination.

## Decision

- **`OutputSink` is the only component that writes recovered data**, reports,
  manifests and session state.
- Every write goes through the destination policy (ADR-0005) before it starts.
- Files are written under a temporary name and renamed when complete, so an
  interrupted write never leaves a file that looks complete.
- Recovered file names are sanitised (path separators, `..`, reserved device
  names, invalid characters) so nothing can be written outside the chosen
  destination folder.

## Consequences

- A CI or review check must flag write-capable file APIs outside the
  `OutputSink` and the PAL file writer once code exists.
- Recovered files are never executed or opened by the software.
