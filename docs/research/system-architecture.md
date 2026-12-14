# HardRecovery: System Architecture Proposal

- **Task:** HR-0002-B
- **Author:** Claude B
- **Status:** Proposal for review. None of the decisions here are final.
- **Scope:** Modular system architecture. Programming language and recovery
  techniques are researched separately by Claude A and are not
  repeated here.

## 1. Assumptions

| # | Assumption | Effect if wrong |
|---|------------|-----------------|
| A1 | The core is written in a compiled, memory-safe systems language with good native Windows API access. | Layer boundaries still hold. Only the IPC and plugin mechanics change. |
| A2 | Windows 10 (22H2) and 11, x64 first; ARM64 later. | The PAL gains or loses targets. The core is unaffected. |
| A3 | Raw disk access needs administrator rights on Windows. | If not, the privilege split in §5 becomes simpler. |
| A4 | The first release supports NTFS, FAT32 and exFAT plus signature-based carving. Claude A confirms the list. | Filesystem modules are plugins, so the list can change freely. |
| A5 | The GUI and CLI ship in one release, sharing one engine. | None. |
| A6 | No network features. All processing stays local. | A network feature needs its own privacy review. |

## 2. Architecture overview

The design is layered. Dependencies point downwards only.

```
+---------------------------------------------------------------+
|  Frontends:  GUI (unprivileged)        CLI                    |
+------------------------------^--------------------------------+
                               | Engine API (versioned, IPC or in-process)
+------------------------------v--------------------------------+
|  Application layer: Job manager, Session, Progress, Cancel,   |
|  Policy (safety checks), Reporting                            |
+---------------------------------------------------------------+
|  Core (OS-independent)                                        |
|   Scan & Analysis | Recovery Engine | Repair | Plugin Host    |
|   Filesystem modules (plugins) | Format plugins (carving)     |
+---------------------------------------------------------------+
|  I/O boundary:  SourceReader (read-only)  |  OutputSink (write)|
+---------------------------------------------------------------+
|  Platform Abstraction Layer (PAL): windows | linux | macos    |
+---------------------------------------------------------------+
```

Key properties:

- The **core never calls OS APIs directly**. Everything goes through PAL interfaces.
- **Reading and writing are separate types**, so the core cannot ask the source
  for a write (§5).
- **Frontends are thin.** They only talk to the Engine API, so the GUI
  technology can be replaced without touching the core.

## 3. Modules and responsibilities

| Module | Responsibility | Main interface (conceptual) |
|--------|----------------|-----------------------------|
| **PAL** | Enumerate disks and volumes, open raw devices read-only, resolve physical disk identity, check privileges, write files to the destination. | `DeviceEnumerator`, `RawDeviceOpener`, `DiskTopology`, `PrivilegeInfo`, `FileWriter` |
| **SourceReader** | Read-only block access to a disk, partition or image file. Handles sector alignment, caching and bad-sector retry policy. | `read_at(offset, len) -> bytes / ReadError`, `size()`, `sector_size()` |
| **Partition module** | Parse MBR and GPT and find lost partitions. | `detect(SourceReader) -> [PartitionCandidate]` |
| **Filesystem modules** | Each filesystem parses metadata (for example MFT or FAT tables) and lists live and deleted entries with their extents. | `probe()`, `enumerate(cancel) -> stream<FileEntry>`, `extents(entry)` |
| **Format plugins** | Detect file signatures, estimate file size and validate structure, for carving and confidence scoring. | `signatures()`, `validate(view) -> Confidence`, `estimate_length(view)` |
| **Recovery Engine** | Orchestrates the scan pipeline: partitions, filesystem metadata, carving of unallocated space, deduplication and building candidates. | `scan(source, options, cancel, progress) -> ResultSet` |
| **Repair modules** | Repair recovered copies, per format (for example JPEG header rebuild, ZIP central directory rebuild, Office container fix). | `can_repair(candidate)`, `repair(input_copy) -> RepairResult` |
| **OutputSink** | The only component allowed to write. Validates the destination, writes files plus a manifest, and handles name collisions and free space. | `open(destination) -> Sink / SafetyError`, `write(candidate)` |
| **Application layer** | Jobs, sessions, policy enforcement, progress aggregation, cancellation, and reports. | Engine API (§6) |
| **Frontends** | GUI and CLI. | Engine API clients |

### 3.1 Recovery engine integration

- The engine is a **pipeline of stages** (partition, filesystem, carving,
  validation). Each stage consumes the `SourceReader` and emits candidates into
  a shared `ResultSet`.
- Stages are registered, not hard-coded, so Claude A's chosen techniques plug
  in as stages.
- **Scanning and recovery are separate steps.** A scan produces candidates and
  writes nothing. Recovery copies only the candidates the user selects through
  `OutputSink`.
- **Scan state can be saved** as a session file on the destination disk, so a
  long scan can be resumed after cancellation or a crash.
- **Image-first workflow (recommended for failing disks):** clone the source
  once into an image on another physical disk, then run every later step
  against the image. This reduces stress on the failing disk.

### 3.2 Repair modules

- Repair runs **only on copies that already sit on the destination**, never
  on the source and never in place on the only copy.
- Every repair produces a `RepairResult`: `repaired`, `partially_repaired`,
  `not_repairable` or `failed`, with a human-readable reason.
- The original recovered copy is kept by default. The repaired file is saved
  next to it.

### 3.3 Format plugin system

- **Phase 1:** plugins are compiled in through a static registry. There is no
  dynamic loading and no third-party code, which keeps it simple and safe.
- **Phase 2 (optional):** sandboxed external plugins, for example WebAssembly,
  that receive a read-only byte view and return descriptors only. They get no
  file system, network or OS access.
- Plugins are **pure functions over bytes**. They never perform I/O, so they
  cannot break the read-only rule and are easy to fuzz.
- Each plugin declares a manifest: id, version, extensions, MIME type,
  signatures, capabilities (`detect`, `validate`, `estimate_length`, `repair`)
  and maximum file size.

## 4. Platform Abstraction Layer

| Concern | Windows (first) | Linux (later) | macOS (later) |
|---------|-----------------|---------------|---------------|
| Raw device | `\\.\PhysicalDriveN`, `\\.\X:` opened with `GENERIC_READ` only | `/dev/sdX`, `/dev/nvmeXnY` opened `O_RDONLY` | `/dev/rdiskN` opened `O_RDONLY` |
| Physical disk identity | `IOCTL_STORAGE_GET_DEVICE_NUMBER`, `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` | sysfs `/sys/block/*/slaves`, `holders` | DiskArbitration / IOKit |
| Geometry | `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX` | `BLKGETSIZE64`, `BLKSSZGET` | `DKIOCGETBLOCKCOUNT/SIZE` |
| Privilege | Token elevation check | root / `CAP_SYS_RAWIO` | root plus Full Disk Access |

The PAL exposes **capabilities rather than OS names**, so the core only asks
questions like "can I open raw devices?".

## 5. Safety architecture

### 5.1 The source disk is never written (Rule 5)

Several independent layers each prevent a write on their own:

1. **Type-level:** `SourceReader` has no write method. The PAL's raw-device
   opener only returns read-only handles: `GENERIC_READ` on Windows,
   `O_RDONLY` on POSIX. No code path can get a writable handle to a source.
2. **Single writer:** only `OutputSink` can create or modify files. A CI check
   fails the build if write-capable OS calls appear outside the PAL
   `FileWriter` and `OutputSink`.
3. **No mounting or repairing of the source:** the software never runs chkdsk
   or fsck, never mounts the source read-write, and never "fixes" source
   metadata.
4. **Verification in tests:** integration tests hash every synthetic source
   image before and after each scan and recovery. Any change fails the test.
   A fault-injecting test device fails the test on any write attempt.
5. **Process split on Windows:** only a small engine process runs elevated,
   because raw reads need admin. The GUI runs unprivileged and talks to the
   engine over local IPC. This limits the impact of a UI bug.

Note: Windows itself may write to a mounted source volume, for example
indexing, the recycle bin, or the user's own activity. The UI must warn users
to stop using the source disk, and to prefer imaging it first.

### 5.2 Recovered files go to a different physical disk (Rule 6)

`OutputSink.open(destination)` runs the **destination policy** and refuses to
open on any failure:

1. Resolve the destination to its final real path: follow symlinks,
   junctions, mount points and `subst` drives.
2. Map the destination volume to its **set of physical disks**. Volumes can
   span several disks (dynamic disks, Storage Spaces, RAID).
3. Map the source to its set of physical disks. If the source is an image
   file, use the physical disks of the volume holding the image.
4. **Refuse if the two sets overlap at all.**
5. **Refuse if the topology cannot be determined.** Example cases are a VHD
   mounted from a file on the source disk, or unknown virtual storage. The rule
   is: if in doubt, refuse.
6. Network destinations are allowed only when the server cannot be the source
   machine's own disk. Phase 1 recommendation: block network destinations.
7. **Check again right before each write batch**, because drives can be
   unplugged or re-lettered during a job.

Overrides: none in the GUI. An expert CLI flag must not exist for this rule,
because it is an immutable project rule.

### 5.3 Honest results (Rule 11)

Every recovered item carries a **result state**:

| State | Meaning |
|-------|---------|
| `verified` | The structure was validated by a format plugin (or a checksum matched). |
| `recovered_unverified` | The data was copied, but its integrity cannot be confirmed. |
| `partial` | Some extents are missing or overwritten. |
| `failed` | The file could not be recovered. |

The UI and reports never show `success` for anything other than `verified`.
Overwritten or unrecoverable files are listed as such and are never presented
as recoverable.

## 6. Engine API, progress and cancellation

- The API is **job-based**: `create_job`, `start`, `pause`, `resume`, `cancel`,
  `get_status`, `subscribe_events`.
- **Transport:** in-process for the CLI. For the GUI, local IPC to the elevated
  engine: a named pipe on Windows with an ACL restricted to the current user,
  or a Unix socket later. Messages are versioned, schema-defined and
  serialised, for example as JSON or a binary schema. The final choice
  depends on the language.
- **Progress events:** phase, bytes processed, total bytes, items found,
  current throughput and ETA. They are throttled (for example at most 10 per
  second) and must never include file contents. Paths are included only in
  user-facing events and never in logs (Rule 1).
- **Cancellation:** cooperative. A cancellation token is checked between read
  blocks and plugin calls. Cancel completes within a defined bound (target
  under 1 second) and leaves a resumable session file. Writes in progress are
  finished or removed atomically: the sink writes to a temporary name and
  then renames.

## 7. Error handling

| Class | Example | Behaviour |
|-------|---------|-----------|
| `SourceReadError` | Bad sector, I/O timeout | Retry with a limit, record the bad range, continue, and mark affected items `partial`. |
| `StructureError` | Corrupt MFT record | Skip and record it, then fall back to carving. |
| `DestinationError` | Disk full, destination removed | Pause the job and ask the user. Never fall back to another destination automatically. |
| `SafetyViolation` | Destination on the source disk, attempted source write | Abort the job immediately, never retry, and show a clear message. |
| `Cancelled` | The user cancelled | Clean stop with a resumable state. |
| `Internal` | Bug | Abort the job, save a diagnostic report with no user data, and keep the source untouched. |

Additional rules:

- Errors carry a stable code plus a message, so frontends can localise them.
- **Logs:** structured and local only. By default they hold no file names,
  paths or content. Optional verbose logs mask paths.

## 8. GUI and CLI

### 8.1 Recommendation: Tauri (provisional)

| Option | Pros | Cons |
|--------|------|------|
| **Tauri** | Small binaries, uses the WebView2 shipped with Windows 11, a strong permission model for UI-to-backend calls, and cross-platform. | The web UI needs a JS/TS stack. Best fit if the core is Rust; with another language it becomes a sidecar process. WebView2 must be present on Windows 10. |
| Qt (C++/PySide) | Mature, native look, cross-platform. | Licensing (LGPL or commercial), heavier toolchain. |
| WinUI 3 / .NET MAUI / Avalonia | Good Windows integration (Avalonia is cross-platform). | Ties the UI to .NET, and MAUI's Linux support is weak. |
| Electron | Very mature. | Large footprint (bundled Chromium) and a larger attack surface. |
| Slint / egui | Native and light. | Less mature for complex data-heavy UIs. |

Tauri is recommended for the GUI **if the language decision allows it**. The
thin-frontend design (§2) keeps the decision reversible. Final choice after
Claude A's language report.

### 8.2 CLI

- The CLI is a **first-class frontend** on the same Engine API.
- It needs `--json` output for automation, exit codes that map to the error
  classes, and no interactive prompts when `--yes` is given. The destination
  policy still applies.

### 8.3 Portable mode

Installing software onto the disk you want to recover from can overwrite
deleted data. Ship a **portable build** that runs from a USB stick, and warn
in the installer.

## 9. Test infrastructure with synthetic disk images (Rule 7)

- **Generated, not committed:** test images are built at test time by
  generator scripts in `tests/fixtures-gen/`. `.gitignore` already blocks
  image files.
- **Scenario manifests**, as text in the repo, describe each image: the
  filesystem, the synthetic files created (random or patterned content, no
  real data), which files are deleted, fragmented or partially overwritten,
  and the expected outcome with hashes and the expected result state.
- **Test levels:**
  - Unit tests: parsers and plugins on byte buffers.
  - Property-based tests and fuzzing: all parsers and plugins.
  - Integration tests: the full pipeline on generated images.
  - Safety tests: source hash unchanged; destination policy refusals using a
    mocked disk topology, including the edge cases in §5.2.
  - Fault injection: a virtual device that simulates bad sectors, timeouts and
    disappearing destinations.
- **Real-device path:** on Windows CI, mount generated VHDX files as virtual
  disks to exercise the real `\\.\PhysicalDriveN` code path. GitHub Windows
  runners run as admin.
- **Regression corpus:** a scenario that once found a bug becomes a permanent
  manifest.

## 10. CI/CD and Windows distribution

**CI (GitHub Actions)**

1. Lint and format.
2. Build on `windows-latest`; Linux build as a portability check.
3. Unit tests.
4. Integration and safety tests with generated images.
5. Secret scan, for example gitleaks.
6. Privacy scan for emails, user-home paths and machine names in code, docs
   and logs (Rules 1 and 2).
7. Dependency licence and vulnerability scan.
8. The "no write APIs outside OutputSink" check (§5.1).

**Release**

- Tagged from `main` through a PR from `develop` only.
- Artifacts:
  - A signed MSI or MSIX installer.
  - A signed portable ZIP.
  - An SBOM and checksums.
- **Code signing** with an OV/EV certificate or a cloud signing service.
  Signing keys live only in GitHub encrypted secrets or the signing service,
  never in the repo.
- The application manifest requests elevation only for the engine binary.
  The GUI runs as the normal user.

**Constraint:** private repos on the GitHub Free plan have limited Actions
minutes, and Windows runners count double. Keep heavy integration tests on
`develop` and on PRs into `main`, with light checks on feature branches.

## 11. Proposed repository layout

Folder names avoid patterns ignored by `.gitignore` (`bin/`, `build/`, `out/`,
`output/`, `images/`, `logs/`, `dist/`, `target/`, `tmp/`). The language
toolchain may add a workspace manifest at the root.

```
HardRecovery/
├── docs/
│   ├── architecture/        # accepted architecture docs
│   ├── adr/                 # architecture decision records
│   └── research/            # proposals like this one
├── core/
│   ├── engine/              # pipeline, ResultSet, sessions
│   ├── source/              # SourceReader (read-only)
│   ├── sink/                # OutputSink + destination policy
│   ├── partition/
│   ├── filesystems/         # ntfs/, fat/, exfat/ ...
│   ├── formats/             # format plugins (static registry)
│   ├── repair/
│   └── api/                 # Engine API types, errors, events
├── pal/
│   ├── common/              # PAL interfaces
│   ├── windows/
│   ├── linux/               # later
│   └── macos/               # later
├── apps/
│   ├── engine-service/      # elevated engine process (IPC server)
│   ├── cli/
│   └── gui/                 # e.g. Tauri shell + web UI
├── tests/
│   ├── fixtures-gen/        # synthetic image generators
│   ├── scenarios/           # scenario manifests (text)
│   ├── integration/
│   └── safety/
├── tools/                   # dev scripts, CI checks
├── packaging/
│   └── windows/             # installer, manifests
└── .github/
    └── workflows/
```

## 12. Major risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| An undetected write path to the source | Permanent data loss for the user | The layered controls in §5.1, CI write-API check, hash-based safety tests |
| Wrong physical-disk detection (Storage Spaces, RAID, VHD-on-source, USB bridges) | A destination on the source disk overwrites deleted data | Refuse when unsure, a broad topology test matrix, re-checks at write time |
| Windows writes to the mounted source volume | Lower recovery rate | Warnings, an image-first workflow, guidance to take the disk offline |
| Elevated engine with an IPC attack surface | Privilege escalation | A user-restricted pipe ACL, a minimal command set, input validation |
| Parser bugs on hostile or corrupt data | Crashes or memory issues | A memory-safe language (A1), fuzzing, per-stage isolation |
| Showing wrong "success" | Breaks user trust, violates Rule 11 | Result states (§5.3), `verified` only through validation |
| GUI choice locked to the language | Rework | Thin frontend over a versioned Engine API |
| CI minute limits on the Free plan | Slow feedback | Tiered pipelines, local test scripts |
| No code-signing certificate | SmartScreen warnings, low trust | Plan the certificate before the first public release |

## 13. Open decisions for the team

1. Core language: Claude A's research, then confirmed by the developers.
2. GUI technology: Tauri is recommended, conditional on decision 1.
3. IPC transport and serialisation format.
4. Whether the first release includes the elevated-engine/unprivileged-GUI
   split, or a single elevated process.
5. Whether network destinations are allowed in a later phase.
6. Whether Phase 2 includes external (sandboxed) plugins.
7. Installer format: MSI or MSIX.

Each accepted decision is to be recorded as an ADR in `docs/adr/`.
