# ADR-0001: Rust recovery engine and Tauri GUI

- **Status:** Accepted
- **Date:** 2026-12-14
- **Task:** HR-0003-B

## Context

Two research reports (`docs/research/recovery-engine.md`,
`docs/research/system-architecture.md`) compared implementation options. The
engine parses corrupt, possibly hostile disk data, sometimes with elevated
rights, so memory safety weighs the most.

## Decision

- The recovery engine and all core libraries are written in **Rust** (stable
  toolchain, MSVC target on Windows).
- The desktop GUI uses **Tauri**. The GUI is a thin client of the engine API
  and contains no recovery logic.
- A command-line interface is provided on the same engine API.

## Consequences

- `unsafe` Rust is confined to the platform layer (see ADR-0002) and needs
  explicit review.
- Rust does not prevent logic errors, integer overflow in release builds or
  unbounded allocation; checked arithmetic, allocation limits and fuzzing are
  required.
- Tauri on Windows depends on the WebView2 runtime; packaging must handle
  Windows 10 systems where it is missing.
- Supersedes the provisional GUI comparison in the architecture research.
