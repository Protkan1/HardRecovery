# Plan: Synchronise `main` with `develop`

- **Status:** Plan only. No pull request has been opened and no approval has
  been given.
- **Date:** 2026-12-22
- **Task:** HR-TEAM-EXPANSION-FIX

## Why

`main` is the default branch, so it is what visitors see first. It still
contains only the initial documents: it says the repository is private and the
team has two developers and two agents, and it has no `LICENSE`, ADRs, CI or
Rust workspace.

## This is not a release

The synchronisation updates outdated information. It is **not an official
product release**:

- no version number, tag, GitHub release, binary or announcement;
- `README.md` keeps stating that there is no usable software and no release;
- it does not satisfy or replace the conditions for a first release: the
  audits (S-01, S-07, S-08), the licensor decision (L-01) and explicit approval
  from all human developers (immutable rule 4).

## Conditions before opening the pull request

1. Pull requests #7 and #8 are reviewed, approved by the human developers and
   merged into `develop`.
2. All CI jobs ran and passed on the resulting `develop` commit.
3. The documents on `develop` describe the current state correctly.
4. The exposure audit (S-01) is completed, with no open Critical or High
   finding.
5. The developers have assigned the synchronisation as its own task.

## Steps

1. Create a branch, for example `docs/hr-main-sync`, from the exact verified
   `develop` commit, without any further change. A separate branch keeps the
   reviewed SHA fixed while work on `develop` continues.
2. Open a pull request into `main` titled
   `docs: synchronise main with develop (not a release)`. The description
   names the `develop` SHA, its tree hash and this plan.
3. Claude A and Claude C review it as a critical change, because it brings the
   immutable rules, ADRs, `LICENSE` and CI to `main`. If Claude C has left, the
   rules for missing reviewers in ADR-0015 apply.
4. All human developers approve the exact SHA personally (ADR-0015). Approvals
   for pull requests #7 and #8 do not count for this one.
5. The developers authorise Claude B to merge this pull request at this SHA.
   Claude B merges with a merge commit, never with a direct push.
6. Verify that the tree of `main` equals the tree of the approved `develop`
   commit, that all CI jobs ran and passed on `main`, and that no tag or
   release was created.

`main` is an ancestor of `develop` (checked on 2026-12-22), so no conflicts are
expected. If `main` changes before the merge, stop and check again.

## If something is wrong

Stop and report. A correction goes through a new reviewed pull request, for
example a revert. No force push and no history rewriting.

## Afterwards

After the first synchronisation, `main` contains a merge commit that `develop`
does not have. For a later one, merge `main` into the synchronisation branch
first, so that CI runs on the combined state.

Repeat this only when the developers ask for it. Real releases follow the
conditions in [ADR-0014](../adr/0014-public-repository.md).
