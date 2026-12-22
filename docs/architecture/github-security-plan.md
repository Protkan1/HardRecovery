# GitHub Security Plan

- **Status:** Plan only. **None of these settings has been applied.**
- **Date:** 2026-12-22
- **Task:** HR-TEAM-EXPANSION

Each step needs explicit developer authorisation. Settings are changed by the
repository administrator, or by an agent authorised for that named step. The
commands use the GitHub CLI; it fills in `{owner}` and `{repo}` when run inside
the repository. They have not been run; compare them with the current GitHub
documentation first.

## Current state (read on 2026-12-22)

| Setting | State |
|---------|-------|
| Visibility | Public |
| Branch protection and rulesets on `main` and `develop` | None |
| Secret scanning and push protection | Disabled |
| Private vulnerability reporting | Disabled |
| Dependabot alerts and security updates | Disabled |
| Default workflow token | Read-only (good) |
| Allowed actions | All; SHA pinning not enforced by GitHub |
| Workflow approval for fork pull requests | First-time contributors only |
| Vercel GitHub App | Has access; not used by the project |

## Order

| Step | Action | Priority | Depends on |
|------|--------|----------|------------|
| 1 | Secret scanning and push protection | Now | - |
| 2 | Private vulnerability reporting | Now | - |
| 3 | Remove Vercel access | Now | Account owner decision |
| 4 | Branch ruleset for `main` and `develop` | Next | Pull request #7 merged |
| 5 | Restrict GitHub Actions | Next | - |
| 6 | Dependabot alerts | Next | - |
| 7 | Security and privacy audit | Before the first release | Steps 1 to 6 |

## Step 1: Secret scanning and push protection

Blocks known secret formats before they are pushed and scans existing content.

```
gh api -X PATCH repos/{owner}/{repo} --input - <<'JSON'
{"security_and_analysis": {
  "secret_scanning": {"status": "enabled"},
  "secret_scanning_push_protection": {"status": "enabled"}}}
JSON
```

- **Verify:** `gh api repos/{owner}/{repo} --jq .security_and_analysis`, then
  review the alerts under *Security > Secret scanning*.
- **If an alert appears:** revoke the secret first. Do not rewrite history
  without approval (immutable rule 12).
- **Rule:** nobody bypasses push protection without developer approval.
- **Limits:** it does not find personal data. The existing gitleaks and privacy
  scans stay.

## Step 2: Private vulnerability reporting

```
gh api -X PUT repos/{owner}/{repo}/private-vulnerability-reporting
```

- **Verify:** `gh api repos/{owner}/{repo}/private-vulnerability-reporting`
  returns `"enabled": true`.
- **Afterwards:** update the reporting section of `SECURITY.md`, and agree
  which developer watches the reports.

## Step 3: Vercel access

The app was seen with write access to code, workflows, administration,
webhooks, deployments and pull requests. There are no deployments and no Vercel
files in the repository. This access could change code or CI, so an unused app is
an avoidable risk.

- **Recommended:** the account owner opens *GitHub Settings > Applications >
  Installed GitHub Apps > Vercel > Configure* and either removes this
  repository from the app, or uninstalls the app if no other project uses it.
- **If Vercel is needed later** (for example for a website): use a separate
  repository, and record the decision in an ADR.
- **Verify:** new commits no longer get a `vercel` check suite.
- **Risk:** other projects of the account that use Vercel lose deployments if
  the app is uninstalled. Removing only this repository avoids that.

## Step 4: Branch ruleset

Do this after pull request #7 is merged. GitHub counts a skipped job as passed
for required checks, so the temporary CI gate that can skip the Rust jobs must
be gone first. Do not require the `Rust workspace gate` check; it no longer
exists after that merge.

```
gh api -X POST repos/{owner}/{repo}/rulesets --input - <<'JSON'
{
  "name": "Protect main and develop",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [],
  "conditions": {"ref_name": {
    "include": ["refs/heads/main", "refs/heads/develop"], "exclude": []}},
  "rules": [
    {"type": "deletion"},
    {"type": "non_fast_forward"},
    {"type": "pull_request", "parameters": {
      "required_approving_review_count": 1,
      "dismiss_stale_reviews_on_push": true,
      "require_code_owner_review": false,
      "require_last_push_approval": true,
      "required_review_thread_resolution": true,
      "allowed_merge_methods": ["merge"]}},
    {"type": "required_status_checks", "parameters": {
      "strict_required_status_checks_policy": false,
      "required_status_checks": [
        {"context": "fmt, clippy, test (Linux)", "integration_id": 15368},
        {"context": "clippy, build, test (Windows)", "integration_id": 15368},
        {"context": "dependency security and licenses (cargo-deny)", "integration_id": 15368},
        {"context": "secret scan (gitleaks)", "integration_id": 15368},
        {"context": "personal data scan", "integration_id": 15368}]}}
  ]
}
JSON
```

- **Effect:** no direct push, force push or deletion on either branch, also for
  administrators. A pull request needs green checks and one approval by a
  person other than the author and the last pusher. New commits remove the
  approval, which matches the rule that approvals cover exact SHAs.
- **Process change:** a developer must press *Approve* on GitHub. A comment
  alone is no longer enough. GitHub does not let an account approve its own
  pull request.
- **Renamed jobs:** if a CI job is renamed, update the ruleset at the same
  time, or merges are blocked.
- **Not strict on purpose:** requiring branches to be up to date would change
  the SHA and void approvals each time another pull request is merged. Instead,
  interdependent pull requests get a combined validation, and CI on `develop`
  is checked after each merge.
- **Later:** `CODEOWNERS` can request the right developer automatically, once
  the developers agree which accounts own which paths.
- **Verify:** `gh api repos/{owner}/{repo}/rules/branches/develop` and the same
  for `main` list all four rule types. Do not test with a real force push.
- **Undo:** set `enforcement` to `disabled`; needs developer approval.

## Step 5: Restrict GitHub Actions

Allow only the actions in use, require SHA pinning, and require approval before
workflows run for anyone outside the team.

```
gh api -X PUT repos/{owner}/{repo}/actions/permissions -F enabled=true -f allowed_actions=selected -F sha_pinning_required=true
gh api -X PUT repos/{owner}/{repo}/actions/permissions/selected-actions -F github_owned_allowed=true -F verified_allowed=false -f 'patterns_allowed[]=Swatinem/rust-cache@*'
gh api -X PUT repos/{owner}/{repo}/actions/permissions/fork-pr-contributor-approval -f approval_policy=all_external_contributors
```

- **Verify:** read the same three endpoints with `gh api`, then check that the
  next pull request runs all CI jobs.
- **Before approving a fork run:** read its changes to workflows, build scripts
  and tests.
- Keep the rule that workflows never use `pull_request_target`.

## Step 6: Dependabot alerts

```
gh api -X PUT repos/{owner}/{repo}/vulnerability-alerts
```

- **Verify:** `gh api -i repos/{owner}/{repo}/vulnerability-alerts` returns
  status 204.
- Automatic security update pull requests stay off until an owner for reviewing
  them is agreed. `cargo-deny` already checks advisories in CI.

## Step 7: Security and privacy audit

Closes S-01. It is done by someone who did not write the audited part, and the
report names the audited SHA. Minimum scope:

- [ ] Full history, all branches, pull request texts, comments and CI logs
      checked by a human for secrets and personal data
- [ ] Commit identities of all contributors
- [ ] Access list: collaborators, roles, apps, deploy keys, webhooks, tokens;
      two-factor authentication confirmed by each developer
- [ ] CI workflows: permissions, pinning, behaviour for fork pull requests
- [ ] Source disk is never written; output disk check fails closed
- [ ] Parsers tested against damaged and hostile input
- [ ] Dependencies, advisories and licenses
- [ ] License holder, `Required Notice` and contribution terms (L-01, L-02)
- [ ] Findings fixed or accepted in writing by all human developers
