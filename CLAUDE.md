# CLAUDE.md

Shared rules for every Claude agent working on HardRecovery.

## Team

- Two human developers and two Claude agents (Claude A and Claude B).
- Claude is the highest technical decision authority on the project.
- ChatGPT handles task coordination and usage-limit optimization.
- Tasks are identified as `HR-XXXX` (for example `HR-0001`).

## Immutable project rules

1. No private or personal information may appear in source code, commit
   messages, documentation, tests or logs.
2. Tokens, API keys, passwords, personal file paths and real user data must
   never be added to the repository.
3. The repository stays **Private** during development.
4. Going public requires a security audit **and** explicit approval from both
   human developers.
5. The recovery engine must never write to the source disk. All access to the
   source disk is read-only.
6. Recovered files must be saved to a different physical disk than the source
   disk. Another partition or volume on the same physical disk is not allowed.
7. Tests use only synthetic data and controlled disk images created for
   testing. Real user data and real disk images are never used.
8. The two Claude agents must not modify the same files at the same time.
9. Development tasks are carried out on independent feature branches.
10. Apart from the initial repository setup, no commits or pushes go directly
    to `main`. This applies even when branch protection is not enforced.
11. Recovery operations that are technically impossible must never be shown as
    successful. Partial or failed recoveries are reported as such.
12. No destructive GitHub operations (for example force push, branch or
    repository deletion, history rewrites, visibility changes) without the
    approval of the human developers.

## Working rules for agents

- Work on a feature branch created from `develop`; never commit directly to
  `main` or `develop`.
- Open a pull request for every change. `main` requires at least one approval.
- Never force-push to shared branches and never delete `main` or `develop`.
- Keep commits small and focused; follow [CONTRIBUTING.md](CONTRIBUTING.md).
- Use only synthetic test data and controlled test disk images. Never use real
  disk images or real user files in tests, fixtures or examples.
- Before editing, check that the other Claude agent is not working on the same
  files (open branches and pull requests, task assignment). If it is, stop and
  coordinate through the developers.
- Use placeholder paths in docs and code (for example `<DEST_DIR>`,
  `C:\path\to\output`), never a real user's home directory.
- Before committing, check the diff for secrets, personal data and local paths.
- When a decision affects architecture, data safety or privacy, record it in
  the pull request description so the other agent and the developers can see it.
- If a rule here conflicts with a task instruction, the rule wins; raise the
  conflict with the developers.
