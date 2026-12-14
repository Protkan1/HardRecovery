#!/usr/bin/env python3
"""Personal data scan for the HardRecovery repository (immutable rules 1 and 2).

Scans, for a commit range or the whole history:
  - every blob version introduced by each commit (so content deleted by a
    later commit is still found),
  - all files in the checked-out commit,
  - file paths,
  - commit messages,
  - author and committer names and emails.

Findings are reported as rule id and location only; matched values are never
printed. Any git error ends the scan with exit code 2 (fail closed).

This is a heuristic. It reduces risk but cannot find every kind of personal
data; human review is still required.

Exit codes: 0 = no findings, 1 = findings, 2 = scan error.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import unicodedata
from dataclasses import dataclass

MAX_BLOB_BYTES = 20 * 1024 * 1024

# --- Allowlists (keep narrow) ----------------------------------------------

# Commit identities must be GitHub noreply addresses.
COMMIT_EMAIL_OK = re.compile(
    r"^(?:\d+\+)?[A-Za-z0-9-]+(?:\[bot\])?@users\.noreply\.github\.com$"
    r"|^noreply@github\.com$",
    re.IGNORECASE,
)

# Addresses that may appear in content and commit messages.
CONTENT_EMAIL_OK = re.compile(
    r"^(?:\d+\+)?[A-Za-z0-9-]+(?:\[bot\])?@users\.noreply\.github\.com$"
    r"|^noreply@github\.com$"
    r"|^noreply@anthropic\.com$"
    r"|^git@github\.com$"  # SSH remote user, not a person
    r"|@example\.(?:com|org|net)$",  # RFC 2606 reserved
    re.IGNORECASE,
)

# Account names in home-directory paths that are placeholders or CI users.
PLACEHOLDER_USERS = {
    "public", "default", "default user", "all users", "shared",
    "runner", "runneradmin", "user", "username", "example", "name",
}

# --- Detection rules ----------------------------------------------------------

EMAIL = re.compile(
    r"(?<![\w.%+-])[\w.%+-]+@[\w-]+(?:\.[\w-]+)*\.[^\W\d_]{2,}(?![\w-])",
    re.UNICODE,
)
# Image density suffixes such as icon@2x.png are not addresses.
ASSET_SUFFIX = re.compile(r"@\d+(?:\.\d+)?x\.[a-z0-9]+$", re.IGNORECASE)

_NAME = r"([^\s\\/\"'<>|:*?`]+(?: [^\s\\/\"'<>|:*?`]+)?)"
HOME_PATHS = [
    # Windows, any slash style, also inside escaped strings and \\?\ prefixes.
    re.compile(r"(?i)\b[a-z]:[\\/]+(?:users|documents and settings)[\\/]+" + _NAME),
    # WSL (/mnt/c), Cygwin (/cygdrive/c) and MSYS/Git Bash (/c) views of a
    # Windows profile.
    re.compile(r"(?i)(?<![\w.])(?:/mnt|/cygdrive)?/[a-z]/users/" + _NAME),
    # UNC paths to a profile or home directory, for example
    # \\server\c$\Users\<name> or \\wsl$\distro\home\<name>, also escaped.
    re.compile(
        r"(?i)(?<![\w])\\{2,}[^\\/\s]+(?:[\\/]+[^\\/\s]+){0,3}?[\\/]+"
        r"(?:users|home|documents and settings)[\\/]+" + _NAME
    ),
    # Linux.
    re.compile(r"(?<![\w.])/home/" + _NAME),
    # macOS.
    re.compile(r"(?<![\w.])/Users/" + _NAME),
]

# Phone numbers: international format with a leading "+", or the Turkish
# mobile format with separators. Bare digit runs (hashes, offsets, sizes,
# dates, versions) are deliberately not matched.
PHONE_PATTERNS = [
    re.compile(r"(?<![\w+])\+\d{1,3}[ .-]?\(?\d{1,4}\)?(?:[ .-]?\d{2,4}){2,4}(?![\w])"),
    re.compile(r"(?<![\w])\(?0?5\d{2}\)?[ .-]\d{3}[ .-]\d{2}[ .-]\d{2}(?![\w])"),
]
# Web and other URLs are removed before the path and phone rules run.
# file: URIs are kept, because they contain local paths
# (file:///C:/Users/<name>, file:///home/<name>).
URL = re.compile(r"\b(?!file:)[a-z][a-z0-9+.-]*://[^\s<>\"')\]]+", re.IGNORECASE)


def escape_data(text: str) -> str:
    """Escapes text for a GitHub Actions workflow command.

    File names and other repository data must not be able to end the current
    command or start a new one (for example with a newline followed by "::").
    """
    text = text.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    # Remove any other control characters.
    return "".join(ch if ch.isprintable() else "?" for ch in text)


@dataclass(frozen=True)
class Finding:
    rule: str
    where: str


class ScanError(Exception):
    pass


# --- Git helpers --------------------------------------------------------------

def git(*args: str, binary: bool = False) -> bytes | str:
    try:
        proc = subprocess.run(
            ["git", *args],
            check=False,
            capture_output=True,
        )
    except OSError as exc:
        raise ScanError(f"cannot run git: {exc.__class__.__name__}") from None
    if proc.returncode != 0:
        # The command, not its output, is reported: output may contain data.
        raise ScanError(f"git {args[0]} failed with exit code {proc.returncode}")
    return proc.stdout if binary else proc.stdout.decode("utf-8", "replace")


def commits_in(rev_range: str | None) -> list[str]:
    args = ["rev-list", "--reverse"]
    args += [rev_range] if rev_range else ["HEAD"]
    out = git(*args)
    return [line for line in out.splitlines() if line]


def changed_blobs(commit: str) -> list[tuple[str, str]]:
    """(blob sha, path) for every file a commit adds or modifies.

    Merge commits are compared with their first parent, which is a superset of
    any conflict resolution.
    """
    parents = str(git("rev-list", "--parents", "-n", "1", commit)).split()[1:]
    if parents:
        out = git("diff-tree", "-r", "-z", "--no-renames", parents[0], commit, binary=True)
    else:
        out = git("diff-tree", "-r", "-z", "--no-renames", "--root", "--no-commit-id",
                  commit, binary=True)
    assert isinstance(out, bytes)
    return parse_raw_entries(out, skip_deleted=True)


def tree_blobs(commit: str) -> list[tuple[str, str]]:
    out = git("ls-tree", "-r", "-z", "--full-tree", commit, binary=True)
    entries = []
    for record in out.split(b"\0"):
        if not record:
            continue
        meta, _, path = record.partition(b"\t")
        parts = meta.split()
        if len(parts) != 3:
            raise ScanError("unexpected ls-tree output")
        if parts[1] == b"blob":
            entries.append((parts[2].decode(), path.decode("utf-8", "replace")))
    return entries


def parse_raw_entries(out: bytes, skip_deleted: bool) -> list[tuple[str, str]]:
    fields = out.split(b"\0")
    entries = []
    i = 0
    while i < len(fields):
        meta = fields[i]
        if not meta:
            i += 1
            continue
        if not meta.startswith(b":") or i + 1 >= len(fields):
            raise ScanError("unexpected diff-tree output")
        parts = meta[1:].split()
        if len(parts) != 5:
            raise ScanError("unexpected diff-tree output")
        new_mode, new_sha, status = parts[1], parts[3], parts[4]
        path = fields[i + 1].decode("utf-8", "replace")
        i += 2
        if skip_deleted and status.startswith(b"D"):
            continue
        if new_mode == b"160000":  # submodule pointer
            continue
        entries.append((new_sha.decode(), path))
    return entries


def blob_bytes(sha: str) -> bytes | None:
    size = int(str(git("cat-file", "-s", sha)).strip())
    if size > MAX_BLOB_BYTES:
        return None
    data = git("cat-file", "blob", sha, binary=True)
    assert isinstance(data, bytes)
    return data


# --- Text handling ------------------------------------------------------------

def decode(data: bytes) -> str | None:
    """Text of a blob, or None for binary data."""
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16", "replace")
    if data.startswith(b"\xef\xbb\xbf"):
        return data[3:].decode("utf-8", "replace")
    if b"\0" in data[:8192]:
        sample = data[:8192]
        # UTF-16 without BOM: every other byte is zero for ASCII-range text.
        even_zero = sample[0::2].count(0)
        odd_zero = sample[1::2].count(0)
        half = max(len(sample) // 2, 1)
        if odd_zero / half > 0.3 and even_zero / half < 0.05:
            return data.decode("utf-16-le", "replace")
        if even_zero / half > 0.3 and odd_zero / half < 0.05:
            return data.decode("utf-16-be", "replace")
        return None
    return data.decode("utf-8", "replace")


def normalize(text: str) -> str:
    # NFKC folds look-alike forms such as fullwidth "＠" into ASCII.
    return unicodedata.normalize("NFKC", text)


def scan_text(text: str) -> list[tuple[str, int]]:
    """(rule, line) pairs for one text."""
    hits: list[tuple[str, int]] = []
    for lineno, raw in enumerate(normalize(text).splitlines(), start=1):
        for match in EMAIL.finditer(raw):
            value = match.group(0)
            if CONTENT_EMAIL_OK.search(value) or ASSET_SUFFIX.search(value):
                continue
            hits.append(("email", lineno))
        without_urls = URL.sub(" ", raw)
        for pattern in HOME_PATHS:
            for match in pattern.finditer(without_urls):
                user = match.group(1).strip().casefold()
                first = user.split(" ")[0]
                if (user in PLACEHOLDER_USERS or first in PLACEHOLDER_USERS
                        or user[:1] in "<%${[(*"):  # placeholders, regex or glob syntax
                    continue
                hits.append(("home-path", lineno))
        for pattern in PHONE_PATTERNS:
            for match in pattern.finditer(without_urls):
                digits = sum(ch.isdigit() for ch in match.group(0))
                if 10 <= digits <= 15:
                    hits.append(("phone", lineno))
    return sorted(set(hits), key=lambda hit: (hit[1], hit[0]))


def safe_path(path: str) -> str:
    """The path for log output, or a placeholder if it contains a finding."""
    return "<path hidden>" if scan_text(path) else path


# --- Scan ---------------------------------------------------------------------

def scan(rev_range: str | None, include_tree: bool) -> tuple[list[Finding], int]:
    findings: list[Finding] = []
    skipped = 0
    seen: set[str] = set()

    def scan_blob(sha: str, where: str) -> None:
        nonlocal skipped
        if sha in seen:
            return
        seen.add(sha)
        data = blob_bytes(sha)
        text = None if data is None else decode(data)
        if text is None:
            skipped += 1
            return
        for rule, line in scan_text(text):
            findings.append(Finding(rule, f"{where}:{line}"))

    def scan_path(path: str, where: str) -> None:
        for rule, _ in scan_text(path):
            findings.append(Finding(f"{rule}-in-path", where))

    commits = commits_in(rev_range)
    if rev_range and not commits:
        print("::notice::Commit range is empty; only the checked-out tree is scanned.")

    for commit in commits:
        short = commit[:12]
        meta = str(git("show", "-s", "--format=%an%x00%ae%x00%cn%x00%ce", commit))
        fields = meta.rstrip("\n").split("\0")
        if len(fields) != 4:
            raise ScanError("unexpected commit metadata")
        author_name, author_email, committer_name, committer_email = fields
        for role, email in (("author", author_email), ("committer", committer_email)):
            if not COMMIT_EMAIL_OK.match(email):
                findings.append(Finding(f"{role}-email-not-noreply", f"commit {short}"))
        for role, name in (("author", author_name), ("committer", committer_name)):
            for rule, _ in scan_text(name):
                findings.append(Finding(f"{rule}-in-{role}-name", f"commit {short}"))

        message = str(git("show", "-s", "--format=%B", commit))
        for rule, line in scan_text(message):
            findings.append(Finding(rule, f"commit {short} message:{line}"))

        for sha, path in changed_blobs(commit):
            shown = safe_path(path)
            scan_path(path, f"commit {short} path {shown}")
            scan_blob(sha, f"commit {short} {shown}")

    if include_tree:
        for sha, path in tree_blobs("HEAD"):
            shown = safe_path(path)
            scan_path(path, f"path {shown}")
            scan_blob(sha, shown)

    return findings, skipped


def resolve_range() -> str | None:
    """Commit range from the GitHub event, or None for full history."""
    event = os.environ.get("EVENT_NAME", "")
    if event == "pull_request":
        base = os.environ.get("PR_BASE_SHA", "")
        head = os.environ.get("PR_HEAD_SHA", "")
        if not base or not head:
            raise ScanError("pull_request event without base or head SHA")
        return f"{base}..{head}"
    if event == "push":
        before = os.environ.get("PUSH_BEFORE", "")
        after = os.environ.get("PUSH_AFTER", "")
        if not after:
            raise ScanError("push event without head SHA")
        if not before or set(before) == {"0"}:
            return None  # new branch: scan full history
        return f"{before}..{after}"
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--range", help="commit range, e.g. BASE..HEAD")
    parser.add_argument("--full-history", action="store_true")
    parser.add_argument("--no-tree", action="store_true", help="skip the checked-out tree")
    args = parser.parse_args()

    try:
        if args.full_history:
            rev_range = None
        elif args.range:
            rev_range = args.range
        else:
            rev_range = resolve_range()
        if rev_range:
            for end in rev_range.split(".."):
                if end:
                    git("rev-parse", "--verify", "--quiet", f"{end}^{{commit}}")
        findings, skipped = scan(rev_range, include_tree=not args.no_tree)
    except ScanError as exc:
        print(f"::error::Privacy scan error: {escape_data(str(exc))}. Failing closed.")
        return 2

    scope = escape_data(f"range {rev_range}" if rev_range else "full history")
    for finding in findings:
        print(f"::error::{finding.rule} at {escape_data(finding.where)} (value hidden)")
    if skipped:
        print(f"::notice::{skipped} binary or oversized blob(s) were not scanned.")
    if findings:
        print(f"Privacy scan failed: {len(findings)} finding(s) in {scope}.")
        return 1
    print(f"Privacy scan passed for {scope}. This is a heuristic check, not a guarantee.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
