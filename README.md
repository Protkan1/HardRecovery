# HardRecovery

Advanced disk data recovery and file repair software.

HardRecovery is **source-available, not open source**. It is licensed under the
PolyForm Noncommercial License 1.0.0 (see [License](#license)).

## Purpose

HardRecovery aims to recover files that have been deleted, corrupted or are
otherwise technically recoverable from storage devices. File repair is planned
after the first release (MVP).

- **First target platform:** Windows
- **Planned platforms:** Linux and macOS

## Principles

- **Read-only on the source disk.** The software never writes to the disk being
  recovered from.
- **Output on a different physical disk.** Recovered files are written only to
  a destination on another physical disk. If that cannot be proven, the
  operation is refused.
- **Honest results.** Every file is reported as `Verified`,
  `RecoveredUnverified`, `Partial` or `Failed`, with reasons and missing
  ranges. Finding a file's metadata is not a successful recovery, and a
  checksum match alone is not verification.
- **Private and offline.** No internet connection is required. There is no
  telemetry, advertising or hidden tracking.
- **Free and unlimited recovery.** No paid features and no subscriptions.

## Accepted decisions

| Area | Decision |
|------|----------|
| Recovery engine | Rust |
| GUI | Tauri, plus a command-line interface |
| Architecture | Platform-independent core with a platform abstraction layer |
| License | PolyForm Noncommercial 1.0.0 (source-available) |
| Distribution | Free and unlimited; no ads, paid features, subscriptions or telemetry |
| Support | Voluntary support through Buy Me a Coffee (account not created yet). GitHub Sponsors is not used. |
| Visibility | Public repository during development; no release yet |

Details and reasons are in the [Architecture Decision Records](docs/adr/README.md).

## Current status

The project is in **early development**. There is no usable recovery software
yet and no release. No security audit has been done yet; the audit of the public
repository is required now, further audits before the first official release
([ADR-0014](docs/adr/0014-public-repository.md)).

- [x] Repository and governance documents
- [x] Language and architecture research
- [x] Core architecture decisions (ADRs)
- [x] CI pipeline definition
- [x] Rust workspace and read-only core foundation
- [ ] Exposure audit of the public repository
- [ ] Release audit and approval of the first official release
- [ ] Recovery engine prototype (MVP)
- [ ] GUI

Open questions and unverified statements are tracked in
[open review items](docs/architecture/open-review-items.md).

## Documentation

- [CONTRIBUTING.md](CONTRIBUTING.md): branch, commit and pull request rules
- [SECURITY.md](SECURITY.md): security and data privacy rules
- [CLAUDE.md](CLAUDE.md): rules for Claude agents working on this project
- [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md): compact shared project context
- [docs/adr](docs/adr/README.md): architecture decision records
- [GitHub security plan](docs/architecture/github-security-plan.md): planned
  repository protection
- [docs/research](docs/research): research reports

## License

HardRecovery is licensed under the **PolyForm Noncommercial License 1.0.0**
(SPDX: `PolyForm-Noncommercial-1.0.0`). The full text is in [LICENSE](LICENSE)
and is authoritative; this summary is not legal advice.

- **Allowed:** any noncommercial purpose, including personal use (study,
  research, hobby, private use) and use by charitable organisations,
  educational institutions, public research, public safety or health and
  environmental protection organisations, and government institutions.
  Copies and changes may be shared for permitted purposes, together with the
  license terms and any `Required Notice:` lines.
- **Not allowed without a separate license from the licensor:** use for a
  commercial purpose, for example by a company in its business or for a paid
  recovery service.

The licensor and copyright notice have **not been finalised yet**. This is a
priority open item (L-01 in the
[open review items](docs/architecture/open-review-items.md)).

## Support

Voluntary support through Buy Me a Coffee is planned. There is no support link
yet, because the account has not been created.
