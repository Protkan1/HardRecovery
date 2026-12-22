# ADR-0014: Public repository during development

- **Status:** Accepted once every human developer has approved the pull request
  that adds it; not valid before. Supersedes the repository visibility point of ADR-0012
- **Date:** 2026-12-22
- **Task:** HR-TEAM-EXPANSION

## Context

The immutable rules required the repository to stay private during
development and to go public only after a security audit and explicit approval
from the human developers. ADR-0012 repeated this.

On 2026-12-22 the repository was made public deliberately. The developers then
decided, as stated in the task instructions, that it stays public.

What was and was not done before the change:

| Condition of the old rule | State |
|---------------------------|-------|
| Security audit | **Not done.** No audit report exists. |
| Explicit approval from the human developers | Given as a joint developer decision in the task instructions. Individual approvals are **not recorded** in the repository. |
| Automated scans | The secret scan (gitleaks) and the heuristic personal data scan passed on the full history on 2026-12-22. They are **not** a security audit. |

## Decision

- The repository is public during development. Being public is not a release.
- Immutable rules 3 and 4 are changed accordingly. The audit is not waived: it
  stays open as S-01 and must be completed before the first release, together
  with explicit approval from all human developers.
- Each developer personally records their approval of this decision on the pull
  request (S-02). This is required before this ADR is merged (ADR-0015).
- All other immutable rules stay unchanged, in particular privacy, read-only
  access to the source disk, and output on a different physical disk.
- Changing the visibility again needs approval from the human developers
  (immutable rule 12).

## Consequences

- Every push, pull request, comment and CI log is public at once. Copies may
  exist after deletion; making the repository private again does not undo
  exposure. A leaked secret must be revoked.
- Unfixed vulnerabilities must not be discussed in public pull requests or
  issues. A private reporting channel is needed (S-03).
- The source is available to anyone under PolyForm Noncommercial 1.0.0 while
  the licensor is still undecided. L-01 is therefore the top priority open
  item.
- Pull requests from outside the team are possible. They are not merged until
  contribution terms are decided (L-02).
- Branch protection and GitHub's security features become available. Remaining
  steps are applied under the [GitHub security plan](../architecture/github-security-plan.md)
  after separate authorisation.
