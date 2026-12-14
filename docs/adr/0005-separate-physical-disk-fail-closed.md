# ADR-0005: Output on a different physical disk; refuse ambiguous mappings

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Immutable project rule 6: recovered files must be saved to a different
physical disk. Drive letters, partitions and volumes do not identify the
physical disk; spanned volumes, Storage Spaces, RAID, mounted virtual disks,
mount points, junctions, `subst` drives and network paths can hide it.

## Decision

- The destination path is resolved to its final real location, then mapped to
  the **set of physical disks** that back it. The source is mapped the same way.
  When the source is an image file, the disks holding the image file are used.
- **Any overlap between the two sets is refused.** Another partition or volume
  on the same physical disk is refused.
- **If the mapping cannot be proven, the operation is refused** (fail closed).
  There is no override in the GUI or CLI.
- The check is repeated immediately before each write batch, because disks can
  be removed or renumbered during a job.
- Network destinations are refused in the MVP.
- When the source is an image file, the disk the image was originally taken
  from may be unknown; the software states this to the user.

## Consequences

- Some valid setups are refused. This is accepted: a false refusal costs
  convenience, a false acceptance can destroy data.
- Topology detection needs a broad test matrix with mocked disk layouts.
