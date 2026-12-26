#!/usr/bin/env bash
# Hunt a GitHub organisation for the patterns used in the December 2026 Redis
# CI compromise. Read-only. Needs the GitHub CLI (gh), signed in with read
# access to the org. The audit-log query needs GitHub Enterprise Cloud and
# org owner rights; Git events there are kept for only about 7 days.
#
# Usage: bash hunt_github_org.sh <org> [since-date, default 2026-12-01]
set -euo pipefail
ORG="${1:?usage: hunt_github_org.sh <org> [since YYYY-MM-DD]}"
SINCE="${2:-2026-12-01}"

echo "== 1. Workflows that dump every secret: toJSON(secrets)"
gh search code 'toJSON(secrets)' --owner "$ORG" --limit 100 \
  --json repository,path --jq '.[] | "\(.repository.nameWithOwner)  \(.path)"' || true

echo "== 2. Redis-campaign indicators (branch, file and log-marker names)"
gh search code 'i27620' --owner "$ORG" --limit 50 \
  --json repository,path --jq '.[] | "\(.repository.nameWithOwner)  \(.path)"' || true

echo "== 3. Deleted workflow runs since $SINCE (audit log, Enterprise Cloud)"
gh api "/orgs/$ORG/audit-log?phrase=action:workflows.delete_workflow_run+created:>=$SINCE&per_page=100" \
  --jq '.[] | "\(.created_at)  \(.actor)  \(.repo)"' 2>/dev/null || echo "  (audit log not available for this org)"

echo "== 4. Environments with no protection rules (any branch can read their secrets)"
gh repo list "$ORG" --limit 1000 --no-archived --json nameWithOwner --jq '.[].nameWithOwner' |
while read -r repo; do
  gh api "repos/$repo/environments" \
    --jq '.environments[] | select((.protection_rules | length) == 0) | .name' 2>/dev/null |
  sed "s|^|  $repo  env: |" || true
done
echo "Done. Treat any hit as a lead: check who pushed it, when, and which secrets the job could read."
