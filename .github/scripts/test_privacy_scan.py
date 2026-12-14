"""Tests for privacy_scan.py on synthetic, throw-away repositories.

All personal-looking values are assembled at runtime so that this file itself
contains no address, path or phone number that the scanner would report.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCANNER = Path(__file__).with_name("privacy_scan.py").resolve()
AT = "@"
NOREPLY = "1000+synthetic-bot" + AT + "users.noreply.github.com"

# Synthetic values, built from parts.
EMAIL = "alice.synthetic" + AT + "corp-mail.io"
WIN_HOME = "C:" + "\\" + "Users" + "\\" + "alice"
WIN_HOME_ESCAPED = "C:" + "\\\\" + "users" + "\\\\" + "Alice"
WIN_HOME_FWD = "d:/" + "Users/" + "bob"
LINUX_HOME = "/" + "home/" + "alice"
MAC_HOME = "/" + "Users/" + "Ålice"
WSL_HOME = "/mnt/c/" + "Users/" + "carol"
PHONE_INTL = "+" + "90 5" + "32 123 45 67"
PHONE_TR = "05" + "32 123 45 67"
FULLWIDTH_EMAIL = "alice" + "\uff20" + "corp-mail.io"
BS = "\\"
MSYS_HOME = "/c/" + "Users/" + "alice"
CYGWIN_HOME = "/cygdrive/d/" + "users/" + "bob"
FILE_URI_WIN = "file:///C:/" + "Users/" + "alice/doc.txt"
FILE_URI_LINUX = "file:///" + "home/" + "alice/doc.txt"
FILE_URI_MAC = "file:///" + "Users/" + "alice/doc.txt"
UNC_PROFILE = BS * 2 + "fileserver" + BS + "c$" + BS + "Users" + BS + "alice"
UNC_WSL = BS * 2 + "wsl$" + BS + "Ubuntu" + BS + "home" + BS + "alice"
UNC_ESCAPED = BS * 4 + "fileserver" + BS * 2 + "Users" + BS * 2 + "carol"


def run(cmd: list[str], cwd: Path, env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, env=env)


class Repo:
    def __init__(self, root: Path) -> None:
        self.root = root
        self.env = dict(os.environ)
        self.set_identity(NOREPLY)
        self.git("init", "-q", "-b", "main")
        self.git("config", "commit.gpgsign", "false")
        self.git("config", "core.autocrlf", "false")

    def set_identity(self, email: str, name: str = "Synthetic Bot") -> None:
        for role in ("AUTHOR", "COMMITTER"):
            self.env[f"GIT_{role}_NAME"] = name
            self.env[f"GIT_{role}_EMAIL"] = email

    def git(self, *args: str) -> str:
        proc = run(["git", *args], self.root, self.env)
        if proc.returncode != 0:
            raise RuntimeError(f"git {args[0]} failed")
        return proc.stdout.strip()

    def write(self, path: str, content: str | bytes) -> None:
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(content, bytes):
            target.write_bytes(content)
        else:
            target.write_text(content, encoding="utf-8", newline="\n")

    def commit(self, message: str = "test: synthetic commit") -> str:
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", message)
        return self.git("rev-parse", "HEAD")

    def scan(self, *args: str) -> subprocess.CompletedProcess:
        env = {k: v for k, v in self.env.items()
               if k not in {"EVENT_NAME", "PR_BASE_SHA", "PR_HEAD_SHA", "PUSH_BEFORE", "PUSH_AFTER"}}
        return run([sys.executable, str(SCANNER), *args], self.root, env)


class PrivacyScanTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="privacy-scan-test-"))
        self.repo = Repo(self.tmp)
        self.repo.write("README.md", "Synthetic repository.\n")
        self.base = self.repo.commit("docs: initial")

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp, ignore_errors=True)

    def assert_finds(self, rule: str, *args: str) -> str:
        result = self.repo.scan(*args)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(rule, result.stdout)
        return result.stdout

    def assert_clean(self, *args: str) -> None:
        result = self.repo.scan(*args)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    # --- Positive cases -------------------------------------------------------

    def test_finds_personal_data_in_content(self) -> None:
        for value, rule in [
            (EMAIL, "email"),
            (FULLWIDTH_EMAIL, "email"),
            (WIN_HOME, "home-path"),
            (WIN_HOME_ESCAPED, "home-path"),
            (WIN_HOME_FWD, "home-path"),
            (LINUX_HOME, "home-path"),
            (MAC_HOME, "home-path"),
            (WSL_HOME, "home-path"),
            (MSYS_HOME, "home-path"),
            (CYGWIN_HOME, "home-path"),
            (FILE_URI_WIN, "home-path"),
            (FILE_URI_LINUX, "home-path"),
            (FILE_URI_MAC, "home-path"),
            (UNC_PROFILE, "home-path"),
            (UNC_WSL, "home-path"),
            (UNC_ESCAPED, "home-path"),
            (PHONE_INTL, "phone"),
            (PHONE_TR, "phone"),
        ]:
            with self.subTest(rule=rule, case=len(rule)):
                # A fresh repository per value, so one case cannot mask another.
                root = Path(tempfile.mkdtemp(prefix="privacy-scan-case-"))
                try:
                    repo = Repo(root)
                    repo.write("notes.txt", f"value: {value}\n")
                    repo.commit()
                    result = repo.scan("--full-history")
                    self.assertEqual(result.returncode, 1, result.stdout)
                    self.assertIn(f"::error::{rule} at", result.stdout)
                finally:
                    shutil.rmtree(root, ignore_errors=True)

    def test_finds_content_that_a_later_commit_deleted(self) -> None:
        self.repo.write("leak.txt", EMAIL + "\n")
        self.repo.commit()
        self.repo.write("leak.txt", "removed\n")
        head = self.repo.commit()
        output = self.assert_finds("email", "--range", f"{self.base}..{head}")
        self.assertNotIn(EMAIL, output)

    def test_finds_utf16_content(self) -> None:
        self.repo.write("utf16.txt", ("x " + EMAIL + "\n").encode("utf-16"))
        self.repo.commit()
        self.assert_finds("email", "--full-history")

    def test_finds_utf16_without_bom(self) -> None:
        self.repo.write("utf16le.txt", ("x " + EMAIL + "\n").encode("utf-16-le"))
        self.repo.commit()
        self.assert_finds("email", "--full-history")

    def test_finds_data_in_commit_message(self) -> None:
        head = self.repo.commit("fix: contact " + EMAIL)
        self.assert_finds("email", "--range", f"{self.base}..{head}")

    def test_finds_data_in_file_name_and_hides_it(self) -> None:
        self.repo.write(f"docs/{EMAIL}.txt", "clean\n")
        head = self.repo.commit()
        output = self.assert_finds("email-in-path", "--range", f"{self.base}..{head}")
        self.assertNotIn(EMAIL, output)
        self.assertIn("<path hidden>", output)

    def test_rejects_personal_commit_email(self) -> None:
        self.repo.set_identity(EMAIL)
        head = self.repo.commit()
        output = self.assert_finds("author-email-not-noreply", "--range", f"{self.base}..{head}")
        self.assertIn("committer-email-not-noreply", output)
        self.assertNotIn(EMAIL, output)

    def test_finds_data_in_author_name(self) -> None:
        self.repo.set_identity(NOREPLY, name="Alice " + EMAIL)
        head = self.repo.commit()
        self.assert_finds("email-in-author-name", "--range", f"{self.base}..{head}")

    def test_never_prints_matched_values(self) -> None:
        self.repo.write("all.txt", "\n".join([EMAIL, WIN_HOME, LINUX_HOME, PHONE_INTL]) + "\n")
        self.repo.commit()
        output = self.assert_finds("email", "--full-history")
        for value in (EMAIL, "alice", PHONE_INTL):
            self.assertNotIn(value, output)

    # --- Negative cases (known false positives) -------------------------------

    def test_ignores_known_false_positives(self) -> None:
        self.repo.write("ok.md", "\n".join([
            "![icon](assets/icon" + AT + "2x.png) and logo" + AT + "3x.webp",
            "git clone git" + AT + "github.com:owner/repo.git",
            "https://github.com/owner/repo/blob/main/README.md",
            "https://example.org/Users/alice/page and https://host/home/alice",
            "Co-Authored-By: Bot <noreply" + AT + "anthropic.com>",
            "contact: someone" + AT + "example.com",
            "C:" + "\\" + "Users" + "\\" + "<user>" + "\\" + "out and %USERPROFILE%",
            "C:" + "\\" + "Users" + "\\" + "Public and /" + "home/runner/work",
            "sha 6815666b2f853c03f354447cc05aa3c278a41daf size 4294967296",
            "date 2026-12-14, version 1.100.0, offset 0x7FFFFFFFFFFFFFFF",
            "let end = offset + 4096; ranges +367/-0",
            "yanked" + AT + "0.1.1",
            "file:///C:/" + "Users/" + "<user>/x and file:///" + "home/runner/x",
            BS * 2 + "fileserver" + BS + "Users" + BS + "Public" + BS + "x",
            "src/c/" + "users/list.rs and https://host/c/" + "users/alice",
            "regex: /" + "home/[a-z][a-z0-9._-]+ and C:" + "\\\\" + "Users" + "\\\\" + "(.+)",
        ]) + "\n")
        self.repo.commit()
        self.assert_clean("--full-history")

    def test_noreply_identity_is_clean(self) -> None:
        head = self.repo.commit("Co-Authored-By: Bot <" + NOREPLY + ">")
        self.assert_clean("--range", f"{self.base}..{head}")

    # --- Log injection ---------------------------------------------------------

    def test_file_names_cannot_inject_workflow_commands(self) -> None:
        # Created through the index, so it also works where the file system
        # does not allow newlines in names.
        blob = subprocess.run(["git", "hash-object", "-w", "--stdin"], cwd=self.repo.root,
                              input=EMAIL + "\n", capture_output=True, text=True,
                              env=self.repo.env).stdout.strip()
        name = "a\n::warning::injected%0A\r::error::x.txt"
        # protectNTFS would refuse such a name on Windows hosts.
        self.repo.git("-c", "core.protectNTFS=false", "update-index", "--add",
                      "--cacheinfo", f"100644,{blob},{name}")
        self.repo.git("commit", "-q", "-m", "test: odd name")
        result = self.repo.scan("--full-history")
        self.assertEqual(result.returncode, 1, result.stdout)
        for line in result.stdout.splitlines():
            self.assertFalse(line.startswith("::warning::injected"), line)
            self.assertFalse(line.startswith("::error::x.txt"), line)
        self.assertIn("%0A", result.stdout)
        self.assertNotIn(EMAIL, result.stdout)

    # --- Merge commits ---------------------------------------------------------

    def test_finds_content_deleted_on_a_merged_side_branch(self) -> None:
        self.repo.git("checkout", "-q", "-b", "side")
        self.repo.write("side.txt", EMAIL + "\n")
        self.repo.commit()
        self.repo.write("side.txt", "removed\n")
        self.repo.commit()
        self.repo.git("checkout", "-q", "main")
        self.repo.git("merge", "-q", "--no-ff", "-m", "merge side", "side")
        head = self.repo.git("rev-parse", "HEAD")
        output = self.assert_finds("email", "--range", f"{self.base}..{head}")
        self.assertNotIn(EMAIL, output)

    def test_finds_content_added_by_a_merge_resolution(self) -> None:
        self.repo.git("checkout", "-q", "-b", "side")
        self.repo.write("README.md", "side version\n")
        self.repo.commit()
        self.repo.git("checkout", "-q", "main")
        self.repo.write("README.md", "main version\n")
        before_merge = self.repo.commit()
        merge = run(["git", "merge", "-q", "side"], self.repo.root, self.repo.env)
        self.assertNotEqual(merge.returncode, 0)  # conflict expected
        self.repo.write("README.md", "resolved " + LINUX_HOME + "\n")
        self.repo.git("add", "README.md")
        self.repo.git("commit", "-q", "--no-edit")
        head = self.repo.git("rev-parse", "HEAD")
        # Only the merge commit is in this range.
        self.assert_finds("home-path", "--range", f"{before_merge}..{head}", "--no-tree")

    def test_clean_merge_is_clean(self) -> None:
        self.repo.git("checkout", "-q", "-b", "side")
        self.repo.write("side.txt", "synthetic\n")
        self.repo.commit()
        self.repo.git("checkout", "-q", "main")
        self.repo.git("merge", "-q", "--no-ff", "-m", "merge side", "side")
        head = self.repo.git("rev-parse", "HEAD")
        self.assert_clean("--range", f"{self.base}..{head}")

    # --- Error cases: fail closed ---------------------------------------------

    def test_missing_git_fails_closed(self) -> None:
        env = dict(self.repo.env, PATH=str(self.tmp / "no-bin"))
        result = run([sys.executable, str(SCANNER), "--full-history"], self.repo.root, env)
        self.assertEqual(result.returncode, 2, result.stdout)

    def test_corrupt_object_fails_closed(self) -> None:
        self.repo.write("data.txt", "synthetic\n")
        self.repo.commit()
        blob = self.repo.git("rev-parse", "HEAD:data.txt")
        obj = self.repo.root / ".git" / "objects" / blob[:2] / blob[2:]
        obj.chmod(0o644)
        obj.write_bytes(b"corrupt")
        result = self.repo.scan("--full-history")
        self.assertEqual(result.returncode, 2, result.stdout)

    def test_invalid_range_fails_closed(self) -> None:
        result = self.repo.scan("--range", "0" * 40 + "..HEAD")
        self.assertEqual(result.returncode, 2, result.stdout)
        self.assertIn("Failing closed", result.stdout)

    def test_not_a_repository_fails_closed(self) -> None:
        empty = Path(tempfile.mkdtemp(prefix="privacy-scan-norepo-"))
        try:
            env = dict(os.environ, GIT_CEILING_DIRECTORIES=str(empty.parent))
            result = run([sys.executable, str(SCANNER), "--full-history"], empty, env)
            self.assertEqual(result.returncode, 2, result.stdout)
        finally:
            shutil.rmtree(empty, ignore_errors=True)

    def test_missing_pull_request_sha_fails_closed(self) -> None:
        env = dict(self.repo.env, EVENT_NAME="pull_request", PR_BASE_SHA="", PR_HEAD_SHA="")
        result = run([sys.executable, str(SCANNER)], self.repo.root, env)
        self.assertEqual(result.returncode, 2, result.stdout)


if __name__ == "__main__":
    unittest.main()
