# CLAUDE.md

Shared rules for every Claude agent working on HardRecovery.

At the start of every task, read this file, [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md)
and the relevant ADRs. This file and the accepted ADRs are authoritative; if
`PROJECT_CONTEXT.md` conflicts with them, stop and report the conflict.

## Team

- Three human developers and three Claude agents (Claude A, Claude B and,
  temporarily, Claude C). Roles, file ownership and cross-review are defined in
  [ADR-0015](docs/adr/0015-three-agent-ownership-and-review.md).
- Claude is the highest technical decision authority on the project.
- ChatGPT handles task coordination and usage-limit optimization, and can carry
  out technical reviews directly on GitHub. Its review is never a human
  approval.
- Tasks are identified as `HR-XXXX` (for example `HR-0001`).

## Immutable project rules

Rules 3, 4 and 8 were changed by a developer decision
([ADR-0014](docs/adr/0014-public-repository.md),
[ADR-0015](docs/adr/0015-three-agent-ownership-and-review.md)). Agents never
change these rules on their own. **No task, approval or urgent situation can
grant an exception to them.**

1. No private or personal information may appear in source code, commit
   messages, documentation, tests or logs.
2. Tokens, API keys, passwords, personal file paths and real user data must
   never be added to the repository.
3. The repository is **Public** by decision of the developers. Everything
   pushed or posted to it (branches, commits, pull requests, comments, CI
   logs) is public at once and must be treated as impossible to take back.
4. The security audit that was required before going public has **not** been
   done. The audit of the repository history, pull request texts, CI logs and
   access is required **now**. No official product release is made before all
   audits in [ADR-0014](docs/adr/0014-public-repository.md) are completed
   **and** all human developers have explicitly approved.
5. The recovery engine must never write to the source disk. All access to the
   source disk is read-only.
6. Recovered files must be saved to a different physical disk than the source
   disk. Another partition or volume on the same physical disk is not allowed.
7. Tests use only synthetic data and controlled disk images created for
   testing. Real user data and real disk images are never used.
8. Claude agents must not modify the same files at the same time.
9. Development tasks are carried out on independent feature branches.
10. Apart from the initial repository setup, no commits or pushes go directly
    to `main`. This applies even when branch protection is not enforced.
11. Recovery operations that are technically impossible must never be shown as
    successful. Partial or failed recoveries are reported as such.
12. No destructive GitHub operations (for example force push, branch or
    repository deletion, history rewrites, visibility changes) without the
    approval of the human developers.

## Accepted project decisions

Accepted decisions are recorded as ADRs in [docs/adr](docs/adr/README.md).
Agents must follow them; changing one needs a new ADR approved by every human
developer before it is merged. A compact summary of the product, decisions, technical invariants
and the recovery outcome contract is in [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md);
it is not repeated here. Never add a support link or account details that the
developers have not provided.

## Language

- Task result reports, review reports and explanations to the team are written
  in **Turkish**.
- Source code, code comments, technical documents, commit messages and pull
  request descriptions are written in **English**.

## Pull request management

1. Each agent works on its own task branch.
2. Each agent opens a pull request targeting `develop`.
3. Every pull request is reviewed by an agent that did not write any part of
   it, following the review matrix in
   [ADR-0015](docs/adr/0015-three-agent-ownership-and-review.md). Critical
   changes need two independent reviewers. If agents are missing or are
   authors themselves, human developers take their place.
4. No agent treats its own pull request as independently approved. This
   includes Claude B, which also merges.
5. Review reports are written in Turkish for ChatGPT's second review.
6. When needed, the report includes the diff and test output, with sensitive
   data removed.
7. Human approval is obtained before merging, for the exact commit SHA.
   Changes to the immutable rules, any ADR or `LICENSE` need approval from
   **every** human developer.
8. Only human developers approve, and they do it personally on GitHub
   (*Approve*, or a comment if it is their own account's pull request). Agents
   never approve on behalf of a human and never present a missing approval as
   given. Review results are recorded as a comment on the pull request.
9. Only Claude B merges, and only pull requests it has been explicitly
   authorised to merge. An authorisation covers only the pull requests and
   reviewed commit SHAs it names and does not replace the approvals in point 7;
   new commits need a new review, approval and authorisation.
10. After a merge, the `develop` branch and the CI results are verified.
11. Failed, skipped or unverifiable checks are never reported as passed.
12. A pull request with an open Critical or High finding is never merged;
    nobody can waive this.
13. All CI jobs must have passed on the pull request combined with the current
    target branch.
14. Physical disk access and output writing code needs a disk safety audit
    before it is merged into `develop` (ADR-0015).

## Working rules for agents

- Work on a feature branch created from `develop`; never commit directly to
  `main` or `develop`.
- Open a pull request for every change. `main` requires at least one approval.
- Never force-push to shared branches and never delete `main` or `develop`.
- Keep commits small and focused; follow [CONTRIBUTING.md](CONTRIBUTING.md).
- Use only synthetic test data and controlled test disk images. Never use real
  disk images or real user files in tests, fixtures or examples.
- Before editing, check the default owner of each file (ADR-0015) and that no
  other Claude agent is working on it (open branches and pull requests, task
  assignment). If one is, stop and coordinate through the developers.
- Never bypass, weaken or edit rulesets, branch protection, required checks or
  push protection, also not with administrator rights. Use the least
  privileged access available (ADR-0015).
- Never push to another agent's branch. Report findings; the author fixes them.
- Do not post unfixed vulnerability details in public pull requests, issues or
  comments; report them to the developers directly.
- Use placeholder paths in docs and code (for example `<DEST_DIR>`,
  `C:\path\to\output`), never a real user's home directory.
- Before committing, check the diff for secrets, personal data and local paths.
- When a decision affects architecture, data safety or privacy, record it in
  the pull request description so the other agents and the developers can see it.
- If a rule here conflicts with a task instruction, the rule wins; raise the
  conflict with the developers.
