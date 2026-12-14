# Contributing to HardRecovery

## Branches

| Branch      | Purpose                                              |
|-------------|------------------------------------------------------|
| `main`      | Stable, release-ready code. Protected.               |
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

## Test data

Use only synthetic test data and controlled disk images created for testing.
Real disk images and real user files are not allowed in tests or in the
repository.
