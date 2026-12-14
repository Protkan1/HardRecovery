# Recovery Engine: Technical Requirements Research

- **Task:** HR-0002-A
- **Status:** Proposal. Nothing here is final until the human developers accept it.
- **Scope:** Engine requirements, language recommendation, MVP scope. System
  architecture (modules, processes, UI, IPC) is a separate task and is not
  decided here.
- **Method:** Desk research only. No code was written, no dependency was
  installed and no disk was accessed. Statements marked **[V]** rest on domain
  knowledge rather than a checked source and must be verified against synthetic
  images before code depends on them.

## 1. Summary

| Question | Recommendation |
|---|---|
| Language | **Rust** (stable, MSVC target) for the engine |
| First input | Raw disk images, then read-only physical disks on Windows |
| First file systems | NTFS, then exFAT and FAT32 |
| First carving | Contiguous files only, with per-format validation |
| Deferred | Fragmented carving, file repair, Linux/macOS disk access |
| Dependencies | Permissive licenses only (MIT, Apache-2.0, BSD and similar) |
| Hard limits | Overwritten data, and trimmed SSD data, are not recoverable |

## 2. Language comparison

The engine parses corrupted, possibly hostile binary data while running with
administrator rights. Memory safety therefore weighs the most.

| Criterion | Rust | C++ | C# (.NET) |
|---|---|---|---|
| Memory safety | Enforced outside `unsafe` | Manual; relies on discipline and tooling | Enforced outside `unsafe` and P/Invoke |
| Data-race safety | Checked at compile time | Not checked | Not checked |
| Throughput | Native, no GC | Native, no GC | Good; GC and buffer pinning need care |
| Memory control | Precise | Precise | Less predictable; pooled or native buffers needed |
| Win32 disk APIs | Microsoft-maintained `windows` / `windows-sys` crates | Direct, best documented | P/Invoke, hand-written or generated |
| Untrusted parsing | Strong: checked slices, easy fuzzing | Highest risk | Safe, but bounds and allocation limits still needed |
| Linux/macOS path | Good | Good, more build work | Good runtime; disk access still native per OS |
| Existing libraries | Growing; few for *deleted* data | Richest (TSK, libyal) | DiscUtils (MIT) |
| Distribution | Single native binary | Native binary, possible runtime | Runtime, self-contained or AOT build |
| Main cost | Learning curve, smaller hiring pool | Security and maintenance burden | Weaker low-level control |

**Recommendation: Rust.**

1. It removes most memory-corruption bugs from the component most exposed to
   malformed input, without a garbage collector.
2. The type system can support the read-only rule: the source type can simply
   offer no write operation, and `unsafe` code can be confined to a small,
   reviewable platform layer.
3. Scanning is limited mainly by the disk. Rust matches C++ closely enough that
   C++ performance does not justify its risk.
4. Cargo gives reproducible builds, license checks and fuzzing with little setup.

Rust does not prevent logic errors, arithmetic mistakes (release builds wrap on
overflow by default) or memory exhaustion from a forged length field. Those need
checked arithmetic, allocation limits and fuzzing.

**Runner-up:** C#, if team familiarity outweighs low-level control. It also
remains a valid option for a desktop UI, which is an architecture decision.
**C++** is recommended only if an existing C/C++ library becomes essential.

## 3. Read-only physical disk access on Windows

### Requirements

- **Open mode:** `CreateFileW` on `\\.\PhysicalDriveN` with `GENERIC_READ`,
  `OPEN_EXISTING` and `FILE_SHARE_READ | FILE_SHARE_WRITE`. The share flag only
  tolerates existing writers; it gives our handle no write access.
- **Privileges:** Administrator rights are required for direct disk access [1].
  Image-file recovery must work without elevation.
- **Alignment:** With `FILE_FLAG_NO_BUFFERING`, offsets and sizes must be
  multiples of the sector size and buffers should be aligned to the physical
  sector size [2]. Support 512n, 512e and 4Kn disks; never hard-code 512.
- **Control codes:** Only an explicit allowlist of query-type IOCTLs (size,
  geometry, partition layout, device properties, volume extents). No dismount,
  lock, format, TRIM, partition or pass-through commands. ATA/SCSI pass-through,
  including SMART, normally needs a read-write handle **[V]** and is excluded.
- **Volume handles:** `\\.\X:` is useful for unlocked BitLocker volumes, where
  the physical disk only yields ciphertext. It requires separate review.
- **Device loss:** Removal, I/O errors and timeouts are normal results, not crashes.

### What "read-only" does not cover

A read-only handle stops *HardRecovery* from writing. It does not stop Windows,
other programs or the SSD controller. Consequences:

- **The system disk is a special case.** Windows constantly writes to it, and
  page file, logs or temporary files can destroy deleted data. Running
  HardRecovery from the source disk can itself violate the project rule.
  Proposal: the MVP refuses a source disk that holds the running system, the
  executable, or the log and temporary directories.
- Connecting a disk may cause Windows to mount and modify it. A hardware write
  blocker is the strongest protection, but some may not block TRIM [3].
- For a failing or valuable disk, the advised workflow is: image once to another
  physical disk, then work only on the image.

### Destination check

Drive letters are not enough. Map source and destination to physical disk numbers
(`IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` [4]) and compare every extent. Spanned
volumes, Storage Spaces, mounted VHDs, mount points and network paths can hide
the real disk. If the mapping cannot be proven, **refuse** to write. Re-check
before writing starts, because disk numbers can change after reconnection. When
the source is an image file, the physical disk the image was taken from may be
unknown; the tool must say so.

## 4. File systems and deleted files

| | NTFS | exFAT | FAT32 |
|---|---|---|---|
| Evidence after deletion | FILE record often remains until reused, marked not in use **[V]** | Entry set remains with `InUse` = 0 [5] | Entry remains, first name byte becomes `0xE5` **[V]** |
| Location data | Data runs often survive in the record | First cluster and length; `NoFatChain` = 1 proves a contiguous allocation [5] | First cluster and size; FAT chain cleared **[V]** |
| Fragmented deleted file | Often recoverable from data runs | Usually not provable if a FAT chain was used | Usually not provable |
| Names and folders | Good | Good | First character of the short name is lost; long name may survive |
| Expected result | Best | Good when contiguous | Contiguous guess only |

**NTFS needs:** boot sector and backup, `$MFT`/`$MFTMirr`, update-sequence
fixups, resident and non-resident data, data runs, sparse data, attribute lists,
alternate streams, `$Bitmap`, orphan handling, and raw search for `FILE` records
when the MFT is damaged. LZNT1-compressed files can follow the first release.

**FAT32/exFAT needs:** boot sector and backup, FAT copies, directory entry sets,
long names, checksums (exFAT) and contiguous-run assumptions labelled as such.
On FAT32, Windows may also clear the high 16 bits of the first cluster **[V]**,
so start positions above cluster 65,535 may need candidate search.

**Detect and report, do not attempt:** BitLocker without an unlocked volume, EFS,
ReFS, deduplicated data and WOF-compressed system files.

**Rule for every file system:** a surviving record does not prove that the
content survives. Check whether the clusters were reallocated, then validate the
content. Allocation checks are only evidence: a cluster that is free now may have
been reused and freed again.

## 5. RAW scan and carving

1. Scan unallocated space first; scan the whole source when no usable file
   system exists.
2. Find signatures with a multi-pattern search. Use overlapping chunks so that a
   signature crossing a chunk boundary is found.
3. Determine the end by **parsing the format**, not only by searching for a
   footer. Enforce a maximum size per type.
4. Validate structure and, where the format allows it, checksums or decoding.
5. Remove duplicates already found through file system metadata.

Carving normally loses names, folders and timestamps. Plain text and formats
without clear structure produce many false positives and are poor MVP targets.

Suggested first formats: **JPEG, PNG, PDF, ZIP (including DOCX/XLSX/PPTX)**. MP4
is valuable but more often fragmented and index-dependent, so it comes next.

## 6. Fragmented files

A study of more than 300 second-hand drives found about 6% of files fragmented:
roughly 3% on FAT and 12% on NTFS. Types that users care about (AVI, DOC, JPEG,
PST) were worse than average [6]. The data dates from 1998-2006, so it shows the
pattern rather than current rates.

| Situation | Feasibility |
|---|---|
| File system metadata gives all fragments | Good; not a carving problem |
| Two fragments, in order, strong validator | Feasible: bifragment gap carving [6] |
| Many fragments or out of order | Research level, format-specific, expensive |
| No internal structure | Not realistic |

Search cost grows quickly with the number of fragments and gap size, so every
attempt needs time and distance limits. Proposal: metadata-based reassembly in
the MVP, two-fragment carving later for JPEG, PNG and ZIP, anything beyond that
only as research.

## 7. Repair of damaged files

Repair can rebuild structure; it **cannot recreate missing content**.

| Type | Realistic repair | Limit |
|---|---|---|
| ZIP/OOXML | Rebuild central directory from local headers, extract intact entries | A damaged compressed stream is usually lost from the damage onward |
| JPEG | Rebuild headers, resume at restart markers if present | Missing image areas stay missing |
| PNG | Fix chunk structure and CRCs | Data after the damaged part of the stream is mostly lost |
| PDF | Rebuild the cross-reference table | Lost objects stay lost |
| MP4/MOV | Rebuild the index, usually with a reference file from the same device | Codec parameters may be unavailable |

Repair always works on a **recovered copy**, writes a new file, keeps the
original and records what changed. Correcting a checksum can hide damage, so such
output is reported as repaired, never as intact. Repair is proposed after the MVP.

## 8. Physical limits

| Case | Expectation |
|---|---|
| HDD, deleted, not overwritten | Good chance |
| HDD, overwritten | **Not recoverable** by software, even after one overwrite |
| HDD, bad sectors | Partial; hardware failure needs a specialist lab |
| SSD, TRIM processed | **Practically not recoverable.** Drives with deterministic TRIM return fixed data, typically zeros, immediately, even if the NAND is not yet erased [3] |
| SSD, TRIM not issued or blocked | Possible, for example some USB adapters or RAID setups |
| USB sticks, SD cards | Often better than SSDs, but device-dependent |
| Quick format | Partly recoverable on HDD; on SSD the format may trim the volume |
| Full format | Windows Vista and later overwrite the volume **[V]**; not recoverable |

- `DEVICE_TRIM_DESCRIPTOR.TrimEnabled` [7] is only an indicator. It does not
  prove what happened to a given file. Do not equate "HDD" with "no TRIM" either:
  some SMR hard disks support it **[V]**.
- Long zero-filled ranges where data is expected are a strong sign of TRIM or
  wiping. An all-zero result must never be reported as a recovered file unless
  zeros are proven to be the valid content.

### Result states

The engine should assign one state per file, with a reason:

| State | Meaning |
|---|---|
| Verified | All data read and strong format validation or checksum passed |
| Probable | Complete by metadata, but the content could not be verified |
| Partial | Known missing, unreadable or damaged ranges |
| Failed | No usable content; metadata only |

Even "Verified" means internally consistent, not identical to the original.
Unreadable ranges are recorded in the report and never silently replaced.

## 9. Performance and memory on large disks

- **Time:** a full pass over 4 TB at 150 MB/s takes about 7.4 hours. Progress,
  cancellation and resume are requirements, not extras.
- **Read once:** one sequential reader should feed signature search and metadata
  search together. Parallel reads slow HDDs down; SSDs benefit from queue depth.
- **Bounded memory:** use a fixed pool of reusable aligned buffers (start around
  1-4 MiB, tune by measurement) with back-pressure. Memory must not grow with disk
  size.
- **Metadata is large:** one million 1 KiB MFT records take about 1 GB, and the
  NTFS bitmap of a 16 TiB volume with 4 KiB clusters takes 512 MiB. Stream or
  page both. Keep compact candidate records and spill results to the destination
  disk, never to the source.
- **Bad sectors:** skip ahead on error, return later with smaller reads and limit
  retries, so that a failing disk is not stressed.
- **No memory mapping** for source disks: I/O errors would surface as exceptions
  rather than results. For images, plain reads are also preferred.
- **Offsets:** 64-bit with checked arithmetic everywhere.

Initial targets, to be confirmed by benchmark: under 512 MiB of memory for any
source size, and at least 80% of the raw sequential read speed on HDDs.

## 10. Dependencies and licenses

The project has no license yet. Permissive dependencies keep every option open,
including a closed-source product. Versions and licenses were read from crates.io
on 2026-12-14; transitive dependencies were **not** audited.

| Crate | License | Use | Verdict |
|---|---|---|---|
| `windows-sys` 0.101 / `windows` 0.101 | MIT OR Apache-2.0 | Win32 bindings | Recommended |
| `aho-corasick` 1.1, `memchr` 2.8 | Unlicense OR MIT | Signature search | Recommended |
| `zerocopy` 0.8 | BSD-2-Clause OR Apache-2.0 OR MIT | On-disk structures | Recommended |
| `crossbeam-channel` 0.5 | MIT OR Apache-2.0 | Bounded pipelines | Recommended |
| `thiserror` 2.0 | MIT OR Apache-2.0 | Error types | Recommended |
| `sha2` 0.11 or `blake3` 1.8 | Permissive options | Image and output hashes | Choose one |
| `proptest`, `cargo-fuzz`, `cargo-deny` | MIT OR Apache-2.0 | Tests, fuzzing, license gate | Recommended (development only) |
| `gpt` 4.1, `mbrman` 0.7 | MIT / MIT OR Apache-2.0 | Partition tables | Evaluate: both formats are small, and tolerance for damage matters |
| `ntfs` 0.4 | MIT OR Apache-2.0 | NTFS reading | Comparison in tests; no compression support, last release 2023 |
| `mft` 0.11 | MIT/Apache-2.0 | MFT parsing | Evaluate as a test comparison |
| `fatfs` 0.3, `exfat` 0.1 | MIT | FAT/exFAT | Not for the engine; old releases, and `fatfs` includes write support |

Existing parsers mostly target healthy volumes. Recovery needs damaged and
deleted structures, so **own parsers for NTFS, FAT32 and exFAT are recommended**.

| Project | License | Consequence |
|---|---|---|
| TestDisk/PhotoRec | GPL-2.0 (or later) | Do not link, copy or port code unless the project adopts a compatible license |
| libfsntfs (libyal) | LGPL-3.0 (or later) | Linking brings relinking and notice duties; avoid in the MVP |
| The Sleuth Kit | Mixed: IBM Public License, CPL, GPL, MIT, BSD | Avoid linking; possible external comparison tool |

GPL tools may be run separately to compare results on synthetic images. Their
source must not be translated into HardRecovery code.

**exFAT:** Microsoft published the specification, but still runs a patent
licensing program [8]. This needs legal review before commercial distribution.

**License gate:** `cargo-deny` in CI with an allowlist (MIT, Apache-2.0,
BSD-2/3-Clause, ISC, Zlib, Unicode-3.0, Unlicense, CC0-1.0). MPL-2.0 and anything
else need developer approval. This is not legal advice.

## 11. Recommended MVP

The goal is to prove safe, honest recovery on a narrow scope.

**In scope, in this order**

1. Read-only source reader for raw image files; MBR and GPT.
2. NTFS listing and recovery of deleted files, including fragmented files whose
   data runs survive.
3. exFAT and FAT32 deleted file recovery, contiguous when no chain is available.
4. Contiguous carving for JPEG, PNG, PDF and ZIP/OOXML with validation.
5. Read-only physical disk access on Windows with the checks from section 3.
6. Result states, a recovery report, progress, cancellation and bad-sector
   handling.

Physical disk access comes late on purpose: parsers are first proven on images.
Resumable scans are desirable but may follow directly after the MVP.

**Out of scope:** file repair, fragmented carving, LZNT1, BitLocker/EFS, ReFS,
RAID and Storage Spaces, shadow copies, recovery from the running system disk,
Linux/macOS device access, firmware or chip-level work.

**Acceptance criteria**

- Synthetic images with known content give the expected files and hashes.
- Overwritten and zeroed test files are never reported as Verified or Probable.
- Source image hashes are identical before and after every test.
- No code path opens a source with write access; enforced by review and a test.
- A destination on the source disk, or one that cannot be mapped, is refused.
- Parsers survive an agreed fuzzing period without crash, hang or unbounded
  memory use.

**Portability:** parsing, carving and validation should depend only on "read bytes
at an offset" plus size and sector size. Linux (`/dev/sdX`, `/dev/nvmeXnY`) and
macOS (`/dev/rdiskN`) then need a new platform layer, not a new engine.

**Testing:** images are generated by scripts, never taken from real disks. Windows
physical-disk code can be tested against a synthetic VHD attached read-only.

## 12. Major risks

| Risk | Impact | Mitigation |
|---|---|---|
| Writing to the source disk | Permanent loss | No write API on sources, IOCTL allowlist, fail-closed destination check |
| Windows modifies the source | Loss outside our control | Refuse the system disk, image-first workflow, clear warning |
| Users expect SSD recovery | Loss of trust | TRIM indicator before scanning, honest states |
| False "success" | Violates a project rule | Validation, all-zero detection, negative tests |
| Malicious or corrupt disk data with admin rights | Crash or compromise | Rust, limits, fuzzing, minimal elevated code |
| Recovered names such as `..\x` or reserved names | Write outside the destination | Sanitize names; never execute recovered files |
| License contamination | Legal and release problems | Permissive allowlist, no GPL porting |
| Undocumented NTFS details | Wrong results | Verify each **[V]** item on synthetic images |
| Scope growth | No usable release | Strict MVP order |

## 13. Decisions needed from the developers

1. Accept Rust as the engine language?
2. Accept the MVP scope and order in section 11?
3. Refuse the running system disk in the MVP, or allow it with a warning? This
   report recommends refusal, because the read-only rule cannot be guaranteed.
4. Project license and distribution model (affects section 10 and exFAT).

**Inputs for the architecture task:** read-only source abstraction, small `unsafe`
platform layer, bounded streaming pipeline, separation of elevated code, and
result states as part of the engine's public contract.

## References

1. Microsoft, [CreateFile: Physical Disks and Volumes](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea)
2. Microsoft, [File Buffering](https://learn.microsoft.com/en-us/windows/win32/fileio/file-buffering)
3. ElcomSoft, [What TRIM, DRAT, and DZAT Really Mean for SSD Forensics](https://blog.elcomsoft.com/2025/06/what-trim-drat-and-dzat-really-mean-for-ssd-forensics/)
4. Microsoft, [IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-ioctl_volume_get_volume_disk_extents)
5. Microsoft, [exFAT file system specification](https://learn.microsoft.com/en-us/windows/win32/fileio/exfat-specification)
6. S. Garfinkel, [Carving contiguous and fragmented files with fast object validation](https://simson.net/clips/academic/2007.DFRWS.pdf), DFRWS 2007
7. Microsoft, [DEVICE_TRIM_DESCRIPTOR](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-device_trim_descriptor)
8. Microsoft, [exFAT licensing](https://www.microsoft.com/en-us/legal/intellectualproperty/mtl/exfat-licensing.aspx)

License sources: crates.io metadata and the upstream repositories of
[The Sleuth Kit](https://github.com/sleuthkit/sleuthkit),
[TestDisk](https://github.com/cgsecurity/testdisk),
[libfsntfs](https://github.com/libyal/libfsntfs) and
[ntfs](https://github.com/ColinFinck/ntfs).
