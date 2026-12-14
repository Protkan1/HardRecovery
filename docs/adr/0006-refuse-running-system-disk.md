# ADR-0006: Refuse the running system disk in the MVP

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Windows continuously writes to the disk it runs from (page file, logs,
temporary files, updates). Those writes can overwrite deleted data, and the
read-only rule cannot be guaranteed for that disk.

## Decision

- In the MVP the software **refuses** any source physical disk that holds the
  running operating system, the HardRecovery executable, or the log or
  temporary directories in use.
- There is no override in the MVP.
- Users are advised to recover such a disk from another computer, or to image
  it first with suitable tools and analyse the image.

## Consequences

- Some users cannot recover from their only disk with HardRecovery in the MVP.
- A portable build that runs from removable media is recommended so the
  software itself is not installed on a source disk.
- Revisiting this decision after the MVP requires a new ADR.
