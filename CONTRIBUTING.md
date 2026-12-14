# Contributing to HardRecovery

## Branches

| Branch      | Purpose                                              |
|-------------|------------------------------------------------------|
| `main`      | Stable, release-ready code. Protected by process.    |
| `develop`   | Integration branch for ongoing work.                 |
| `feature/*` | New features, created from `develop`.                |
| `fix/*`     | Bug fixes, created from `develop`.                   |
| `hotfix/*`  | Urgent fixes, created from `main`, merged back to both. |
| `docs/*`    | Documentation-only changes.                          |

Branch names use lowercase and hyphens and should include the task id when
there is one, for example `feature/hr-0012-ntfs-mft-parser`.

Rules:

- Every development task gets its own independent branch.
- Never commit directly to `main` or `develop`. For `main` this rule has only
  one exception, the initial repository setup, and it applies even when branch
  protection is not enforced by GitHub.
- Never force-push to `main` or `develop`.
- Never delete `main` or `develop`.
- Destructive GitHub operations (force push, branch or repository deletion,
  history rewrites, visibility changes) need approval from the human developers.
- The two Claude agents must not modify the same files at the same time.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <short summary>

[optional body]

Refs: HR-XXXX
```

Types: `feat`, `fix`, `docs`, `refactor`, `test`, `build`, `ci`, `chore`, `perf`.

- Summary in the imperative mood, at most 72 characters.
- One logical change per commit.
- Commit messages must not contain personal information, secrets or local paths.

## Pull requests

- Feature and fix branches open pull requests into `develop`.
- Releases are merged from `develop` into `main` through a pull request.
- Every pull request into `main` needs at least one approving review.
- The description must state what changed, why, how it was tested, and the
  related task id.
- Pull requests must not include secrets, personal data, disk images or
  recovered user files.
- Changes that touch how the source disk is accessed must explain how the
  read-only guarantee is preserved.

## Review and merge process

1. Each agent works on its own task branch.
2. Each agent opens a pull request targeting `develop`.
3. Claude B performs the primary technical review of pull requests.
4. Claude B must not treat its own pull request as independently approved.
5. Review reports are written in Turkish for ChatGPT's second review.
6. When needed, the report includes the diff and test output, with sensitive
   data removed.
7. Developer approval is obtained before merging.
8. The approval and the review result are recorded as a comment on the GitHub
   pull request.
9. Claude B merges only pull requests it has been explicitly authorised to
   merge, at the reviewed commit SHAs; new commits need a new review.
10. After a merge, the `develop` branch and the CI results are verified.
11. Failed, skipped or unverifiable checks are never reported as passed.

Branch protection is not available on the current GitHub plan, so these rules
are enforced by process, not by GitHub.

## Continuous integration

Every pull request to `develop` or `main` runs:

| Workflow | Checks |
|----------|--------|
| `Rust` | `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` on Linux; clippy, `cargo build --locked` and tests on Windows; `cargo-deny` for advisories (vulnerabilities, unsound, unmaintained, yanked), licenses, bans and sources |
| `Privacy` | Secret scan (gitleaks, redacted) and a personal data scan of file contents, file names, commit messages and commit metadata for every commit in the pull request, including content deleted by later commits |

- If the Rust workspace (`Cargo.toml` and `Cargo.lock`) does not exist, the
  Rust jobs fail with a clear message instead of passing.
- **Temporary HR-0003 bootstrap exception:** for a pull request from
  `feature/hr-0003-b-governance-ci` into `develop`, while neither branch has a
  `Cargo.toml`, the Rust jobs are skipped and reported as *not applicable*
  (never as passed). Every other pull request, every push, the integration
  branch and the combined validation run all Rust checks. The exception is
  removed once HR-0003 is merged (open review item P-07).
- The privacy scan fails closed: if git or the scan itself fails, the job
  fails. It is a heuristic and does not replace human review.
- Third-party actions are pinned to a full commit SHA. Downloaded tools
  (gitleaks, cargo-deny) are pinned to a version and SHA-256 checksum.
- The Rust toolchain comes from `rust-toolchain.toml` when present; otherwise
  CI uses the pinned fallback version in the workflow.
- Workflows have read-only permissions and never use `pull_request_target`.
- Commits must use a GitHub `noreply` email address; the privacy scan rejects
  other addresses.

## Dependencies

Third-party dependency licenses follow
[ADR-0013](docs/adr/0013-third-party-dependency-licenses.md). This is separate
from the project's own PolyForm Noncommercial license.
Allowed without approval: MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception,
BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, Unlicense, CC0-1.0.
Anything else, including MPL-2.0, needs developer approval; GPL, LGPL, AGPL
and SSPL are not allowed. The enforced list is `.github/deny.toml` and must
stay identical to ADR-0013.

## Language

Code, comments, technical documents, commit messages and pull request
descriptions are in English. Task and review reports to the team are in
Turkish.

## Test data

Use only synthetic test data and controlled disk images created for testing.
Real disk images and real user files are not allowed in tests or in the
repository.
