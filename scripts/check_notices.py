#!/usr/bin/env python3
"""Verify locked notice coverage and referenced raw text; never grant legal approval."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

HEADER = re.compile(r'^===== ([0-9a-f]{16}) =====\r?\n', re.MULTILINE)
REFERENCE = re.compile(r'\[([0-9a-f]{16})\]')


def text_blocks(text):
    """Retain raw CRLF/EOF bytes; only legacy0–2 LF framing bytes may be removed."""
    headers = list(HEADER.finditer(text))
    if len(re.findall(r'^===== ', text, re.MULTILINE)) != len(headers):
        raise ValueError('Malformed notice block header')
    blocks = {}
    for index, header in enumerate(headers):
        identity = header[1]
        if identity in blocks:
            raise ValueError('Duplicate notice text identifier')
        body = text[header.end():headers[index + 1].start() if index + 1 < len(headers) else len(text)]
        matches = []
        for framing in range(3):
            if framing and not body.endswith('\n' * framing):
                continue
            raw = body[:-framing] if framing else body
            if raw.strip() and hashlib.sha256(raw.encode('utf-8')).hexdigest().startswith(identity):
                matches.append(raw)
        if len(matches) != 1:
            raise ValueError('Notice text digest or framing is invalid')
        blocks[identity] = matches[0]
    return blocks, text[:headers[0].start()] if headers else text


def inventory(metadata, text):
    packages = {(p['name'], p['version']) for p in metadata['packages']
                if (p.get('source') or '').startswith('registry+')}
    blocks, table = text_blocks(text)
    rows = {}
    used = set()
    gaps = []
    for line in table.splitlines():
        match = re.match(r'^([A-Za-z0-9_-]+) ([^ ]+) \| ([^|]+) \| (.*)$', line)
        if not match:
            continue
        identity = (match[1], match[2])
        if identity in rows:
            raise ValueError('Duplicate dependency notice row')
        rows[identity] = match[4]
    if set(rows) != packages:
        raise ValueError('Notice inventory does not match locked registry dependencies')
    for identity, value in rows.items():
        if value.startswith('no top-level notice'):
            if '[' in value or ']' in value:
                raise ValueError('Missing-text row cannot assert included text')
            gaps.append(' '.join(identity))
            continue
        references = REFERENCE.findall(value)
        remaining = REFERENCE.sub('', value)
        if not references or '[' in remaining or ']' in remaining or not remaining.strip():
            raise ValueError('Invalid or absent notice text reference')
        if any(reference not in blocks for reference in references):
            raise ValueError('Referenced notice text is absent')
        used.update(references)
    if used != set(blocks):
        raise ValueError('Unreferenced notice text block')
    return {'coverage_matches': True, 'registry_packages': len(packages),
            'notice_text_gaps': sorted(gaps), 'notice_text_blocks': len(blocks),
            'notice_text_integrity_verified': True, 'notice_text_complete': not gaps,
            'legal_approval': False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--metadata', type=Path, required=True)
    parser.add_argument('--notices', type=Path, default=Path('THIRD_PARTY_NOTICES.txt'))
    args = parser.parse_args()
    try:
        # read_text() would normalize CRLF and invalidate legitimate raw hashes.
        result = inventory(json.loads(args.metadata.read_text()), args.notices.read_bytes().decode('utf-8'))
        print(json.dumps(result, sort_keys=True))
        return 0 if result['notice_text_complete'] else 1
    except (OSError, ValueError, KeyError, TypeError):
        print('Dependency notice coverage/integrity failed; no license approval is implied', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
