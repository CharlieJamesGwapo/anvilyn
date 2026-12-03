#!/usr/bin/env python3
"""Retained controlled comparison of legacy cursor polling and metadata-only capture.

Legacy observations are diagnostic, never acceptance passes. Metadata controls must
match every byte. The independent real-binary help stress remains mandatory.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

CHUNKS = 1024
EXPECTED = b''.join((f'{n:06d}' + 'x' * 57 + '\n').encode() for n in range(CHUNKS))
CHILD = "import os,time\nfor n in range(1024):\n b=(f'{n:06d}'+'x'*57+'\\n').encode();os.write(1,b);os.write(2,b);time.sleep(.0002)\n"

def run(destination):
    destination.mkdir(parents=True, exist_ok=False)
    results = []
    for method in ['legacy_tell', 'handle_metadata']:
        for index in range(4):
            out_path = destination / f'{method}-{index}.stdout'
            err_path = destination / f'{method}-{index}.stderr'
            with out_path.open('xb') as stdout, err_path.open('xb') as stderr:
                with subprocess.Popen([sys.executable, '-c', CHILD], stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr) as child:
                    started = time.monotonic(); polls = 0
                    while child.poll() is None:
                        sizes = [s.tell() if method == 'legacy_tell' else os.fstat(s.fileno()).st_size for s in [stdout, stderr]]
                        polls += 1
                        if time.monotonic() - started > 30 or max(sizes) > 1024 * 1024:
                            child.kill(); child.wait(); raise RuntimeError('Capture probe exceeded limits')
                        time.sleep(.0001)
                    code = child.returncode
            contents = [p.read_bytes() for p in [out_path, err_path]]
            results.append({'method':method, 'round':index, 'exit_code':code, 'polls':polls,
                            'bytes':[len(b) for b in contents], 'sha256':[hashlib.sha256(b).hexdigest() for b in contents],
                            'matches':code == 0 and all(b == EXPECTED for b in contents)})
    controls = [r for r in results if r['method'] == 'handle_metadata']
    value = {'scope':'synthetic capture comparison; legacy is diagnostic, not accepted execution',
             'platform':platform.platform(), 'python':sys.version, 'expected_bytes':len(EXPECTED),
             'expected_sha256':hashlib.sha256(EXPECTED).hexdigest(),
             'metadata_controls_passed':all(r['matches'] for r in controls),
             'legacy_corruption_observed':any(not r['matches'] for r in results if r['method'] == 'legacy_tell'), 'results':results}
    (destination / 'comparison.json').write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')
    print(json.dumps(value), flush=True)
    return 0 if value['metadata_controls_passed'] else 1

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--evidence-directory', type=Path, required=True)
    args = parser.parse_args()
    sys.exit(run(args.evidence_directory))
