#!/usr/bin/env bash
# Fails if tracked files or commit metadata contain personal data
# (immutable project rules 1 and 2). Matches are reported by file and line
# only; the matched value is never printed.
set -euo pipefail

status=0
self=".github/scripts/privacy-scan.sh"

# Addresses that are allowed in files and commit metadata.
allowed_email='(@users\.noreply\.github\.com|^noreply@github\.com|^noreply@anthropic\.com|@example\.(com|org|net))$'

report() { echo "::error file=$1,line=$2::$3"; status=1; }

# --- Tracked files -----------------------------------------------------------
while IFS= read -r -d '' file; do
  [ "$file" = "$self" ] && continue
  grep -Iq . "$file" 2>/dev/null || continue   # skip binary and empty files

  # Email addresses not on the allowlist.
  while IFS=: read -r line match; do
    if ! grep -Eq "$allowed_email" <<<"$match"; then
      report "$file" "$line" "Email address found (value hidden)."
    fi
  done < <(grep -noE '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' "$file" || true)

  # Personal home directories. Placeholders such as <user> or %USERNAME% are allowed.
  while IFS=: read -r line _; do
    report "$file" "$line" "Personal home directory path found (value hidden)."
  done < <(grep -noE '[A-Za-z]:\\{1,2}(Users|Documents and Settings)\\{1,2}[A-Za-z0-9._-]+|/home/[a-z][a-z0-9._-]+|/Users/[A-Za-z][A-Za-z0-9._-]+' "$file" \
           | grep -vE '(Public|Default|runner|USERNAME|username|user|example)\b' || true)
done < <(git ls-files -z)

# --- Commit metadata ---------------------------------------------------------
range=""
if [ "${EVENT_NAME:-}" = "pull_request" ] && [ -n "${PR_BASE_SHA:-}" ]; then
  range="${PR_BASE_SHA}..${PR_HEAD_SHA}"
elif [ "${EVENT_NAME:-}" = "push" ] && [ -n "${PUSH_BEFORE:-}" ] \
     && ! [[ "${PUSH_BEFORE}" =~ ^0+$ ]]; then
  range="${PUSH_BEFORE}..${PUSH_AFTER}"
fi

if [ -n "$range" ]; then
  while IFS='|' read -r sha author committer; do
    for addr in "$author" "$committer"; do
      if ! grep -Eq "$allowed_email" <<<"$addr"; then
        echo "::error::Commit ${sha:0:12} uses a non-noreply author or committer email (value hidden)."
        status=1
      fi
    done
  done < <(git log --format='%H|%ae|%ce' "$range")
else
  echo "::notice::No commit range for this event; commit metadata was not checked."
fi

if [ "$status" -eq 0 ]; then
  echo "Privacy scan passed."
fi
exit "$status"
