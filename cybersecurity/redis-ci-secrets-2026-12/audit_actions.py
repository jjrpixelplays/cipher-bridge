#!/usr/bin/env python3
"""Audit a repository's GitHub Actions setup for the weaknesses behind the
December 2026 Redis CI compromise.

Offline (always): scans .github/workflows/*.yml in a local checkout for
  - toJSON(secrets): dumps every secret the job can read
  - pull_request_target that checks out untrusted PR code
  - no top-level `permissions:` block, or `write-all`
  - third-party actions not pinned to a full commit SHA
  - long-lived cloud keys in secrets (prefer OIDC)
  - jobs that use a deployment environment

Online (optional, with --repo and a GITHUB_TOKEN): asks the GitHub API
  - which environments have no required reviewers and no branch/tag rule
  - whether the default GITHUB_TOKEN permission is write

Read-only. Usage:
  pip install pyyaml
  python3 audit_actions.py path/to/checkout [--repo owner/name]
"""
import argparse
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

import yaml

SHA = re.compile(r"@[0-9a-f]{40}$")
CLOUD_KEYS = re.compile(r"secrets\.(AWS_SECRET_ACCESS_KEY|AWS_ACCESS_KEY_ID|AZURE_CLIENT_SECRET|GCP_SA_KEY)\b")
findings = []


def add(level, where, msg):
    findings.append((level, where, msg))


def scan_workflow(path: Path):
    text = path.read_text(encoding="utf-8")
    name = str(path)
    if re.search(r"toJSON\(\s*secrets\s*\)", text, re.I):
        add("HIGH", name, "toJSON(secrets) dumps every secret: the exact Redis payload")
    if CLOUD_KEYS.search(text):
        add("MEDIUM", name, "long-lived cloud key in secrets: switch to OIDC (id-token: write)")

    doc = yaml.safe_load(text) or {}
    triggers = doc.get("on", doc.get(True, {}))   # YAML 1.1 reads `on:` as True
    trig_names = triggers if isinstance(triggers, list) else list(triggers or {}) if isinstance(triggers, dict) else [triggers]
    if "pull_request_target" in trig_names and re.search(r"github\.event\.pull_request\.head\.(sha|ref)", text):
        add("HIGH", name, "pull_request_target checks out untrusted PR code with secrets in reach")

    perms = doc.get("permissions")
    if perms is None:
        add("MEDIUM", name, "no top-level permissions: GITHUB_TOKEN gets the repo default")
    elif perms == "write-all":
        add("HIGH", name, "permissions: write-all")

    for job_id, job in (doc.get("jobs") or {}).items():
        env = job.get("environment")
        if env:
            env_name = env.get("name") if isinstance(env, dict) else env
            add("INFO", f"{name}:{job_id}", f"uses environment '{env_name}': check it has reviewers + a branch rule")
        for step in job.get("steps") or []:
            uses = step.get("uses", "")
            if uses and not uses.startswith(("./", "docker://")) and not SHA.search(uses):
                add("MEDIUM", f"{name}:{job_id}", f"not pinned to a commit SHA: {uses}")


def api(path):
    base = os.environ.get("GITHUB_API_URL", "https://api.github.com")
    req = urllib.request.Request(base + path, headers={
        "Authorization": f"Bearer {os.environ['GITHUB_TOKEN']}",
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
    })
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.load(r)


def scan_repo_settings(repo):
    for env in api(f"/repos/{repo}/environments").get("environments", []):
        rules = {r.get("type") for r in env.get("protection_rules", [])}
        has_reviewers = "required_reviewers" in rules
        has_branch_rule = env.get("deployment_branch_policy") is not None
        if not has_reviewers and not has_branch_rule:
            add("HIGH", f"{repo} env '{env['name']}'", "no reviewers and no branch rule: any pushed branch can read its secrets")
        elif not has_reviewers:
            add("MEDIUM", f"{repo} env '{env['name']}'", "branch rule but no required reviewers")
    wf = api(f"/repos/{repo}/actions/permissions/workflow")
    if wf.get("default_workflow_permissions") == "write":
        add("MEDIUM", repo, "default GITHUB_TOKEN permission is write: set it to read")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("checkout", help="path to a local clone")
    ap.add_argument("--repo", help="owner/name, to also check settings via the API")
    a = ap.parse_args()

    wf_dir = Path(a.checkout) / ".github" / "workflows"
    files = sorted(list(wf_dir.glob("*.yml")) + list(wf_dir.glob("*.yaml")))
    for f in files:
        try:
            scan_workflow(f)
        except yaml.YAMLError as e:
            add("INFO", str(f), f"could not parse YAML: {e.__class__.__name__}")
    if a.repo:
        if "GITHUB_TOKEN" not in os.environ:
            sys.exit("set GITHUB_TOKEN to check repository settings")
        scan_repo_settings(a.repo)

    order = {"HIGH": 0, "MEDIUM": 1, "INFO": 2}
    for level, where, msg in sorted(findings, key=lambda x: order[x[0]]):
        print(f"[{level:6}] {where}: {msg}")
    print(f"\n{len(files)} workflow file(s); "
          f"{sum(f[0] == 'HIGH' for f in findings)} high, {sum(f[0] == 'MEDIUM' for f in findings)} medium")
    sys.exit(1 if any(f[0] == "HIGH" for f in findings) else 0)


if __name__ == "__main__":
    main()
