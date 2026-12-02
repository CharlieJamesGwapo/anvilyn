#!/usr/bin/env python3
"""Require successful source, security and native workflows at one exact SHA."""
import argparse
import json
import re
import subprocess
import sys

REQUIRED=(".github/workflows/ci.yml",".github/workflows/security.yml",".github/workflows/native-platforms.yml")

def select_gates(runs,repository,sha):
    selected={}
    for path in REQUIRED:
        candidates=[r for r in runs if r.get("path")==path and r.get("head_sha")==sha and r.get("head_repository",{}).get("full_name","").lower()==repository.lower() and r.get("event") in {"push","workflow_dispatch"}]
        if not candidates:raise ValueError("Missing exact-revision gate")
        latest=max(candidates,key=lambda r:(int(r["run_number"]),int(r.get("run_attempt",1))))
        if latest.get("status")!="completed" or latest.get("conclusion")!="success":raise ValueError("Gate has not passed")
        selected[path]={"run_id":latest["id"],"url":latest["html_url"],"conclusion":latest["conclusion"]}
    return selected

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository",required=True);parser.add_argument("--sha",required=True)
    args=parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+",args.repository) or not re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}",args.sha):parser.error("Invalid repository/source identity")
    try:
        raw=subprocess.check_output(["gh","api",f"repos/{args.repository}/actions/runs?head_sha={args.sha}&per_page=100"],timeout=30)
        selected=select_gates(json.loads(raw)["workflow_runs"],args.repository,args.sha)
        print(json.dumps({"source_sha":args.sha,"gates":selected},sort_keys=True));return 0
    except (ValueError,KeyError,TypeError,subprocess.SubprocessError,OSError):
        print("Exact-revision CI, security and native gates have not all passed",file=sys.stderr);return 1

if __name__=="__main__":sys.exit(main())
