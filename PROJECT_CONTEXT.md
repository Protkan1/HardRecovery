# HardRecovery — Shared Project Context

This file is the concise shared reference for Claude A, Claude B, Claude C and the human developers. Read it at the start of each task together with `CLAUDE.md` and the relevant ADRs. It does not grant permission to install tools, merge PRs or modify files outside a task's scope.

## 1. Product and approved decisions

- HardRecovery is a free, offline disk data recovery and file repair application. Recover as many technically recoverable formats as possible; never promise recovery of destroyed data.
- Windows first; keep the core portable for future Linux/macOS support.
- Rust recovery engine; Tauri GUI later (ADR-0001).
- *Proposal, not yet an accepted ADR:* GUI and CLI separated from the engine through a versioned Engine API with progress and cancellation (see `docs/research/system-architecture.md`).
- Modular, OS-independent core; platform abstraction layer for OS-specific operations.
- Repository: public by developer decision (ADR-0014). No security audit has been done. The exposure audit (history, PR texts, CI logs, access) is required now; the disk safety audit before physical-disk or output code enters `develop`; the release audit and approval from all human developers before the first official product release, as defined in ADR-0014.
- License: PolyForm Noncommercial 1.0.0 (`PolyForm-Noncommercial-1.0.0`), source-available, not OSI open source. Third-party commercial use is restricted according to the actual license, including its exceptions. Do not alter the official text.
- Free, unlimited recovery; no ads, paid features, subscriptions of any kind, telemetry, covert tracking or mandatory internet access.
- Voluntary support through Buy Me a Coffee; no GitHub Sponsors. Do not invent a donation URL or create accounts without authorization.
- **Open items:** copyright/licensor identity, Required Notice, contribution licensing, revenue sharing and applicable legal obligations remain unresolved (`docs/architecture/open-review-items.md`, L-01, L-02, L-09). Do not invent ownership or expose personal information. L-01 has top priority because the source is already public; resolve all of them before the first release.

## 2. Non-negotiable rules

1. No private or sensitive personal data in source, docs, tests, logs, commit messages or repository metadata. Use privacy-preserving commit identities; never print secrets.
2. No credentials, tokens, private keys, personal paths or real user data in the repository.
3. The repository is public. Treat everything pushed or posted (branches, commits, PRs, comments, CI logs) as public at once and irrevocable.
4. The security audit is still outstanding; the exposure audit is required now. No official product release before all audits in ADR-0014 are completed and all human developers have explicitly approved.
5. Never write to the source disk. Source access is read-only. Application read-only access does not prevent OS or other processes from writing.
6. Recovered output must go to a different physical disk. Refuse overlapping or ambiguous physical-disk mappings; no bypass. Recheck before write batches.
7. Use only synthetic data and controlled test images. Prefer generating images during tests; do not commit real disk images or recovered files.
8. Agents must not edit the same files concurrently. Stop and report ownership conflicts.
9. Work on explicitly assigned feature branches, with scoped changes.
10. No direct commits/pushes to `main` after initial setup. Direct commits/pushes to `develop` are strictly forbidden; changes reach `develop` only through reviewed, authorized PR merges. Rules apply even without GitHub branch protection.
11. Never claim impossible, incomplete or unverified recovery as verified success.
12. No destructive GitHub operations, force push, history rewriting or branch deletion without explicit human authorization.

## 3. Technical invariants

- GUI/CLI normally run without administrator privileges. Image analysis requires no elevation. Only narrowly scoped physical-disk operations may require elevation in later phases; restrict local IPC and disk commands to authorized operations.
- Reject the running system disk as a recovery source in the MVP. Do not experiment on real physical disks during foundation/image-parser tasks.
- `SourceReader` exposes no write operation; `OutputSink` is the designated recovery-output writer. Keep source and destination safety independent of UI checks.
- Use checked offset/length arithmetic, bounded memory use and explicit errors. Treat all disk data as untrusted. Avoid uncontrolled panics and unsafe Rust in the core. Any future OS FFI exception requires separate review and approval.
- Centralize source bounds checks; all backends must obey the read contract and pass shared contract tests. A failed exact read invalidates the caller's buffer for that request. Retry/salvage logic belongs in a higher layer.
- Do not assume every disk image uses 512-byte sectors. Sector geometry belongs to the image/partition phase.
- For failing disks, prefer imaging to a separate physical disk before recovery when safe and supported; do not silently override the system-disk policy.

### Recovery outcome contract

| Status | Meaning |
| --- | --- |
| `Verified` | Confirmed size, complete genuine content and adequate passed format/integrity checks (integrity may be explicitly not applicable). Does not guarantee byte-for-byte identity with the original without independent evidence. |
| `RecoveredUnverified` | Content recovered but not fully verified; may include complete content with failed format validation, with reasons recorded. |
| `Partial` | Some genuine content recovered; missing ranges and reasons must be reported. |
| `Failed` | No usable content recovered. Metadata alone does not count as recovered content. |

- A genuinely empty file with trustworthy metadata may be `RecoveredUnverified` with `ConfirmedEmpty`; unknown-size or lost nonempty content is not equivalent. Recorded in ADR-0009.
- Do not count duplicate ranges, fabricated padding, unrelated bytes or unreadable bytes as recovered content. Zero bytes read from the source are original content only when other evidence supports them; zeros returned after TRIM, wiping or formatting are not. Readable bytes at a metadata location do not by themselves prove they still belong to the file (ADR-0009).
- A checksum alone is insufficient. Preserve validation failures and outcome reasons. Derive immutable outcomes from evidence; validators and evidence producers still require independent tests.

## 4. MVP roadmap (proposal, not yet an accepted ADR)

Ordered intent, not completion claims. Only the exclusions in ADR-0006 (running system disk) and ADR-0010 (BitLocker, file repair) are accepted; everything else in this section is a proposal until recorded in an ADR.

1. Rust workspace and read-only core; governance, license and CI.
2. Safe disk-image reader, MBR/GPT partition analysis.
3. Deleted-file recovery: NTFS, then exFAT/FAT32.
4. Contiguous file carving: JPEG, PNG, PDF, ZIP/OOXML.
5. Safe Windows physical-disk access and honest recovery reports.
6. Tauri GUI, integration/security/performance testing, alpha/beta and public release gate.

File repair and BitLocker are outside the initial MVP (ADR-0010). *Proposed, not yet accepted:* fragmented carving, EFS, RAID and other OS disk access also stay outside the initial MVP. Extend later; do not imply they already work. UI scheduling may be adjusted by explicit task decisions.

## 5. Agent collaboration and PR procedure

- Team: three human developers and Claude A, B and, temporarily, C. Default roles (ADR-0015): Claude A owns the recovery engine, platform layer and Cargo workspace; Claude B owns governance, CI, architecture documents and authorized merges; Claude C owns the applications (CLI, engine service, GUI) and the cross-component tests. Task-specific file ownership overrides these defaults.
- All agents read the current repository rules and relevant ADRs, fetch current `develop`, verify the expected base and work only on assigned files. If task context is missing, report the blocker rather than guess.
- `main` is stable; `develop` is integration. Each task gets a scoped branch and PR targeting `develop` unless explicitly instructed otherwise.
- No agent self-approves its PR or edits another agent's branch. Review matrix (ADR-0015): A's PRs are reviewed by B, B's by A, C's by B; critical changes need two independent reviewers. When Claude C leaves, or agents are authors or unavailable, human developers take the missing places; its files and open work are handed over first. ChatGPT coordinates and can review directly on GitHub; its review is additional and never a human approval.
- Open Critical or High findings always block a merge; nobody can waive them, and immutable rules have no exceptions. CI must pass on the combination with the current target branch.
- Only human developers approve, personally on GitHub and for the exact SHA; agents never approve for them. Immutable rules, ADRs and `LICENSE` need approval from every human developer before merge.
- Claude B alone carries out authorized merges in this workflow. Authorization is limited to named PRs and reviewed SHAs; changed commits require renewed review.
- Validate combined changes before merging interdependent PRs, then rerun checks against updated `develop`. Never merge failed/unrun required checks as if they passed. If an exceptional bootstrap sequence is needed, obtain explicit authorization and document it.
- Branch protection is not enabled yet; status and plan are in `docs/architecture/github-security-plan.md`. Until then, apply these rules manually. Agents do not change repository settings without explicit authorization, never bypass protections, and use least-privilege, non-admin access where possible.
- Reports and human-facing conversations: Turkish. Source code, code comments, technical docs, commits and PR descriptions: English.

### Compact task format

Each prompt needs only: task ID, goal, expected base/relevant PR SHAs, owned paths, branch, concrete deliverables, acceptance checks, exceptions/permissions, and report requirements. Reference this file and `CLAUDE.md` instead of repeating the full policy. Never omit task-specific scope or permissions.

### Compact result format (in Turkish)

Task ID; status; branch/PR/base and head SHA; changed files; implementation summary; tests passed/failed/not run; dependencies/licenses; privacy/security findings; blockers and remaining risks; sanitized critical diff excerpts when needed. Review reports also name the exact reviewed SHA and severity of each finding. Stop after the task; do not autonomously begin the next phase.

## 6. Quality and privacy gates

- Run relevant Rust checks: `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo build --workspace --locked`.
- CI: Linux and Windows checks, cargo-deny advisory/license checks, secret and personal-data scans. Use locked dependencies where supported, minimal workflow permissions, verified/pinned third-party Actions and a reviewed toolchain policy. Do not install tools without appropriate permission.
- Privacy scanner must fail closed on scan errors; review relevant commit history, metadata, messages, paths and content, including subsequently deleted content. Redact findings. Use synthetic regression tests and narrow allowlists. No scanner guarantees detection of all personal data.
- No test suppression or weakened checks to manufacture success. Distinguish reported, independently verified, failed and unrun checks.
- Review transitive licenses and advisories before adding dependencies. No incompatible third-party code copying. MPL-2.0 requires separate approval; exFAT patent/licensing and contribution terms remain open review items.

## 7. Authority and maintenance

`CLAUDE.md` and human-approved ADRs are the authoritative repository rules. This file is a compact index/reference, not a competing policy. If it conflicts with an authoritative decision or a newer explicit human instruction, stop and report the discrepancy instead of silently choosing. Do not change immutable rules or approve new architecture decisions through this summary alone.

Keep live task status, PR SHAs, test counts and transient findings in PR reports or a separate status document; do not duplicate them here. Update this file only when durable decisions change, in an authorized documentation task, with review. Follow the active task instructions; this reference never grants merge permission.
