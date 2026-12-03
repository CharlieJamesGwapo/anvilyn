#!/usr/bin/env python3
"""Shared fail-closed Cargo/script checks with durable per-command evidence."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
import release


def test_counts(label, text):
    result={}
    if label=="rust-tests":
        result["passed"]=sum(map(int,re.findall(r"test result: ok\. (\d+) passed;",text)))
        result["ignored"]=sum(map(int,re.findall(r"; (\d+) ignored;",text)))
        result["doctests_included"]=True
    if label=="release-tests":
        count=re.search(r"Ran (\d+) tests",text);result["tests_run"]=int(count.group(1)) if count else None
        skipped=re.search(r"(?:OK|FAILED) \([^)]*\bskipped=(\d+)",text);result["skipped"]=int(skipped.group(1)) if skipped else 0
    return result


def run_commands(commands,cwd,evidence,environment=None):
    evidence=release._no_links(evidence)
    evidence.parent.mkdir(parents=True,exist_ok=True)
    records=[]
    with release._exclusive(evidence) as summary:
        for label,command in commands:
            if not re.fullmatch(r"[a-z0-9-]+",label):raise release.ReleaseError("invalid_input","Invalid check label")
            log=evidence.parent/(label+".log");started=time.monotonic()
            with release._exclusive(log) as output:
                try:code=subprocess.run(command,cwd=cwd,env=environment,stdout=output,stderr=subprocess.STDOUT,timeout=1200).returncode
                except subprocess.TimeoutExpired:code=124
                except OSError:code=127
            if log.stat().st_size>16*1024*1024:
                text="";code=125
            else:text=log.read_text(encoding="utf-8",errors="replace")
            record=dict(check=label,command=command,exit_code=code,seconds=round(time.monotonic()-started,2),**test_counts(label,text))
            records.append(record)
            summary.seek(0);summary.truncate();summary.write((json.dumps(records,indent=2)+"\n").encode());summary.flush();os.fsync(summary.fileno())
            print(json.dumps(record),flush=True)
            if code:
                print(text[-12000:],file=sys.stderr);break
    return records


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile",choices=["ci","native","msrv"],required=True)
    parser.add_argument("--evidence",type=Path,required=True)
    parser.add_argument("--cargo",default="cargo")
    args=parser.parse_args();root=Path(__file__).resolve().parents[1]
    try:
        cargo=release._external_tool(args.cargo,root,explicit_path=True)
        mode="release" if args.profile=="native" else "debug"
        build=[cargo,"build","--locked","-p","anvilyn-cli"]
        if mode=="release":build.insert(2,"--release")
        compile_checks=[("check",[cargo,"check","--workspace","--locked"]),
                        ("all-target-check",[cargo,"check","--workspace","--all-targets","--all-features","--locked"])]
        rust_tests=("rust-tests",[cargo,"test","--workspace","--locked"])
        if args.profile=="msrv":
            commands=compile_checks+[rust_tests]
        else:
            commands=[("format",[cargo,"fmt","--all","--","--check"]),*compile_checks,
                      ("clippy",[cargo,"clippy","--workspace","--all-targets","--all-features","--locked","--","-D","warnings"]),
                      rust_tests,(mode+"-build",build),
                      ("release-tests",[sys.executable,"-m","unittest","discover","-s","scripts/tests","-v"])]
        env=dict(os.environ,ANVILYN_RELEASE_TEST_BINARY=str(root/"target"/mode/("anvilyn.exe" if os.name=="nt" else "anvilyn")))
        records=run_commands(commands,root,args.evidence,env)
        return 0 if all(r["exit_code"]==0 for r in records) else 1
    except (release.ReleaseError,OSError) as error:
        message=error.message if isinstance(error,release.ReleaseError) else "CI command collection failed"
        print(json.dumps({"error":message}),file=sys.stderr);return 1

if __name__=="__main__":sys.exit(main())
