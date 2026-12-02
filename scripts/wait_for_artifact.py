#!/usr/bin/env python3
"""Wait briefly for one exact GitHub artifact identity; never retry validation."""
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request


def wait_for_artifact(fetch, artifact_id, run_id, sha, sleep=time.sleep, attempts=15):
    for attempt in range(attempts):
        try:
            item=fetch()
        except urllib.error.HTTPError as error:
            if error.code!=404:raise ValueError("Artifact API request failed") from None
            item=None
        if item is not None:
            workflow=item.get("workflow_run",{})
            if type(item.get("id")) is not int or item["id"]!=artifact_id or item.get("expired") is not False or workflow.get("id")!=run_id or workflow.get("head_sha")!=sha:
                raise ValueError("Artifact identity does not match the workflow source")
            return {"artifact_id":item["id"],"name":item.get("name"),"run_id":run_id,"source_sha":sha,"availability_attempt":attempt+1}
        if attempt+1<attempts:sleep(2)
    raise ValueError("Exact artifact did not become available within the retry budget")


def artifact_from_listing(document,artifact_id):
    items=document["artifacts"]
    if not isinstance(items,list) or len(items)>100:raise ValueError("Invalid bounded artifact listing")
    matches=[item for item in items if item.get("id")==artifact_id]
    if len(matches)>1:raise ValueError("Duplicate artifact identity")
    return matches[0] if matches else None


def main():
    try:
        repository=os.environ["GITHUB_REPOSITORY"];sha=os.environ["GITHUB_SHA"]
        artifact=os.environ["ANVILYN_CANDIDATE_ARTIFACT_ID"];run=os.environ["GITHUB_RUN_ID"]
        token=os.environ["GH_TOKEN"]
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+",repository) or not re.fullmatch(r"[0-9]+",artifact) or not re.fullmatch(r"[0-9]+",run) or not re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}",sha):
            raise ValueError("Invalid workflow artifact identity")
        # Fixed official API origin; token never enters command arguments/logs.
        request=urllib.request.Request(f"https://api.github.com/repos/{repository}/actions/runs/{run}/artifacts?per_page=100",headers={"Authorization":"Bearer "+token,"Accept":"application/vnd.github+json","X-GitHub-Api-Version":"2022-11-28"})
        def fetch():
            with urllib.request.urlopen(request,timeout=5) as response:
                raw=response.read(262145)
            if len(raw)>262144:raise ValueError("Artifact metadata exceeds bound")
            return artifact_from_listing(json.loads(raw),int(artifact))
        print(json.dumps(wait_for_artifact(fetch,int(artifact),int(run),sha),sort_keys=True));return 0
    except (KeyError,ValueError,TypeError,AttributeError,OSError,urllib.error.URLError):
        print("Exact workflow artifact availability check failed",file=sys.stderr);return 1

if __name__=="__main__":sys.exit(main())
