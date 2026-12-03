"""Readiness checks must not turn missing evidence into release approval."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[1] / 'maintainer_readiness.py'


def load_checker():
    spec = importlib.util.spec_from_file_location('maintainer_readiness', SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class MaintainerReadinessTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.checker = load_checker() if SCRIPT.exists() else None

    def setUp(self):
        self.assertIsNotNone(self.checker, 'read-only maintainer readiness checker is not implemented')
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for name in self.checker.REQUIRED_FILES:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('review remains manual\n', encoding='utf-8')
        (self.root / 'Cargo.lock').write_text('version = 4\n\n[[package]]\nname = "one"\nversion = "1.0.0"\nsource = "registry+https://example.invalid/index"\n', encoding='utf-8')
        body = 'permission fixture\n'
        identity = hashlib.sha256(body.encode()).hexdigest()[:16]
        self.valid_notices = 'one 1.0.0 | MIT | LICENSE [' + identity + ']\n\n===== ' + identity + ' =====\n' + body + '\n\n'
        (self.root / 'THIRD_PARTY_NOTICES.txt').write_bytes(self.valid_notices.encode())
        (self.root / '.github/FUNDING.yml').write_text('# deliberately inactive\n', encoding='utf-8')
        self.remote = {
            'repository': {'full_name': 'CharlieJamesGwapo/anvilyn', 'default_branch': 'main', 'security_and_analysis': {
                'secret_scanning': {'status': 'enabled'}, 'secret_scanning_push_protection': {'status': 'enabled'}}},
            'branch': {'name': 'main', 'commit': {'sha': 'a' * 40}, 'protected': True},
            'private_reporting': {'enabled': True},
            'rules': [{'type': 'required_status_checks'}],
            'protection': {'required_status_checks': {'strict': True}},
        }

    def report(self):
        return self.checker.evaluate('CharlieJamesGwapo/anvilyn', self.root, self.remote)

    def test_complete_technical_snapshot_still_requires_human_decisions(self):
        report = self.report()
        self.assertEqual(report['blockers'], [])
        self.assertFalse(report['public_release_ready'])
        self.assertTrue(report['automated_checks_passed'])
        self.assertEqual({item['id'] for item in report['manual_reviews']}, {
            'security_responders', 'conduct_contact', 'branch_policy', 'license_review',
            'publisher_identity', 'external_security', 'client_acceptance'})
        self.assertEqual(len(report['local_files']['Cargo.lock']['sha256']), 64)
        self.assertEqual(report['observations']['funding'], 'inactive')

    def test_dangling_notice_reference_is_a_technical_readiness_blocker(self):
        (self.root / 'THIRD_PARTY_NOTICES.txt').write_bytes(b'one 1.0.0 | MIT | LICENSE [0123456789abcdef]\n')
        report = self.report()
        self.assertFalse(report['automated_checks_passed'])
        self.assertIn('notice_inventory', {item['id'] for item in report['blockers']})

    def test_verified_notice_summary_remains_distinct_from_manual_approval(self):
        report = self.report()
        notice = report['observations']['notice_inventory']
        self.assertTrue(notice['notice_text_complete'])
        self.assertTrue(notice['notice_text_integrity_verified'])
        self.assertEqual(notice['notice_text_blocks'], 1)
        self.assertFalse(report['public_release_ready'])
        self.assertTrue(all(item['status'] == 'unreviewed' for item in report['manual_reviews']))

    def test_disabled_private_reporting_and_unprotected_branch_block(self):
        self.remote['private_reporting']['enabled'] = False
        self.remote['branch']['protected'] = False
        self.remote['rules'] = []
        self.remote['protection'] = None
        report = self.report()
        self.assertFalse(report['automated_checks_passed'])
        self.assertEqual({item['id'] for item in report['blockers']}, {'private_reporting', 'branch_controls'})

    def test_rules_for_another_branch_cannot_substitute_for_effective_rules(self):
        self.remote['branch']['protected'] = False
        self.remote['rules'] = []
        self.remote['protection'] = None
        self.assertIn('branch_controls', {item['id'] for item in self.report()['blockers']})

    def test_missing_secret_state_is_unknown_and_does_not_pass(self):
        del self.remote['repository']['security_and_analysis']
        ids = {item['id'] for item in self.report()['blockers']}
        self.assertEqual(ids, {'secret_scanning', 'secret_scanning_push_protection'})

    def test_missing_notice_text_and_coverage_mismatch_block(self):
        notices = self.root / 'THIRD_PARTY_NOTICES.txt'
        notices.write_text('one 1.0.0 | MIT | no top-level notice file in crate archive\n', encoding='utf-8')
        report = self.report()
        self.assertEqual(report['observations']['notice_text_gaps'], ['one 1.0.0'])
        self.assertEqual({item['id'] for item in report['blockers']}, {'notice_text_gaps'})
        notices.write_text('two 1.0.0 | MIT | LICENSE [123]\n', encoding='utf-8')
        self.assertIn('notice_inventory', {item['id'] for item in self.report()['blockers']})

    def test_missing_required_document_and_active_funding_stay_visible(self):
        (self.root / 'SECURITY.md').unlink()
        (self.root / '.github/FUNDING.yml').write_text('github: someone\n', encoding='utf-8')
        report = self.report()
        self.assertIn('local_file:SECURITY.md', {item['id'] for item in report['blockers']})
        self.assertEqual(report['observations']['funding'], 'active_entries_require_owner_verification')

    def test_remote_identity_and_malformed_values_fail_closed(self):
        for key, value in [('repository', {'full_name': 'other/repo', 'default_branch': 'main'}),
                           ('private_reporting', {'enabled': 'true'}), ('rules', {}),
                           ('branch', {'name': 'main', 'commit': {'sha': 'bad'}, 'protected': True})]:
            with self.subTest(key=key):
                changed = copy.deepcopy(self.remote)
                changed[key] = value
                with self.assertRaises(ValueError):
                    self.checker.evaluate('CharlieJamesGwapo/anvilyn', self.root, changed)

    def test_collect_only_uses_explicit_get_and_keeps_absent_legacy_protection_distinct(self):
        payloads = [self.remote['repository'], self.remote['branch'], self.remote['private_reporting'], self.remote['rules']]
        calls = []
        def run(command, **kwargs):
            calls.append(command)
            self.assertEqual(command[:6], ['gh', 'api', '--hostname', 'github.com', '--method', 'GET'])
            if command[-1].endswith('/protection'):
                return subprocess.CompletedProcess(command, 1, json.dumps({'message': 'Branch not protected', 'status': '404'}), 'gh: Branch not protected (HTTP 404)')
            return subprocess.CompletedProcess(command, 0, json.dumps(payloads.pop(0)), '')
        with mock.patch.object(self.checker.subprocess, 'run', side_effect=run):
            collected = self.checker.collect_remote('CharlieJamesGwapo/anvilyn')
        self.assertIsNone(collected['protection'])
        self.assertEqual(collected['branch']['commit']['sha'], 'a' * 40)
        self.assertEqual(calls[3][-1], 'repos/CharlieJamesGwapo/anvilyn/rules/branches/main?per_page=100&page=1')

    def test_effective_rules_collects_later_pages_and_bounds_pagination(self):
        first_page = [{'type': 'required_status_checks'}] * 100
        def get(endpoint, **kwargs):
            if '/rules/branches/' in endpoint:
                return first_page if endpoint.endswith('&page=1') else [{'type': 'pull_request'}]
            if endpoint.endswith('/protection'):
                return self.remote['protection']
            if endpoint.endswith('/private-vulnerability-reporting'):
                return self.remote['private_reporting']
            if '/branches/' in endpoint:
                return self.remote['branch']
            return self.remote['repository']
        with mock.patch.object(self.checker, 'api_get', side_effect=get):
            collected = self.checker.collect_remote('CharlieJamesGwapo/anvilyn')
        self.assertEqual(len(collected['rules']), 101)
        self.assertEqual(collected['rules'][-1]['type'], 'pull_request')
        def never_ends(endpoint, **kwargs):
            return first_page if '/rules/branches/' in endpoint else get(endpoint, **kwargs)
        with mock.patch.object(self.checker, 'api_get', side_effect=never_ends):
            with self.assertRaises(ValueError):
                self.checker.collect_remote('CharlieJamesGwapo/anvilyn')

    def test_api_auth_errors_and_malformed_json_cannot_become_absent_controls(self):
        for response in [subprocess.CompletedProcess([], 1, '{"message":"Not Found","status":"404"}', 'token SECRET'),
                         subprocess.CompletedProcess([], 0, '<html>not JSON</html>', '')]:
            with self.subTest(response=response.returncode):
                with mock.patch.object(self.checker.subprocess, 'run', return_value=response):
                    with self.assertRaises(ValueError) as error:
                        self.checker.collect_remote('CharlieJamesGwapo/anvilyn')
                    self.assertNotIn('SECRET', str(error.exception))

    def test_generic_not_found_on_protection_remains_an_evidence_failure(self):
        response = subprocess.CompletedProcess([], 1, '{"message":"Not Found","status":"404"}', 'secret diagnostic')
        with mock.patch.object(self.checker.subprocess, 'run', return_value=response):
            with self.assertRaises(ValueError):
                self.checker.api_get('repos/owner/repo/branches/main/protection', absent_protection=True)

    def test_cli_zero_only_means_automated_checks_passed(self):
        with mock.patch.object(self.checker, 'collect_remote', return_value=self.remote), mock.patch('sys.stdout') as stdout:
            result = self.checker.main(['--repository', 'CharlieJamesGwapo/anvilyn', '--root', str(self.root)])
        report = json.loads(''.join(call.args[0] for call in stdout.write.call_args_list))
        self.assertEqual(result, 0)
        self.assertTrue(report['automated_checks_passed'])
        self.assertFalse(report['public_release_ready'])
        self.assertEqual(len(report['manual_reviews']), 7)

    def test_cli_current_blockers_exit_one_with_machine_readable_report(self):
        self.remote['private_reporting']['enabled'] = False
        with mock.patch.object(self.checker, 'collect_remote', return_value=self.remote), mock.patch('sys.stdout') as stdout:
            status = self.checker.main(['--repository', 'CharlieJamesGwapo/anvilyn', '--root', str(self.root)])
        report = json.loads(''.join(call.args[0] for call in stdout.write.call_args_list))
        self.assertEqual(status, 1)
        self.assertFalse(report['public_release_ready'])

    def test_cli_unavailable_api_exits_two_without_secrets(self):
        with mock.patch.object(self.checker, 'collect_remote', side_effect=ValueError('failed')), mock.patch('sys.stdout') as stdout:
            status = self.checker.main(['--repository', 'CharlieJamesGwapo/anvilyn', '--root', str(self.root)])
        report = json.loads(''.join(call.args[0] for call in stdout.write.call_args_list))
        self.assertEqual(status, 2)
        self.assertFalse(report['automated_checks_passed'])
        self.assertEqual(report['blockers'][0]['id'], 'evidence_unavailable')


if __name__ == '__main__':
    unittest.main()
