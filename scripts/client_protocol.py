#!/usr/bin/env python3
"""Verification-only STDIO relay; record bounded allowlisted metadata, never content."""
import argparse
import json
from pathlib import Path
import signal
import subprocess
import sys
import threading
import uuid
import release

MAX_LINE_BYTES = 1024 * 1024
MAX_LOG_BYTES = 2 * 1024 * 1024
MAX_PENDING = 128
MAX_RECORDS = 2048
METHODS = {'initialize', 'notifications/initialized', 'server/discover', 'tools/list', 'tools/call',
           'resources/list', 'resources/read', 'prompts/list', 'prompts/get', 'ping', 'notifications/cancelled'}
TOOLS = {'project_inspect', 'project_tree', 'project_search', 'project_context', 'capabilities_list',
         'capabilities_inspect', 'skills_list', 'skills_validate', 'git_inspect', 'audit_recent'}
VERSIONS = {'2025-11-25', '2026-07-28', '2024-11-05', '2025-03-26', '2025-06-18'}
ERROR_CODES = {'permission_denied', 'invalid_input', 'audit_unavailable', 'not_found', 'internal_error'}


def unique_object(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError('Duplicate protocol field')
        value[key] = item
    return value


def reject_constant(value):
    raise ValueError('Nonstandard JSON constant')


class Observer:
    def __init__(self):
        self.pending = {}
        self.count = 0
        self.lock = threading.Lock()

    def observe(self, line, direction):
        with self.lock:
            return self._observe(line, direction)

    def _observe(self, line, direction):
        if direction not in {'request', 'response'} or len(line) > MAX_LINE_BYTES or self.count >= MAX_RECORDS:
            raise ValueError('Protocol observation limit')
        try:
            value = json.loads(line, object_pairs_hook=unique_object, parse_constant=reject_constant)
        except (ValueError, UnicodeError, RecursionError):
            raise ValueError('Invalid protocol record') from None
        if not isinstance(value, dict) or value.get('jsonrpc') != '2.0':
            raise ValueError('Protocol object required')
        self.count += 1
        if 'method' in value:
            method = value['method']
            params = value.get('params', {})
            if not isinstance(method, str) or not isinstance(params, dict):
                raise ValueError('Invalid protocol parameters')
            meta = params.get('_meta', {})
            if not isinstance(meta, dict):
                raise ValueError('Invalid protocol metadata')
            method = method if method in METHODS else 'other'
            record = {'direction': direction if direction == 'request' else 'notification', 'method': method}
            version = params.get('protocolVersion', meta.get('io.modelcontextprotocol/protocolVersion'))
            if version is not None:
                record['protocol_version'] = version if isinstance(version, str) and version in VERSIONS else 'other'
            if method == 'tools/call':
                tool = params.get('name')
                if not isinstance(tool, str):
                    raise ValueError('Invalid tool identity')
                record['tool'] = tool if tool in TOOLS else 'other'
            if 'id' in value:
                identity = self.identity(value['id'])
                if direction != 'request' or identity in self.pending or len(self.pending) >= MAX_PENDING:
                    raise ValueError('Ambiguous or excessive pending requests')
                self.pending[identity] = (method, record.get('tool'))
            return record
        if direction != 'response' or 'id' not in value:
            raise ValueError('Unmatched protocol response')
        if ('result' in value) == ('error' in value):
            raise ValueError('Ambiguous protocol response')
        identity = self.identity(value['id'])
        if identity not in self.pending:
            raise ValueError('Unmatched protocol response')
        method, tool = self.pending.pop(identity)
        result = value.get('result')
        record = {'direction': direction, 'method': method, 'has_result': isinstance(result, dict), 'has_error': 'error' in value}
        if tool is not None:
            record['tool'] = tool
        if isinstance(result, dict):
            version = result.get('protocolVersion')
            if version is not None:
                record['protocol_version'] = version if isinstance(version, str) and version in VERSIONS else 'other'
            if 'tools' in result:
                tools = result['tools']
                if not isinstance(tools, list) or len(tools) > 128 or any(not isinstance(t, dict) for t in tools):
                    raise ValueError('Invalid tool inventory')
                names = [t.get('name') for t in tools]
                record['tool_count'] = len(names)
                record['tools'] = sorted(n for n in names if isinstance(n, str) and n in TOOLS)
                record['expected_inventory'] = len(names) == len(TOOLS) and all(isinstance(n, str) for n in names) and set(names) == TOOLS
                record['all_read_only'] = bool(tools) and all(isinstance(t.get('annotations'), dict) and t['annotations'].get('readOnlyHint') is True for t in tools)
            if 'isError' in result:
                if type(result['isError']) is not bool:
                    raise ValueError('Invalid tool result status')
                record['tool_error'] = result['isError']
                content = result.get('structuredContent')
                error = content.get('error') if isinstance(content, dict) else None
                code = error.get('code') if isinstance(error, dict) else None
                if code is not None:
                    record['error_code'] = code if isinstance(code, str) and code in ERROR_CODES else 'other'
        return record

    def finish(self):
        with self.lock:
            if self.pending:
                raise ValueError('Incomplete protocol responses')

    @staticmethod
    def identity(value):
        if type(value) not in {int, str} or len(str(value)) > 128:
            raise ValueError('Invalid protocol correlation identity')
        return type(value).__name__, value


def open_log(path):
    path = release._no_links(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    return release._exclusive(release._no_links(path))


def open_session_log(directory):
    directory = release._no_links(directory)
    directory.mkdir(mode=0o700, parents=True, exist_ok=True)
    # Each transport creates an exclusive file; collisions fail without overwrite.
    return open_log(directory / ('session-' + uuid.uuid4().hex + '.jsonl'))


def relay(binary, config, log):
    observer = Observer()
    child = subprocess.Popen([str(binary), '--config', str(config), 'mcp'], stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=sys.stderr.buffer)
    failed = threading.Event()
    writing = threading.Lock()
    written = 0
    forwarding = None

    def record(value):
        nonlocal written
        data = (json.dumps(value, sort_keys=True, separators=(',', ':')) + '\n').encode()
        with writing:
            if written + len(data) > MAX_LOG_BYTES:
                raise ValueError('Observation output limit')
            log.write(data);log.flush();written += len(data)

    def fail():
        failed.set()
        try:
            record({'event': 'observation_failed'})
        except (OSError, ValueError):
            pass
        if child.poll() is None:
            child.terminate()

    def forward():
        try:
            while True:
                line = sys.stdin.buffer.readline(MAX_LINE_BYTES + 1)
                if not line:
                    break
                record(observer.observe(line, 'request'))
                child.stdin.write(line);child.stdin.flush()
        except (OSError, ValueError):
            fail()
        finally:
            try:
                child.stdin.close()
            except OSError:
                pass

    def stop(signum, frame):
        if child.poll() is None:
            child.send_signal(signum)

    previous_handlers = {}
    for name in ['SIGINT', 'SIGTERM']:
        signum = getattr(signal, name)
        previous_handlers[signum] = signal.signal(signum, stop)
    try:
        record({'event': 'server_started'})
        forwarding = threading.Thread(target=forward, daemon=True)
        forwarding.start()
        while True:
            line = child.stdout.readline(MAX_LINE_BYTES + 1)
            if not line:
                break
            record(observer.observe(line, 'response'))
            sys.stdout.buffer.write(line);sys.stdout.buffer.flush()
    except (OSError, ValueError):
        fail()
    finally:
        try:
            code = child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill();code = child.wait(timeout=5);failed.set()
        child.stdout.close()
        if forwarding is not None:
            forwarding.join(timeout=1)
        try:
            child.stdin.close()
        except OSError:
            fail()
        try:
            observer.finish()
            if forwarding is not None and forwarding.is_alive():
                raise ValueError('Incomplete input forwarding')
        except ValueError:
            fail()
        try:
            record({'event': 'server_exited', 'returncode': code})
        except (OSError, ValueError):
            failed.set()
    for signum, previous in previous_handlers.items():
        signal.signal(signum, previous)
    return 1 if failed.is_set() else code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--config', type=Path, required=True)
    logs = parser.add_mutually_exclusive_group(required=True)
    logs.add_argument('--log', type=Path)
    logs.add_argument('--log-directory', type=Path)
    args = parser.parse_args()
    try:
        binary = release._no_links(args.binary)
        release._read(args.config, release.MAX_DOCUMENT_BYTES)
        if not binary.is_file() or not binary.is_absolute():
            raise ValueError('Explicit binary required')
        with (open_session_log(args.log_directory) if args.log_directory is not None else open_log(args.log)) as log:
            return relay(binary, args.config, log)
    except (OSError, ValueError, release.ReleaseError):
        print('Client protocol observation failed; no compatibility conclusion is possible', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
