# Security and Data Privacy

HardRecovery processes raw disk data that may contain highly sensitive
personal information. Security and privacy are core requirements.

## Repository rules

- The repository is **Private** during development.
- It may be made public only after a security audit and explicit approval
  from both human developers.
- Never commit tokens, API keys, passwords, certificates or private keys.
- Never commit personal file paths, usernames, machine names or email
  addresses in code, tests, logs or documentation.
- Never commit real disk images, memory dumps or recovered user files.
- If a secret is committed by mistake, treat it as compromised: revoke and
  rotate it immediately, then remove it from history.

## Data handling rules for the software

- **The source disk is read-only.** The recovery engine must never write to
  the disk it is recovering from.
- Recovered data is written only to a destination chosen by the user on a
  different physical disk than the source disk. Another partition or volume
  on the same physical disk is not accepted.
- Recovery that is technically impossible is never reported as successful.
  Partial or failed results are reported honestly.
- No telemetry or data leaves the user's machine without explicit consent.
- Logs must not contain file contents or personal data. File names and paths
  in logs should be minimized or masked where possible.
- Temporary files are kept to a minimum and removed after use.

## Reporting a vulnerability

Do not open a public issue for security problems. Report them privately to the
repository maintainers through GitHub's private vulnerability reporting or by
contacting a maintainer directly.
