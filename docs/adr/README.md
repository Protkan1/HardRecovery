# Architecture Decision Records

Each file records one accepted decision. A changed decision gets a new ADR
that supersedes the old one; accepted ADRs are not rewritten.

Where an ADR conflicts with a document in `docs/research/`, the ADR wins.

| ADR | Title |
|-----|-------|
| [0001](0001-rust-engine-and-tauri-gui.md) | Rust recovery engine and Tauri GUI |
| [0002](0002-platform-independent-core.md) | Platform-independent core |
| [0003](0003-read-only-source-reader.md) | Read-only SourceReader and prohibition of source writes |
| [0004](0004-output-sink-single-writer.md) | Recovery output only through OutputSink |
| [0005](0005-separate-physical-disk-fail-closed.md) | Output on a different physical disk; refuse ambiguous mappings |
| [0006](0006-refuse-running-system-disk.md) | Refuse the running system disk in the MVP |
| [0007](0007-least-privilege.md) | Least privilege; image analysis as a normal user |
| [0008](0008-physical-disk-command-allowlist.md) | Safe allowlist for physical disk commands |
| [0009](0009-recovery-result-states.md) | Common recovery result states |
| [0010](0010-mvp-exclusions-bitlocker-repair.md) | BitLocker and file repair are out of the MVP |
| [0011](0011-privacy-and-offline-operation.md) | Privacy and offline operation |
| [0012](0012-license-and-distribution.md) | License and distribution model |
| [0013](0013-third-party-dependency-licenses.md) | Third-party dependency license policy |
| [0014](0014-public-repository.md) | Public repository during development |
| [0015](0015-three-agent-ownership-and-review.md) | Three-agent file ownership and cross-review |

Open review items are tracked in
[`docs/architecture/open-review-items.md`](../architecture/open-review-items.md).

## Template

```
# ADR-NNNN: Title

- **Status:** Proposed | Accepted | Superseded by ADR-NNNN
- **Date:** YYYY-MM-DD
- **Task:** HR-XXXX

## Context
## Decision
## Consequences
```
