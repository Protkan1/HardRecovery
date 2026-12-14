# HardRecovery

Advanced disk data recovery and file repair software.

## Purpose

HardRecovery aims to recover files that have been deleted, corrupted or are
otherwise technically recoverable from storage devices, and to repair damaged
files where possible.

- **First target platform:** Windows
- **Planned platforms:** Linux and macOS

## Core principle

The recovery engine works **read-only** on the source disk. It never writes to
the disk being recovered from. Recovered data is always written to a
destination on a different physical disk, chosen by the user.

## Current status

The project is in its **initial setup phase**.

- [x] Repository and governance documents
- [ ] Programming language and toolchain selection
- [ ] Architecture design
- [ ] Recovery engine prototype

No source code exists yet. The implementation language has not been decided.

## Documentation

- [CONTRIBUTING.md](CONTRIBUTING.md): branch, commit and pull request rules
- [SECURITY.md](SECURITY.md): security and data privacy rules
- [CLAUDE.md](CLAUDE.md): rules for Claude agents working on this project

## License

No license has been chosen yet. All rights reserved until a license is added.
