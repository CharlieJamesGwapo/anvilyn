#!/usr/bin/env python3
"""Read-only GitHub/local readiness snapshot; never grants release approval."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import quote

# Keep the existing inventory's reconciliation semantics in one place.
try:
    from check_notices import inventory
except ImportError:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from check_notices import inventory

REQUIRED_FILES = (
    'Cargo.lock', 'THIRD_PARTY_NOTICES.txt', 'LICENSE', 'SECURITY.md',
    'CODE_OF_CONDUCT.md', '.github/FUNDING.yml', 'docs/MAINTAINER_SETUP.md',
    'docs/LICENSE_REVIEW.md', 'docs/RELEASE_SIGNING.md', 'docs/CLIENT_VALIDATION.md',
    'docs/MAINTAINER_DECISIONS.md',
)
MANUAL_REVIEWS = (
    ('security_responders', 'Name security responders; verify their notifications and benign private reporting flow.'),
    ('conduct_contact', 'Provide an accountable private conduct contact and verify its recipient.'),
    ('branch_policy', 'Review effective required checks, bypasses, review requirements and administrator enforcement.'),
    ('license_review', 'Review notice provenance, selected license treatment and final target distributions; inventory is not legal approval.'),
    ('publisher_identity', 'Choose signer/provenance identity, verification policy and custody; obtain separate signing/publication authorization.'),
    ('external_security', 'Obtain independent security assurance appropriate to the intended release.'),
    ('client_acceptance', 'Review version-scoped acceptance evidence for the intended clients and platforms.'),
)


def validate_repository(repository):
    if not re.fullmatch(r'[A-Za-z0-9_-][A-Za-z0-9_.-]*/[A-Za-z0-9_-][A-Za-z0-9_.-]*', repository):
        raise ValueError('Invalid GitHub repository identity')


def api_get(endpoint, absent_protection=False):
    """Only a documented unprotected-branch response means absent protection."""
    result = subprocess.run(
        ['gh', 'api', '--hostname', 'github.com', '--method', 'GET', endpoint],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, timeout=30,
    )
    try:
        payload = json.loads(result.stdout)
    except (TypeError, ValueError):
        raise ValueError('GitHub returned unreadable evidence') from None
    if result.returncode:
        if (absent_protection and isinstance(payload, dict)
                and str(payload.get('status')) == '404'
                and payload.get('message') == 'Branch not protected'):
            return None
        # Never copy CLI diagnostics, headers, credentials or response bodies.
        raise ValueError('GitHub evidence is unavailable')
    return payload


def branch_rules(endpoint):
    rules = []
    for page in range(1, 11):
        batch = api_get(endpoint + '?per_page=100&page=' + str(page))
        if not isinstance(batch, list) or len(batch) > 100:
            raise ValueError('Malformed effective branch rules')
        rules.extend(batch)
        if len(batch) < 100:
            return rules
    raise ValueError('Effective rule pagination exceeds the snapshot budget')


def collect_remote(repository):
    validate_repository(repository)
    prefix = 'repos/' + repository
    repo = api_get(prefix)
    if not isinstance(repo, dict) or not isinstance(repo.get('default_branch'), str) or not repo['default_branch']:
        raise ValueError('Missing repository/default branch evidence')
    branch = quote(repo['default_branch'], safe='')
    return {
        'repository': repo,
        'branch': api_get(prefix + '/branches/' + branch),
        'private_reporting': api_get(prefix + '/private-vulnerability-reporting'),
        'rules': branch_rules(prefix + '/rules/branches/' + branch),
        'protection': api_get(prefix + '/branches/' + branch + '/protection', absent_protection=True),
    }


def locked_packages(text):
    """Read identity scalars from Cargo-generated package blocks, without Cargo execution.

    This deliberately accepts the generated lockfile's JSON-compatible identity
    strings only; unsupported syntax fails the inventory check, never a partial pass.
    """
    blocks = re.split(r'^\[\[package\]\]\s*$', text, flags=re.MULTILINE)[1:]
    packages = []
    if not blocks:
        raise ValueError('No locked packages')
    for block in blocks:
        package = {}
        for key in ('name', 'version', 'source'):
            values = re.findall(r'^' + key + r'\s*=\s*("[^\n]*")\s*$', block, flags=re.MULTILINE)
            if len(values) > 1 or (key != 'source' and len(values) != 1):
                raise ValueError('Unsupported package identity')
            if values:
                package[key] = json.loads(values[0])
                if not isinstance(package[key], str) or not package[key]:
                    raise ValueError('Invalid package identity')
        # A source assignment in unsupported syntax must not look like a workspace package.
        if re.search(r'^source\s*=', block, flags=re.MULTILINE) and 'source' not in package:
            raise ValueError('Unsupported package source')
        packages.append(package)
    return packages


def evaluate(repository, root, remote):
    validate_repository(repository)
    repo, branch = remote['repository'], remote['branch']
    private, rules, protection = remote['private_reporting'], remote['rules'], remote['protection']
    if (not isinstance(repo, dict) or str(repo.get('full_name', '')).lower() != repository.lower()
            or not isinstance(repo.get('default_branch'), str) or not repo['default_branch']
            or not isinstance(branch, dict) or branch.get('name') != repo['default_branch']
            or type(branch.get('protected')) is not bool
            or not isinstance(branch.get('commit'), dict)
            or not re.fullmatch(r'[a-fA-F0-9]{40}|[a-fA-F0-9]{64}', str(branch['commit'].get('sha', '')))
            or not isinstance(private, dict) or type(private.get('enabled')) is not bool
            or not isinstance(rules, list) or any(not isinstance(rule, dict) or not isinstance(rule.get('type'), str) for rule in rules)
            or (protection is not None and not isinstance(protection, dict))):
        raise ValueError('Incomplete or mismatched GitHub evidence')
    blockers = []
    def block(identity, detail):
        blockers.append({'id': identity, 'detail': detail})
    if not private['enabled']:
        block('private_reporting', 'GitHub private vulnerability reporting is disabled.')
    if not branch['protected'] and not rules and not protection:
        block('branch_controls', 'No protection or effective branch rules were observed on the default branch.')
    security = repo.get('security_and_analysis') or {}
    if not isinstance(security, dict):
        raise ValueError('Malformed security feature evidence')
    feature_states = {}
    for feature in ('secret_scanning', 'secret_scanning_push_protection'):
        state = security.get(feature)
        status = state.get('status', 'unknown') if isinstance(state, dict) else 'unknown'
        feature_states[feature] = status
        if status != 'enabled':
            block(feature, 'GitHub reports ' + status + '; enabled state has not been established.')
    files = {}
    contents = {}
    for name in REQUIRED_FILES:
        try:
            data = (root / name).read_bytes()
            contents[name] = data.decode('utf-8')
            files[name] = {'sha256': hashlib.sha256(data).hexdigest(), 'bytes': len(data)}
        except (OSError, UnicodeError):
            files[name] = {'available': False}
            block('local_file:' + name, 'Required local review input could not be read as UTF-8.')
    notice_gaps = None
    notice_summary = None
    if 'Cargo.lock' in contents and 'THIRD_PARTY_NOTICES.txt' in contents:
        try:
            notice_summary = inventory({'packages': locked_packages(contents['Cargo.lock'])}, contents['THIRD_PARTY_NOTICES.txt'])
            notice_gaps = notice_summary['notice_text_gaps']
            if notice_gaps:
                block('notice_text_gaps', 'Collected notice text is missing for: ' + ', '.join(notice_gaps))
        except (ValueError, KeyError, TypeError):
            block('notice_inventory', 'Locked registry dependencies or referenced notice-text integrity could not be verified.')
    funding = contents.get('.github/FUNDING.yml')
    funding_state = 'unavailable' if funding is None else (
        'active_entries_require_owner_verification' if any(line.strip() and not line.lstrip().startswith('#') for line in funding.splitlines()) else 'inactive')
    return {
        'schema_version': 1, 'repository': repo['full_name'], 'default_branch': repo['default_branch'],
        'remote_branch_sha': branch['commit']['sha'], 'local_files': files,
        'automated_checks_passed': not blockers, 'public_release_ready': False,
        'blockers': blockers,
        'observations': {'private_reporting_enabled': private['enabled'], 'branch_protected': branch['protected'],
                         'effective_rule_types': sorted({rule['type'] for rule in rules}),
                         'legacy_branch_protection_present': protection is not None,
                         'security_features': feature_states, 'funding': funding_state,
                         'notice_text_gaps': notice_gaps, 'notice_inventory': notice_summary, 'legal_approval': False},
        'manual_reviews': [{'id': identity, 'status': 'unreviewed', 'required_evidence': detail} for identity, detail in MANUAL_REVIEWS],
        'scope': 'Read-only technical snapshot; local file hashes do not assert a clean checkout or match to the remote revision. No settings or approval state changed.',
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repository', required=True)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args(argv)
    try:
        report = evaluate(args.repository, args.root.resolve(), collect_remote(args.repository))
        status = 0 if report['automated_checks_passed'] else 1
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError):
        report = {'schema_version': 1, 'automated_checks_passed': False, 'public_release_ready': False,
                  'blockers': [{'id': 'evidence_unavailable', 'detail': 'GitHub/local evidence was unavailable, invalid or mismatched; no readiness conclusion is possible.'}]}
        status = 2
    print(json.dumps(report, sort_keys=True, indent=2))
    return status


if __name__ == '__main__':
    sys.exit(main())
