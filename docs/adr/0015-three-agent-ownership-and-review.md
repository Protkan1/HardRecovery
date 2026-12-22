# ADR-0015: Three-agent file ownership and cross-review

- **Status:** Accepted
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

### Merging

- Only Claude B merges, and only pull requests and commit SHAs that the
  developers have named explicitly.
- For its own pull requests, Claude B needs the review of Claude A (and
  Claude C if critical) recorded on the pull request before merging.
- Developer approval is always required and is not replaced by agent reviews.

## Consequences

- No agent can approve and merge its own work without another agent and a
  developer.
- Critical changes cost two reviews. This is accepted for disk safety and
  security.
- Agents act through developer accounts, so GitHub cannot tell an agent review
  from a human one. Review comments must state which agent wrote them.
- `CODEOWNERS` is not used yet; see the
  [GitHub security plan](../architecture/github-security-plan.md).
