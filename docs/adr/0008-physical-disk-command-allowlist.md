# ADR-0008: Safe allowlist for physical disk commands

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Device control commands can change disks (lock, dismount, format, trim,
partition, pass-through). A read-only handle limits some of them, but not
every command depends on the handle's access rights in an obvious way.

## Decision

- Only an explicit **allowlist of query-type device commands** may be sent to a
  source: device size and geometry, partition layout, device and storage
  properties, volume disk extents, device number, and TRIM/seek-penalty
  descriptors.
- Everything else is forbidden, including lock, dismount, format, TRIM,
  partition changes, and ATA/SCSI/NVMe pass-through (which also excludes
  SMART in the MVP).
- The allowlist lives in one place in the Windows PAL and is enforced by a
  single function through which all device commands pass.

## Consequences

- Adding a command needs a reviewed change to the allowlist and a test.
- Health data such as SMART is not available in the MVP.
