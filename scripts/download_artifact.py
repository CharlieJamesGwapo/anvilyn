#!/usr/bin/env python3
"""Retrieve one exact CI artifact; retry only endpoint 404, never integrity errors."""
import hashlib
import io
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import time
import zipfile
import release

MAX_OUTER_BYTES=release.MAX_ARCHIVE_BYTES+1024*1024

class MissingArtifact(Exception):
    """GitHub has listed an artifact whose ZIP endpoint is not yet visible."""


def download_pair(fetch,destination,outer_sha,archive_sha,sleep=time.sleep,attempts=5):
    destination=release._no_links(destination)
    if destination.exists():raise release.ReleaseError('output_exists','Artifact destination already exists')
    if any(not re.fullmatch(r'[a-f0-9]{64}',value) for value in [outer_sha,archive_sha]):
        raise release.ReleaseError('invalid_input','Invalid expected artifact digest')
    for attempt in range(attempts):
        try:raw=fetch()
        except MissingArtifact:
            if attempt+1==attempts:raise release.ReleaseError('download_failed','Exact artifact ZIP remained unavailable') from None
            sleep(2);continue
        # Nothing after retrieval is inside the retry path.
        if len(raw)>MAX_OUTER_BYTES or hashlib.sha256(raw).hexdigest()!=outer_sha:
            raise release.ReleaseError('invalid_archive','Downloaded artifact digest does not match its upload')
        release._zip_preflight(raw)
        files={}
        with zipfile.ZipFile(io.BytesIO(raw)) as source:
            if len(source.infolist())!=2:raise release.ReleaseError('invalid_archive','Artifact must contain one candidate pair')
            for entry in source.infolist():
                name=entry.filename;mode=entry.external_attr>>16
                if (not re.fullmatch(r'anvilyn-[A-Za-z0-9._-]+\.(?:tar\.gz|zip)(?:\.sha256)?',name)
                    or name in files or entry.is_dir() or stat.S_IFMT(mode) not in {0,stat.S_IFREG}
                    or entry.flag_bits&1 or entry.compress_type not in {zipfile.ZIP_STORED,zipfile.ZIP_DEFLATED}):
                    raise release.ReleaseError('invalid_archive','Artifact contains unexpected or unsafe entries')
                bound=1024 if name.endswith('.sha256') else release.MAX_ARCHIVE_BYTES
                if entry.file_size>bound:raise release.ReleaseError('invalid_archive','Artifact payload exceeds bound')
                with source.open(entry) as stream:data=stream.read(bound+1)
                if len(data)>bound:raise release.ReleaseError('invalid_archive','Artifact payload exceeds bound')
                files[name]=data
        archives=[name for name in files if not name.endswith('.sha256')]
        if len(archives)!=1:raise release.ReleaseError('invalid_archive','Artifact candidate pair is ambiguous')
        name=archives[0]
        if (hashlib.sha256(files[name]).hexdigest()!=archive_sha
            or files.get(name+'.sha256')!=(archive_sha+'  '+name+'\n').encode()):
            raise release.ReleaseError('invalid_archive','Artifact candidate or checksum differs from build output')
        destination.mkdir(parents=True,exist_ok=False)
        for name,data in files.items():
            with release._exclusive(destination/name) as output:output.write(data)
        return {'download_attempt':attempt+1,'outer_sha256':outer_sha,'archive_sha256':archive_sha}
    raise release.ReleaseError('invalid_input','Empty download retry budget')


def fetch_with_gh(gh,endpoint,scratch,attempt):
    """Trusted gh handles authenticated API redirects; token stays in env."""
    output=scratch/('download-'+str(attempt)+'.zip');errors=scratch/('download-'+str(attempt)+'.stderr')
    with release._exclusive(output) as stdout,release._exclusive(errors) as stderr:
        child=subprocess.Popen([gh,'api','--method','GET',endpoint],stdin=subprocess.DEVNULL,stdout=stdout,stderr=stderr)
        started=time.monotonic()
        try:
            while child.poll() is None:
                if time.monotonic()-started>45 or output.stat().st_size>MAX_OUTER_BYTES or errors.stat().st_size>65536:
                    raise release.ReleaseError('download_failed','Artifact request exceeded execution/output budget')
                time.sleep(0.05)
        finally:
            if child.poll() is None:child.kill();child.wait(timeout=5)
    if child.returncode:
        # gh emits HTTP status on stderr. Do not print its potentially sensitive
        # diagnostics or URLs, and never retry auth, network or checksum errors.
        message=release._read(errors,65536)
        if re.search(rb'\(HTTP 404\)\s*$',message):raise MissingArtifact()
        raise release.ReleaseError('download_failed','Authenticated artifact request failed')
    return release._read(output,MAX_OUTER_BYTES)


def main():
    try:
        repo=os.environ['GITHUB_REPOSITORY'];artifact=os.environ['ANVILYN_CANDIDATE_ARTIFACT_ID']
        outer=os.environ['ANVILYN_CANDIDATE_ARTIFACT_DIGEST'].removeprefix('sha256:')
        archive=os.environ['ANVILYN_CANDIDATE_ARCHIVE_SHA256']
        if not re.fullmatch(r'[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+',repo) or not re.fullmatch(r'[0-9]+',artifact) or not os.environ.get('GH_TOKEN'):
            raise release.ReleaseError('invalid_input','Missing trusted workflow artifact identity')
        root=Path(__file__).resolve().parents[1];gh=release._external_tool('gh',root)
        scratch=release._no_links(root/'work/native-artifact-download');scratch.mkdir(parents=True,exist_ok=False)
        count=0
        def fetch():
            nonlocal count
            count+=1
            return fetch_with_gh(gh,f'repos/{repo}/actions/artifacts/{artifact}/zip',scratch,count)
        report=download_pair(fetch,Path(os.environ['RUNNER_TEMP'])/'anvilyn-downloaded-candidate',outer,archive)
        report['artifact_id']=int(artifact)
        (root/'work/native-validation/artifact-download.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
        print(json.dumps(report,sort_keys=True));return 0
    except (release.ReleaseError,OSError,ValueError,KeyError,zipfile.BadZipFile,subprocess.SubprocessError):
        print('Exact artifact download/integrity verification failed',file=sys.stderr);return 1

if __name__=='__main__':sys.exit(main())
