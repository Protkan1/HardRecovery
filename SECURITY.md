# Security and Data Privacy

HardRecovery processes raw disk data that may contain highly sensitive
personal information. Security and privacy are core requirements.

## Repository rules

- The repository is **Public** by decision of the developers
  ([ADR-0014](docs/adr/0014-public-repository.md)). Everything pushed or posted
  is public at once and must be treated as impossible to take back, even if it
  is deleted later.
- **No security audit has been done.** The audit of the repository history, pull
  request texts, CI logs and access is required now. Code for physical disk
  access and output writing is audited before it enters `develop`, and the whole
  product before the first official release, which also needs approval from all
  human developers.
- Never commit tokens, API keys, passwords, certificates or private keys.
- Never commit personal file paths, usernames, machine names or email
  addresses in code, tests, logs or documentation.
- Never commit real disk images, memory dumps or recovered user files.
- If a secret is committed by mistake, treat it as compromised: revoke and
  rotate it immediately. Removing it from history needs developer approval
  (immutable rule 12) and does not undo the exposure.

## Data handling rules for the software

- **The source disk is read-only.** The recovery engine must never write to
  the disk it is recovering from.
- Recovered data is written only to a destination chosen by the user on a
  different physical disk than the source disk. Another partition or volume
  on the same physical disk is not accepted.
- Recovery that is technically impossible is never reported as successful.
  Partial or failed results are reported honestly.
- The software works fully offline and never requires an internet connection.
- No telemetry, analytics, crash upload, advertising or hidden tracking. No
  network access happens without an explicit user action.
- Logs must not contain file contents or personal data. File names and paths
  in logs should be minimized or masked where possible.
- Temporary files are kept to a minimum, removed after use, and never written
  to the source disk.
- The running system disk is refused as a source in the MVP.
- Least privilege: disk image analysis runs as a normal user; elevation is
  used only for physical disk access, by the smallest possible component.
- Only an allowlist of query-type commands may be sent to a physical disk.
- Recovered files are never executed, and their names are sanitised so they
  cannot be written outside the chosen destination.

See the [architecture decision records](docs/adr/README.md) for details.

## Automated checks

- Every pull request runs a secret scan (gitleaks, findings redacted) and a
  personal data scan of file contents (including UTF-16), file names, commit
  messages and commit metadata for every commit, including content deleted by
  later commits. Findings show only the rule and location, never the value.
- The personal data scan fails closed on errors. It is a heuristic: it cannot
  guarantee that all personal data is found, so human review remains
  required.
- GitHub secret scanning and push protection are enabled. Push protection
  is never bypassed. If it reports a false positive, the content is changed or
  the work stops until the developers have looked at it.
- Rust dependencies are checked with `cargo-deny` for security advisories,
  licenses and sources.
- CI workflows run with read-only permissions, pin third-party actions to a
  commit SHA, verify downloaded tools against pinned SHA-256 checksums, and
  do not give pull request code access to secrets.

## Reporting a vulnerability

Do not publish details of a security problem in an issue, pull request or
comment.

Use GitHub's private vulnerability reporting: **Security > Report a
vulnerability** in this repository. Only the maintainers can see the report. If
that does not work, open an issue that only says you want to report a security
problem, without any details, and a maintainer will arrange a private channel.

There is no release yet, so no version is supported with security updates.
