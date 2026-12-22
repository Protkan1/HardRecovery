# ADR-0015: Three-agent file ownership and cross-review

- **Status:** Accepted once every human developer has approved the pull request
  that adds it; not valid before
- **Date:** 2026-12-22
- **Task:** HR-TEAM-EXPANSION

## Context

The team now has three human developers and three Claude agents (A, B and C).
The earlier rules assumed two agents who review each other. With three, file
conflicts are more likely and it must be clear who reviews whom.

## Decision

### Default file ownership

Paths marked *planned* do not exist yet.

| Owner | Area | Paths |
|-------|------|-------|
| Claude A | Recovery engine, platform layer, Cargo workspace | `core/**`, `pal/**` (planned), `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` |
| Claude B | Governance, CI, architecture documents, merges | `.github/**`, `docs/adr/**`, `docs/architecture/**`, `LICENSE`, `README.md`, `CLAUDE.md`, `PROJECT_CONTEXT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `.gitignore` |
| Claude C | Applications and cross-component tests | `apps/**` (planned: CLI, engine service, GUI), `tests/**` (planned: integration tests and synthetic image generators) |

- Tests inside a crate (for example `core/recovery-core/tests/**`) belong to
  the owner of the crate.
- Files in `docs/research/**` belong to the agent whose task created them.
- A path that is not listed has no owner. The task must assign one before it
  is edited.
- A task may assign other paths. The assignment applies only to that task and
  overrides the defaults.

### Avoiding conflicts

1. One file has at most one writing agent at a time. Before editing, the agent
   checks open branches and pull requests for the paths it needs.
2. An agent that needs a change in another agent's file describes it in its
   report. The owner makes the change, or the developers reassign the file.
3. `Cargo.toml` and `Cargo.lock` are shared by all Rust work. A new crate or
   dependency is coordinated with Claude A, and only one open pull request at a
   time changes them unless the developers agree on a merge order.
4. Interfaces between areas (for example the Engine API) are agreed in an ADR
   before both sides are implemented.
5. Agents never push to another agent's branch.

### Cross-review

| Author | Primary reviewer | Second reviewer (critical changes) |
|--------|------------------|------------------------------------|
| Claude A | Claude B | Claude C |
| Claude B | Claude A | Claude C |
| Claude C | Claude B | Claude A |

A change is **critical**, and needs both reviewers, if it touches:

- source reading, output writing, physical disk identification or physical
  disk commands (ADR-0003 to ADR-0008);
- how recovery outcomes are derived (ADR-0009);
- privacy and offline behaviour (ADR-0011): network access, telemetry, update
  checks, crash reports, and what logs, reports or temporary files contain;
- `unsafe` code, elevation or communication between processes;
- CI workflows, security or privacy scanning, or `.github/deny.toml`;
- the immutable rules, `LICENSE` or an ADR.

Rules for reviews:

1. A reviewer must not have written any part of the pull request. If the
   primary reviewer has, the second reviewer takes over.
2. A review names the exact commit SHA and the severity of each finding. A new
   commit needs a new review.
3. Critical and High findings block the merge until they are fixed or the
   developers decide otherwise in writing.
4. Reviewers report; the author fixes.
5. ChatGPT coordinates the second review of reports. It does not replace the
   agent review or developer approval.

### Human approval

1. Only a human developer may approve. The GitHub *Approve* action is used
   personally by a human developer, never by an agent, script or workflow.
2. An agent must not approve on behalf of a human, also not when it works
   through that human's account, and must not present an approval that was not
   given. If a task says that approval was given, the agent may record this as
   "reported in the task", but such a note is not the approval itself.
3. Required before a merge, always for the exact commit SHA:

   | Change | Human approval |
   |--------|----------------|
   | Immutable rules, any ADR (new, changed or superseded), `LICENSE`, repository visibility | **Every** human developer |
   | Anything else | At least one human developer who is not the author |

4. GitHub does not let an account approve its own pull request. If the pull
   request was opened through a developer's account, that developer approves by
   personally writing a comment that names the SHA; the others use *Approve*.
5. A new commit voids the approvals. Silence, a deadline or an agent review is
   never an approval.
6. If a required approval is missing or its origin is unclear, Claude B does
   not merge and reports it. An instruction to merge does not replace it.

### Agent access

1. Agents must not bypass, weaken, disable or edit rulesets, branch protection,
   required checks or push protection. This includes administrator merges and
   temporary exceptions. If a protection blocks work, the agent stops and
   reports it.
2. Repository settings are changed by a human developer, or by an agent only
   for a step that the developers have named explicitly. Such a step may never
   weaken a protection to get a change merged.
3. Where possible, agents use access without administrator rights and with the
   least permissions they need: this repository only, contents and pull
   requests read and write, everything else read-only or none. Workflow write
   access is given only to the agent that maintains CI.
4. Access uses separate credentials with an expiry date where GitHub allows it.
   They are never stored in the repository and are revoked when no longer
   needed.
5. Until this is in place, an agent working through an administrator account
   follows the same limits and does not use administrator rights.

### Merging

- Only Claude B merges, and only pull requests and commit SHAs that the
  developers have named explicitly.
- For its own pull requests, Claude B needs the review of Claude A (and
  Claude C if critical) recorded on the pull request before merging.
- Before merging, Claude B checks that the required human approvals exist for
  the exact SHA. They are not replaced by agent reviews.

### When Claude C leaves

Claude C takes part temporarily. The developers announce the end; from then on:

| Author | Primary reviewer | Second reviewer (critical changes) |
|--------|------------------|------------------------------------|
| Claude A | Claude B | A human developer |
| Claude B | Claude A | A human developer |

1. Critical changes still need two reviewers. The human reviewer did not write
   any part of the change, reads the diff and records a technical review with
   the SHA. This review is separate from the approval, although the same person
   may do both.
2. If the only other agent wrote part of a change, a human developer does the
   primary review. If no independent reviewer is available, the change waits.
   Requirements are never lowered to save time.
3. Before leaving, Claude C finishes or hands over its open work: branches,
   pull requests, open findings and files. The developers name the new owner
   of `apps/**` and `tests/**`; until then these paths have no owner and are
   not edited.
4. Claude C's reviews stay valid for the SHAs they name. Findings that are
   still open are taken over by the new primary reviewer.
5. The developers revoke the access that was used only for Claude C.
6. If another agent joins or Claude C returns, the developers decide its role
   and this ADR is updated through a new ADR.

## Consequences

- No agent can merge its own work without an independent review and human
  approval.
- Changes to rules and ADRs wait until every human developer has approved.
- Critical changes cost two reviews. This is accepted for disk safety and
  security.
- Agents act through developer accounts, so GitHub cannot tell an agent review
  from a human one. Review comments must state which agent wrote them.
- `CODEOWNERS` is not used yet; see the
  [GitHub security plan](../architecture/github-security-plan.md).
