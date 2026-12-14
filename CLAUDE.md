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

## Accepted project decisions

Recorded in [docs/adr](docs/adr/README.md). Agents must follow them; changing
one needs a new ADR approved by the developers.

- Recovery engine in Rust; GUI in Tauri; Windows first, Linux and macOS later.
- Platform-independent core; OS access only through the platform layer.
- Read-only `SourceReader`; all output only through `OutputSink`.
- Output on a different physical disk; ambiguous disk mappings are refused.
- The running system disk is refused in the MVP.
- Disk image analysis runs as a normal user; least privilege everywhere.
- Only allowlisted, query-type physical disk commands.
- Result states: `Verified`, `RecoveredUnverified`, `Partial`, `Failed`.
  Metadata alone is not a recovery; a checksum match alone is not verification.
- BitLocker and file repair are outside the MVP.
- Offline, no telemetry, no ads, no paid features, no hidden tracking.
- License: PolyForm Noncommercial 1.0.0 (source-available). Support through
  Buy Me a Coffee; no GitHub Sponsors. Never add a support link or account
  details that the developers have not provided.

## Language

- Task result reports, review reports and explanations to the team are written
  in **Turkish**.
- Source code, code comments, technical documents, commit messages and pull
  request descriptions are written in **English**.

## Pull request management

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
   merge. An authorisation covers only the pull requests it names.
10. After a merge, the `develop` branch and the CI results are verified.
11. Failed, skipped or unverifiable checks are never reported as passed.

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
