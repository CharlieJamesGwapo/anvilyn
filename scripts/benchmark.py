#!/usr/bin/env python3
"""Local process-latency baseline using synthetic data; no network or publication."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import tempfile
import time
import release


def measure(binary,iterations):
    environment={name:os.environ[name] for name in ['PATH','SystemRoot','WINDIR','TEMP','TMP','TMPDIR'] if name in os.environ}
    cases={'version_startup':['--version'],'security_inspector':['--json','security','inspect'],
           'runtime_doctor':['--json','doctor'],'project_inspection':['--json','inspect']}
    with tempfile.TemporaryDirectory(prefix='anvilyn-benchmark-') as directory:
        root=Path(directory).resolve()
        (root/'Cargo.toml').write_text('[package]\nname="synthetic-benchmark"\nversion="0.1.0"\n',encoding='utf-8')
        for index in range(32):(root/('sample-'+str(index)+'.rs')).write_text('pub fn synthetic() {}\n',encoding='utf-8')
        def execute(args):
            result=subprocess.run([str(binary),*args],cwd=root,env=environment,stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=15)
            if result.returncode:raise ValueError('Benchmark command failed; no baseline claimed')
        execute(['init']);results={}
        for name,args in cases.items():
            for _ in range(2):execute(args)
            samples=[]
            for _ in range(iterations):
                started=time.perf_counter_ns();execute(args);samples.append((time.perf_counter_ns()-started)/1_000_000)
            results[name]={'arguments':args,'samples_ms':samples,'median_ms':statistics.median(samples),'p95_ms':sorted(samples)[math.ceil(0.95*len(samples))-1]}
    return {'schema_version':1,'scope':'warm local process latency including spawn; synthetic project; no performance threshold',
            'platform':platform.platform(),'architecture':platform.machine(),'python':platform.python_version(),
            'binary_sha256':hashlib.sha256(release._read(binary,release.MAX_PAYLOAD_BYTES)).hexdigest(),
            'iterations':iterations,'warmups_per_case':2,'fixture':{'source_files':32,'external_services':False},'results':results,
            'unmeasured':['memory_high_water','isolated_policy_latency','audit_throughput','workflow_execution','concurrent_workflows','provider_cost'],
            'limitations':['OS caches and scheduling are uncontrolled','No cross-platform comparison or cold-start guarantee','Runtime cases include mandatory audit writes','Capability inspector does not initialize audit storage']}


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--binary',required=True,type=Path);parser.add_argument('--iterations',default=20,type=int);parser.add_argument('--output',required=True,type=Path)
    args=parser.parse_args()
    if not 3<=args.iterations<=100:parser.error('iterations must be between3 and100')
    try:
        binary=release._no_links(args.binary);output=release._no_links(args.output)
        if output.exists():raise ValueError('Output already exists')
        value=measure(binary,args.iterations);output.parent.mkdir(parents=True,exist_ok=True)
        with release._exclusive(output) as stream:stream.write((json.dumps(value,indent=2)+'\n').encode())
        print(json.dumps({'status':'measured','output':str(output),'iterations':args.iterations}));return 0
    except (ValueError,OSError,subprocess.SubprocessError,release.ReleaseError):
        print('Benchmark failed; no successful baseline claimed',file=sys.stderr);return 1

if __name__=='__main__':sys.exit(main())
