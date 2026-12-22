# Open Review Items

Items that must be checked or decided before code or a release depends on
them. Close an item by linking the evidence (test, ADR or review) and moving it
to the "Closed" section. Do not delete items.

## Unverified technical statements

These come from `docs/research/recovery-engine.md`, where they are marked
**[V]** (domain knowledge, not checked against a source). Each must be verified
on synthetic disk images before code relies on it.

| ID | Statement | Source section | Verify by |
|----|-----------|----------------|-----------|
| V-01 | NTFS: a deleted file's FILE record often remains, marked not in use, until reused. | §4 | Synthetic NTFS image, delete, inspect `$MFT` |
| V-02 | FAT32: a deleted entry's first name byte becomes `0xE5`. | §4 | Synthetic FAT32 image |
| V-03 | FAT32: the FAT chain of a deleted file is cleared. | §4 | Synthetic FAT32 image |
| V-04 | FAT32: Windows may clear the high 16 bits of the first cluster on delete. | §4 | Synthetic FAT32 image with clusters above 65,535 |
| V-05 | ATA/SCSI pass-through (including SMART) normally needs a read-write handle. | §3 | Documentation review; no test on real disks |
| V-06 | A full format on Windows Vista and later overwrites the volume. | §8 | Synthetic VHD, full format, inspect |
| V-07 | Some SMR hard disks support TRIM. | §8 | Documentation review |

## License and legal

| ID | Item | Status |
|----|------|--------|
| L-01 | **PRIORITY. Licensor and copyright holder(s)** are not stated, and no `Required Notice:` line exists. The source is already public under a license without a named licensor, so nobody can be asked for a commercial license and the notice cannot be passed on. All three developers must decide who the licensor is. Nothing has been invented. | **Open, top priority**; blocks release |
| L-02 | **Contributions:** how contributions from several people are licensed to the licensor (for example a contributor license agreement or assignment). Now covers three developers and possible outside contributors. | Open, decide together with L-01; outside pull requests are not merged until then |
| L-03 | **exFAT patents:** Microsoft publishes the exFAT specification but runs a patent licensing program. Assess whether a noncommercial, free distribution needs a license. | Open, legal review before release |
| L-04 | **Transitive dependency licenses** were not audited in the research. `cargo-deny` checks them in CI. It ran and passed on `develop` at `1faf28a9` ([run 51107096982](https://github.com/Protkan1/HardRecovery/actions/runs/51107096982)), where the workspace had **no external dependencies**. | CI check verified; each new dependency is a critical change and must pass it |
| L-05 | **Proposed crates** from the research (`ntfs`, `mft`, `gpt`, `mbrman`, `fatfs`, `exfat`) need evaluation for maintenance status, damage tolerance and write support before use. | Open |
| L-06 | **Tauri front-end (JavaScript) dependencies** need a license check equivalent to `cargo-deny`. | Open until the GUI exists |
| L-07 | **Commercial use wording:** confirm that the README summary of PolyForm Noncommercial matches the developers' intent, for example for paid recovery services and company use. | Open, developer review |
| L-08 | This project documentation is not legal advice. A legal review is recommended before the first public release. | Open |
| L-09 | **Revenue sharing** between the developers (for example voluntary support income) and related legal obligations are unresolved. | Open, developer decision |

## Public repository

See [ADR-0014](../adr/0014-public-repository.md) and the
[GitHub security plan](github-security-plan.md).

| ID | Item | Status |
|----|------|--------|
| S-01 | **Exposure audit** of repository history, pull request texts, CI logs and access. It was required before going public and has not been done. Scope: security plan, step 7a. | **Open, required now**; blocks the `main` synchronisation, physical disk and output code, and release |
| S-02 | The decision to go public was given as a joint developer decision in the task instructions. **Individual approvals** of the three developers are not recorded in the repository. | Open, each developer records approval in a pull request comment |
| S-03 | Branch protection, the GitHub Actions restrictions and Dependabot alerts are **not enabled**. Secret scanning, push protection and private vulnerability reporting were enabled by the developers on 2026-12-22. | Partly done; the rest needs authorisation |
| S-04 | The **Vercel** GitHub App had broad write access to the repository without being used. A developer reported that its access was removed on 2026-12-22. | Done. Checked on 2026-12-22: commit `841e9e1c`, pushed after the removal, got no `vercel` check suite, unlike every earlier commit checked |
| S-05 | **Agent access:** Claude B works through an account with administrator rights. ADR-0015 asks for access without them where possible. | Open, developer decision; plan step 8 |
| S-06 | `main` still shows outdated information (private repository, two agents, no license). | Open, see the [main synchronisation plan](main-sync-plan.md) |
| S-07 | **Disk safety audit** of code that accesses physical disks or writes output. Scope: security plan, step 7b. | Open, blocks merging that code into `develop` |
| S-08 | **Release audit** of the whole product. Scope: security plan, step 7c. | Open, blocks the first official product release |

## Process

**P-05 is done.** All Rust jobs and `cargo-deny` ran and passed on `develop` at
`1faf28a9` ([run 51107096982](https://github.com/Protkan1/HardRecovery/actions/runs/51107096982)),
after the combined run on pull request #6. This note replaces the status in the
table; the row moves to "Closed" after pull request #7, which changes the
neighbouring row, is merged.

| ID | Item | Status |
|----|------|--------|
| P-01 | Branch protection is available now that the repository is public, but not enabled; review and merge rules are enforced by process only. | Open, see S-03 |
| P-02 | The research documents use older result state names; ADR-0009 is authoritative. | Informational |
| P-03 | The privacy scan is a heuristic. It cannot find every kind of personal data (for example names, addresses or data in binary files); human review remains required. | Accepted risk |
| P-04 | Pinned checksums for gitleaks and cargo-deny were taken from the same GitHub release as the binaries. They detect corruption and later replacement, not a compromised release. | Accepted risk |
| P-05 | `.github/deny.toml` and the Rust workflow have not yet run against a real workspace; they must be verified in the combined CI run. | Open |
| P-06 | MVP scope beyond ADR-0006/0010 (fragmented carving, EFS, RAID, other OS disk access, roadmap order) and the versioned Engine API with progress and cancellation are proposals, marked as such in `PROJECT_CONTEXT.md`, until recorded as accepted ADRs. | Open, developer confirmation |

## Review follow-ups

Findings from the HR-0003 reviews that did not block merging HR-0003. Each
needs a fix or an explicit decision in a later task. Items marked mandatory
block the work named in their status.

| ID | Area | Item | Status |
|----|------|------|--------|
| R-01 | Core (N1) | The `contract` test helper is part of the public library API; consider moving it behind a test-support feature. | Open |
| R-02 | Core (N2) | `contract::verify` does not cover read errors or the buffer after a failed read; backends need their own tests (documented in `SourceBackend`). | Open, documented |
| R-03 | Core (N5) | The `InvalidInput` branch in `MemorySource::read_range` is unreachable and untested. | Open |
| R-04 | Core (N6) | A backend could keep a `SourceRange` and reuse it on another source; the core trusts backends. The `SourceBackend` risk section covers false read results but not this case, and the `SourceRange` documentation does not say that a range is valid only for the source and call it was created for. | Accepted risk; **documentation missing**, to be added in the core |
| R-05 | Core (L2) | Detection of unexplained zero-filled ranges (TRIM, wiping) is not implemented yet; required by ADR-0009 rule 9 before validators can yield `Verified`. | Open |
| R-06 | Core (L3) | `unsafe_code = "forbid"` at workspace level conflicts with the future Windows platform layer; an FFI exception needs separate review and approval. | Open |
| R-07 | Privacy scan | Heuristic: names, postal addresses, data in binary files and unusual path forms are not detected. | Accepted risk (P-03) |
| R-08 | Core | **No evidence of file ownership.** `RecoveryEvidence` cannot express whether the recovered bytes are shown to belong to the original file (ADR-0009 rule 10), for example allocation state or signs of reallocation. `assess` can therefore return `Verified` without considering it. | Open, **mandatory: must be resolved before the first recovery validator is implemented** |

## Closed

| ID | Item | Resolution |
|----|------|------------|
| P-07 | Temporary CI bootstrap exception (`gate` job) that skipped the Rust checks for the HR-0003 governance PR. | Removed after PR #4 and PR #5 were merged; all Rust jobs now always run. |
| N3 | Compile-fail doctests did not pin error codes. | Pinned to E0277 and E0616 in PR #5. |
| N4 | Contradicted unconfirmed size gave an error without guidance. | Documented and tested in PR #5. |
| L4 | No pinned Rust version. | `rust-toolchain.toml` and `rust-version` 1.100.0 in PR #5. |
| L5 | `SourceRange::new` was public. | Made crate-private in PR #5. |

