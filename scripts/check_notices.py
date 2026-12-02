#!/usr/bin/env python3
"""Check locked dependency/notice coverage; never claim legal approval."""
import argparse,json,re,sys
from pathlib import Path

def inventory(metadata,text):
    packages={(p["name"],p["version"]) for p in metadata["packages"] if (p.get("source") or "").startswith("registry+")}
    rows={}
    for line in text.splitlines():
        match=re.match(r"^([A-Za-z0-9_-]+) ([^ ]+) \| ([^|]+) \| (.*)$",line)
        if match:
            identity=(match[1],match[2])
            if identity in rows:raise ValueError("Duplicate dependency notice row")
            rows[identity]=match[4]
    if set(rows)!=packages:raise ValueError("Notice inventory does not match locked registry dependencies")
    gaps=[" ".join(identity) for identity,value in rows.items() if value.startswith("no top-level notice")]
    return {"coverage_matches":True,"registry_packages":len(packages),"notice_text_gaps":sorted(gaps),"legal_approval":False}

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--metadata",type=Path,required=True);parser.add_argument("--notices",type=Path,default=Path("THIRD_PARTY_NOTICES.txt"));args=parser.parse_args()
    try:print(json.dumps(inventory(json.loads(args.metadata.read_text()),args.notices.read_text()),sort_keys=True));return 0
    except (OSError,ValueError,KeyError,TypeError):print("Dependency notice coverage failed; no license approval is implied",file=sys.stderr);return 1
if __name__=="__main__":sys.exit(main())
