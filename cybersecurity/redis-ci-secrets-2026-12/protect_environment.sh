#!/usr/bin/env bash
# Lock down a GitHub deployment environment that holds publishing or signing
# secrets: required reviewers, no self-approval, and only tags matching v*
# can deploy. This is the control that was missing on the environment that
# held the Redis APT signing key.
#
# Usage: bash protect_environment.sh <owner/repo> <environment> <team-slug>
# Needs: gh signed in as a repo admin. CHANGES settings: try it on a test repo first.
set -euo pipefail
REPO="${1:?owner/repo}"; ENV="${2:?environment name}"; TEAM="${3:?team slug that must approve}"
ORG="${REPO%%/*}"

TEAM_ID=$(gh api "orgs/$ORG/teams/$TEAM" --jq .id)

# 1. Reviewers + custom deployment rules (create or update the environment)
gh api -X PUT "repos/$REPO/environments/$ENV" --input - <<EOF
{
  "reviewers": [{ "type": "Team", "id": $TEAM_ID }],
  "prevent_self_review": true,
  "deployment_branch_policy": { "protected_branches": false, "custom_branch_policies": true }
}
EOF

# 2. Only release tags may deploy to this environment
gh api -X POST "repos/$REPO/environments/$ENV/deployment-branch-policies" \
  -f name='v*' -f type=tag >/dev/null

# 3. Show the result
gh api "repos/$REPO/environments/$ENV" \
  --jq '{name, rules: [.protection_rules[].type], policy: .deployment_branch_policy}'
