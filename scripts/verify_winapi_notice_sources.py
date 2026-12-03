#!/usr/bin/env python3
"""Offline, owner-invoked source-equivalence check; no extraction/execution/network."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import tarfile

NAMES = {'winapi-i686-pc-windows-gnu', 'winapi-x86_64-pc-windows-gnu'}
REPOSITORY = 'https://github.com/retep998/winapi-rs'
MAX_BYTES = 16 * 1024 * 1024


def read(path):
    if not path.is_file() or path.is_symlink():
        raise ValueError('Regular trusted input required')
    with path.open('rb') as stream:
        data = stream.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise ValueError('Input exceeds verification budget')
    return data


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git_blob(data):
    return hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()


def scalar(text, name):
    values = re.findall(r'^' + name + r'\s*=\s*("[^\n]*")\s*$', text, re.MULTILINE)
    if len(values) != 1:
        raise ValueError('Unsupported identity scalar')
    value = json.loads(values[0])
    if not isinstance(value, str):
        raise ValueError('Invalid identity scalar')
    return value


def verify(archives, tree_path, source, lockfile):
    manifest = json.loads(read(source / 'provenance.json'))
    tree = json.loads(read(tree_path))
    if (manifest['schema_version'] != 1 or manifest['repository'] != REPOSITORY
            or not re.fullmatch('[0-9a-f]{40}', manifest['source_equivalent_commit'])
            or tree.get('truncated') is not False or tree['sha'] != manifest['upstream_tree_sha1']
            or sha(json.dumps(tree, sort_keys=True, separators=(',', ':')).encode()) != manifest['canonical_tree_response_sha256']):
        raise ValueError('Pinned tree evidence mismatch')
    entries = {entry['path']: entry for entry in tree['tree']}
    if len(entries) != len(tree['tree']) or {p['name'] for p in manifest['packages']} != NAMES or len(manifest['packages']) != 2:
        raise ValueError('Ambiguous source inventory')
    if sha(read(source / 'source-members.json')) != manifest['source_members_sha256']:
        raise ValueError('Recorded member inventory changed')
    licenses = manifest['licenses']
    if len(licenses) != 2 or {item['path'] for item in licenses} != {'LICENSE-APACHE', 'LICENSE-MIT'}:
        raise ValueError('License evidence is incomplete')
    for item in licenses:
        data = read(source / item['path']);entry = entries[item['path']]
        if (len(data) != item['bytes'] or sha(data) != item['sha256']
                or git_blob(data) != item['git_blob_sha1'] or entry['sha'] != item['git_blob_sha1']
                or entry['type'] != 'blob' or entry['mode'] not in {'100644', '100755'}):
            raise ValueError('Raw license source mismatch')
    lock = read(lockfile).decode('utf-8')
    packages = []
    for package in manifest['packages']:
        name = package['name']
        if package['version'] != '0.4.0' or package['upstream_subdirectory'] not in {'i686', 'x86_64'}:
            raise ValueError('Unsupported package identity')
        blocks = [b for b in re.split(r'^\[\[package\]\]\s*$', lock, flags=re.MULTILINE)[1:]
                  if re.search(r'^name\s*=\s*' + re.escape(json.dumps(name)) + r'\s*$', b, re.MULTILINE)]
        if len(blocks) != 1 or scalar(blocks[0], 'version') != '0.4.0' or scalar(blocks[0], 'checksum') != package['crate_sha256']:
            raise ValueError('Cargo.lock identity/checksum mismatch')
        archive = archives / (name + '-0.4.0.crate')
        if sha(read(archive)) != package['crate_sha256']:
            raise ValueError('Published archive checksum mismatch')
        names = set();count = 0;total = 0;matched = 0
        with tarfile.open(archive, 'r:gz') as tar:
            for member in tar:
                prefix = name + '-0.4.0/'
                if not member.name.startswith(prefix):
                    raise ValueError('Unexpected archive prefix')
                path = member.name[len(prefix):]
                if (not member.isfile() or len(path) > 1024 or '\\' in path
                        or any(p in {'', '.', '..'} for p in path.split('/')) or path in names
                        or member.size > 4 * 1024 * 1024):
                    raise ValueError('Unsafe archive member')
                names.add(path);count += 1;total += member.size
                if count > 4096 or total > 128 * 1024 * 1024:
                    raise ValueError('Archive exceeds verification budget')
                stream = tar.extractfile(member)
                if stream is None:
                    raise ValueError('Unreadable archive member')
                data = stream.read(member.size + 1)
                if len(data) != member.size:
                    raise ValueError('Archive member size mismatch')
                if path in {'Cargo.toml', 'Cargo.toml.orig'}:
                    text = data.decode('utf-8')
                    expected = {'name': name, 'version': '0.4.0', 'license': 'MIT/Apache-2.0', 'repository': REPOSITORY}
                    if any(scalar(text, key) != value for key, value in expected.items()):
                        raise ValueError('Normalized/original manifest identity mismatch')
                if path == 'Cargo.toml':
                    continue
                upstream = package['upstream_subdirectory'] + '/' + ('Cargo.toml' if path == 'Cargo.toml.orig' else path)
                entry = entries[upstream]
                if entry['type'] != 'blob' or entry['mode'] not in {'100644', '100755'} or git_blob(data) != entry['sha']:
                    raise ValueError('Published member differs from pinned source')
                matched += 1
        if (count != package['member_count'] or matched != package['matched_original_members']
                or not {'Cargo.toml', 'Cargo.toml.orig'}.issubset(names)
                or names.intersection({'LICENSE-MIT', 'LICENSE-APACHE', '.cargo_vcs_info.json'})):
            raise ValueError('Published member inventory mismatch')
        packages.append({'name': name, 'version': '0.4.0', 'crate_sha256': package['crate_sha256'],
                         'member_count': count, 'matched_original_members': matched, 'normalized_manifest_identity_verified': True})
    return {'schema_version': 1, 'source_equivalent_commit': manifest['source_equivalent_commit'],
            'packages': packages, 'raw_licenses_verified': True,
            'unique_publishing_checkout_identified': False, 'legal_approval': False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archives', type=Path, required=True)
    parser.add_argument('--tree', type=Path, required=True)
    parser.add_argument('--source', type=Path, default=Path('docs/third-party/winapi-gnu-0.4.0'))
    parser.add_argument('--lockfile', type=Path, default=Path('Cargo.lock'))
    args = parser.parse_args()
    try:
        print(json.dumps(verify(args.archives, args.tree, args.source, args.lockfile), sort_keys=True))
        return 0
    except (OSError, ValueError, KeyError, TypeError, tarfile.TarError):
        print('Notice source verification failed; no legal approval is implied', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
