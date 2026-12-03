#!/usr/bin/env python3
"""Create and validate local ANVILYN candidates. Python 3.9+, standard library only.

No network/publishing. Verification executes nothing unless --smoke is explicit.
Generated files and extracted verification fixtures are retained on failure.
"""
import argparse
import hashlib
import gzip
import io
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import stat
import struct
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile
import zlib

MAX_PAYLOAD_BYTES = 128 * 1024 * 1024
MAX_ARCHIVE_BYTES = 64 * 1024 * 1024
MAX_DOCUMENT_BYTES = 2 * 1024 * 1024
MAX_MANIFEST_BYTES = 64 * 1024
MAX_MEMBERS = 64
PAYLOAD_FILES = (
    "LICENSE", "THIRD_PARTY_NOTICES.txt", "README.md", "CHANGELOG.md", "SECURITY.md",
    "CONTRIBUTING.md", "CODE_OF_CONDUCT.md", "ROADMAP.md", "TASKS.md", "IMPLEMENTATION_PLAN.md",
    "GOVERNANCE.md", "MAINTAINERS.md", "AUTHORS.md", "THIRD_PARTY_LICENSES.md", "THREAT_MODEL.md",
    "ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md", "docs/WINDOWS_AUDIT_SECURITY.md", "docs/MAINTAINER_READINESS.md",
    "ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md", "docs/CLI_REFERENCE.md",
    "examples/security-inspector/anvilyn.toml", "examples/security-inspector/README.md",
    "docs/DOCTOR.md", "examples/doctor/anvilyn.toml", "examples/doctor/README.md",
    "docs/POLICY_SIMULATION.md", "docs/TROUBLESHOOTING.md",
    "examples/policy-simulation/anvilyn.toml", "examples/policy-simulation/workflow.json", "examples/policy-simulation/README.md",
    "docs/ARCHITECTURE.md", "docs/SECURITY.md", "docs/INSTALLATION.md", "docs/CONFIGURATION.md",
    "docs/MCP.md", "docs/AGENT_INTEGRATION.md", "docs/RELEASE_CHECKLIST.md", "docs/RELEASE_VALIDATION.md",
    "examples/clients/codex.toml", "examples/clients/claude-code.json",
    "docs/CLIENT_VALIDATION.md", "docs/WORKFLOW_STRUCTURE.md", "docs/MAINTAINER_SETUP.md",
    "docs/ONBOARDING.md", "docs/CONTEXT_PLANNING.md", "examples/project-understanding/README.md",
    "examples/project-understanding/anvilyn.toml", "examples/project-understanding/package.json", "examples/project-understanding/src/index.js",
    "docs/LICENSE_REVIEW.md", "docs/RELEASE_SIGNING.md", "examples/clients/opencode-v1.json",
    "docs/MAINTAINER_DECISIONS.md", "docs/MAINTAINER_HANDOFF.md", "docs/CLIENT_TESTING.md",
    "docs/third-party/winapi-gnu-0.4.0/LICENSE-MIT", "docs/third-party/winapi-gnu-0.4.0/LICENSE-APACHE",
    "docs/third-party/winapi-gnu-0.4.0/provenance.json", "docs/third-party/winapi-gnu-0.4.0/source-members.json",
    "examples/clients/cursor.json", "examples/clients/gemini-cli.json", "examples/clients/opencode-v2.json",
)
IDENTITY_KEYS = {"version", "source_revision", "source_dirty", "os", "architecture", "cargo"}

class ReleaseError(Exception):
    def __init__(self, code, message):
        self.code, self.message = code, message
        super().__init__(message)


def _fail(code, message):
    raise ReleaseError(code, message)


def _no_links(path):
    """Check existing components; concurrent same-user replacement is not an OS sandbox."""
    path = Path(os.path.abspath(path))
    for item in [*reversed(path.parents), path]:
        try:
            metadata = item.lstat()
        except FileNotFoundError:
            continue
        if stat.S_ISLNK(metadata.st_mode) or (getattr(metadata, "st_file_attributes", 0) & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0)):
            _fail("unsafe_path", "Symbolic paths are not accepted")
        if item != path and not stat.S_ISDIR(metadata.st_mode):
            _fail("unsafe_path", "Input ancestors must be directories")
    return path


def _read(path, maximum):
    path = _no_links(path)
    flags = os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
    try:
        with os.fdopen(os.open(path, flags), "rb") as stream:
            metadata = os.fstat(stream.fileno())
            if not stat.S_ISREG(metadata.st_mode):
                _fail("unsafe_path", "Only regular input files are accepted")
            if metadata.st_size > maximum:
                _fail("invalid_input", "Input exceeds the supported size limit")
            data = stream.read(maximum + 1)
    except OSError:
        _fail("input_unavailable", "Required input is unavailable")
    if len(data) > maximum:
        _fail("invalid_input", "Input grew beyond its size limit")
    return data


def _identity(identity):
    if not isinstance(identity, dict) or set(identity) != IDENTITY_KEYS:
        _fail("invalid_input", "Invalid build identity schema")
    if not isinstance(identity["version"], str) or len(identity["version"]) > 64 or not re.fullmatch(r"\d+\.\d+\.\d+(?:-[A-Za-z0-9.-]+)?", identity["version"]):
        _fail("invalid_input", "Invalid release version")
    if not isinstance(identity["source_revision"], str) or not re.fullmatch(r"[a-f0-9]{40,64}", identity["source_revision"]):
        _fail("invalid_input", "Invalid source revision")
    if type(identity["source_dirty"]) is not bool:
        _fail("invalid_input", "Source state must be explicit")
    for key in ["os", "architecture"]:
        if not isinstance(identity[key], str) or not re.fullmatch(r"[a-z0-9_]{1,32}", identity[key]):
            _fail("invalid_input", "Invalid platform identity")
    if not isinstance(identity["cargo"], str) or not 1 <= len(identity["cargo"]) <= 128 or any(ord(c) < 32 for c in identity["cargo"]):
        _fail("invalid_input", "Invalid compiler metadata")
    return "anvilyn-{version}-{os}-{architecture}".format(**identity)


def _sha(data):
    return hashlib.sha256(data).hexdigest()


def _exclusive(path):
    try:
        return os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os, "O_BINARY", 0), 0o600), "wb")
    except FileExistsError:
        _fail("output_exists", "Existing candidate output will not be overwritten")
    except OSError:
        _fail("output_unavailable", "Candidate output cannot be created")


def package(root, binary, destination, identity, archive_format=None):
    prefix = _identity(identity)
    fmt = archive_format or ("zip" if identity["os"] == "windows" else "tar.gz")
    if fmt not in {"zip", "tar.gz"}:
        _fail("invalid_input", "Unsupported candidate format")
    root = _no_links(root)
    destination = _no_links(destination)
    binary_name = "anvilyn.exe" if identity["os"] == "windows" else "anvilyn"
    # Snapshot and validate everything before creating any output.
    files = {name: _read(root / name, MAX_DOCUMENT_BYTES) for name in PAYLOAD_FILES}
    files[binary_name] = _read(binary, MAX_PAYLOAD_BYTES)
    if sum(map(len, files.values())) > MAX_PAYLOAD_BYTES:
        _fail("invalid_input", "Candidate exceeds total byte limit")
    manifest = dict(identity, schema_version=1, product="ANVILYN",
                    payload_sha256={name: _sha(data) for name, data in files.items()})
    manifest_bytes = (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode()
    archive = destination / (prefix + "." + fmt)
    checksum = destination / (archive.name + ".sha256")
    if os.path.lexists(archive) or os.path.lexists(checksum):
        _fail("output_exists", "Existing candidate output will not be overwritten")
    destination.mkdir(parents=True, exist_ok=True)
    _no_links(destination)
    # Reserve both names exclusively; partial generated outputs are retained on errors.
    with _exclusive(checksum) as digest_file, _exclusive(archive) as archive_file:
        entries = dict(files, **{"BUILD-INFO.json": manifest_bytes})
        if fmt == "zip":
            with zipfile.ZipFile(archive_file, "w", compression=zipfile.ZIP_DEFLATED) as output:
                for name, data in entries.items():
                    item = zipfile.ZipInfo(prefix + "/" + name)
                    item.create_system = 3
                    item.external_attr = (stat.S_IFREG | (0o755 if name == binary_name else 0o644)) << 16
                    item.compress_type = zipfile.ZIP_DEFLATED
                    output.writestr(item, data)
        else:
            with tarfile.open(fileobj=archive_file, mode="w:gz", format=tarfile.USTAR_FORMAT) as output:
                for name, data in entries.items():
                    item = tarfile.TarInfo(prefix + "/" + name)
                    item.size = len(data)
                    item.mode = 0o755 if name == binary_name else 0o644
                    item.mtime = 0
                    output.addfile(item, io.BytesIO(data))
        archive_file.flush()
        os.fsync(archive_file.fileno())
        # Hash the bounded completed candidate through a separate read-only handle.
        digest = _sha(_read(archive, MAX_ARCHIVE_BYTES))
        digest_file.write((digest + "  " + archive.name + "\n").encode())
        digest_file.flush()
        os.fsync(digest_file.fileno())
    verify(archive, checksum)
    return {"archive": str(archive), "checksum": str(checksum), "sha256": digest,
            "source_revision": identity["source_revision"], "source_dirty": identity["source_dirty"]}


def _member_name(name):
    if not isinstance(name, str) or len(name) > 256 or any(ord(c) < 32 for c in name) or "\\" in name or ":" in name:
        _fail("invalid_archive", "Archive contains an unsafe member name")
    parts = name.split("/")
    if len(parts) < 2 or any(part in {"", ".", ".."} for part in parts) or PurePosixPath(name).is_absolute():
        _fail("invalid_archive", "Archive contains an unsafe member path")
    return parts[0], "/".join(parts[1:])


def _zip_preflight(raw):
    # Validate the small fixed-inventory central directory before ZipFile
    # allocates one ZipInfo per entry. ZIP64/multidisk are unnecessary here.
    end = raw.rfind(b"PK\x05\x06", max(0, len(raw) - 65557))
    if end < 0 or end + 22 > len(raw):
        _fail("invalid_archive", "ZIP end directory is missing")
    _, disk, directory_disk, disk_count, count, size, offset, comment = struct.unpack_from("<4s4H2IH", raw, end)
    if disk or directory_disk or count != disk_count or not 1 <= count <= MAX_MEMBERS or size > MAX_MEMBERS * 1024 or offset + size != end or end + 22 + comment != len(raw):
        _fail("invalid_archive", "ZIP directory exceeds supported bounds")
    position, found = offset, 0
    while position < end:
        if position + 46 > end or raw[position:position + 4] != b"PK\x01\x02":
            _fail("invalid_archive", "Invalid ZIP directory entry")
        name_size, extra_size, comment_size = struct.unpack_from("<3H", raw, position + 28)
        if not 1 <= name_size <= 256 or extra_size > 256 or comment_size > 256:
            _fail("invalid_archive", "ZIP metadata exceeds entry limits")
        position += 46 + name_size + extra_size + comment_size
        found += 1
        if found > MAX_MEMBERS or position > end:
            _fail("invalid_archive", "ZIP metadata exceeds directory limits")
    if position != end or found != count:
        _fail("invalid_archive", "ZIP directory count is inconsistent")


def _checked_contents(archive, checksum):
    archive = Path(archive)
    raw = _read(archive, MAX_ARCHIVE_BYTES)
    text = _read(checksum, 512)
    expected = (_sha(raw) + "  " + archive.name + "\n").encode()
    if text != expected:
        _fail("checksum_mismatch", "Candidate checksum does not match")
    files, seen, prefix, total = {}, set(), None, 0

    def add(name, size, mode, reader):
        nonlocal prefix, total
        current, relative = _member_name(name)
        if name.casefold() in seen or (prefix is not None and current != prefix):
            _fail("invalid_archive", "Duplicate members or multiple archive roots")
        seen.add(name.casefold())
        prefix = current
        if len(seen) > MAX_MEMBERS or size < 0 or size > MAX_PAYLOAD_BYTES or mode & 0o7022:
            _fail("invalid_archive", "Archive exceeds member bounds or safe modes")
        total += size
        if total > MAX_PAYLOAD_BYTES + MAX_MANIFEST_BYTES:
            _fail("invalid_archive", "Archive exceeds total byte limit")
        maximum = MAX_MANIFEST_BYTES if relative == "BUILD-INFO.json" else (MAX_PAYLOAD_BYTES if relative in {"anvilyn", "anvilyn.exe"} else MAX_DOCUMENT_BYTES)
        if size > maximum:
            _fail("invalid_archive", "Archive member exceeds its size limit")
        data = reader.read(size)
        if len(data) != size:
            _fail("invalid_archive", "Truncated archive member")
        files[relative] = (data, mode)

    try:
        if archive.name.endswith(".tar.gz"):
            # Bound decompression BEFORE tarfile can interpret a hidden PAX/GNU
            # header. Accept only our simple regular-file USTAR format.
            maximum = MAX_PAYLOAD_BYTES + MAX_MANIFEST_BYTES + MAX_MEMBERS * 512 + 10240
            with gzip.GzipFile(fileobj=io.BytesIO(raw)) as compressed:
                expanded = compressed.read(maximum + 1)
            if len(expanded) > maximum:
                _fail("invalid_archive", "Candidate decompression exceeds limit")
            offset, ended = 0, False
            stream = io.BytesIO(expanded)
            while offset + 512 <= len(expanded):
                block = expanded[offset:offset + 512]
                if block == bytes(512):
                    if len(expanded) - offset < 1024 or any(expanded[offset:]):
                        _fail("invalid_archive", "Invalid tar end padding")
                    ended = True
                    break
                entry = tarfile.TarInfo.frombuf(block, encoding="utf-8", errors="strict")
                if entry.type not in {tarfile.REGTYPE, tarfile.AREGTYPE}:
                    _fail("invalid_archive", "Tar extension headers, links and special entries are forbidden")
                if entry.size < 0 or entry.size > MAX_PAYLOAD_BYTES:
                    _fail("invalid_archive", "Tar member size exceeds limit")
                start = offset + 512
                end = start + entry.size
                if end > len(expanded):
                    _fail("invalid_archive", "Truncated tar payload")
                stream.seek(start)
                add(entry.name, entry.size, entry.mode, stream)
                offset = start + ((entry.size + 511) // 512) * 512
            if not ended:
                _fail("invalid_archive", "Tar end marker is missing")
        elif archive.name.endswith(".zip"):
            _zip_preflight(raw)
            with zipfile.ZipFile(io.BytesIO(raw)) as source:
                if len(source.infolist()) > MAX_MEMBERS:
                    _fail("invalid_archive", "Archive has too many entries")
                for entry in source.infolist():
                    mode = entry.external_attr >> 16
                    if entry.is_dir() or stat.S_IFMT(mode) not in {0, stat.S_IFREG} or entry.flag_bits & 1 or entry.compress_type not in {zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED}:
                        _fail("invalid_archive", "Archive links, encryption and special entries are forbidden")
                    with source.open(entry) as stream:
                        add(entry.filename, entry.file_size, mode & 0o7777, stream)
        else:
            _fail("invalid_archive", "Unsupported archive format")
        manifest = json.loads(files.get("BUILD-INFO.json", (b"", 0))[0])
        if set(manifest) != IDENTITY_KEYS | {"schema_version", "product", "payload_sha256"} or type(manifest["schema_version"]) is not int or manifest["schema_version"] != 1 or manifest["product"] != "ANVILYN":
            _fail("invalid_archive", "Invalid candidate metadata schema")
        identity = {key: manifest[key] for key in IDENTITY_KEYS}
        if _identity(identity) != prefix:
            _fail("invalid_archive", "Candidate identity does not match its root")
        binary_name = "anvilyn.exe" if identity["os"] == "windows" else "anvilyn"
        expected_names = set(PAYLOAD_FILES) | {binary_name}
        hashes = manifest["payload_sha256"]
        if not isinstance(hashes, dict) or set(hashes) != expected_names or set(files) != expected_names | {"BUILD-INFO.json"}:
            _fail("invalid_archive", "Candidate payload does not match its required inventory")
        if any(hashes[name] != _sha(files[name][0]) for name in expected_names):
            _fail("invalid_archive", "Candidate payload hash does not match")
        if not files[binary_name][1] & 0o100:
            _fail("invalid_archive", "Candidate executable permission is missing")
    except ReleaseError as error:
        if error.code == "invalid_archive":
            raise
        _fail("invalid_archive", "Invalid candidate metadata")
    except (ValueError, TypeError, KeyError, AttributeError, OSError, EOFError, tarfile.TarError, zipfile.BadZipFile, RuntimeError, zlib.error, OverflowError, struct.error):
        _fail("invalid_archive", "Candidate archive cannot be validated")
    return manifest, files


def verify(archive, checksum):
    return _checked_contents(archive, checksum)[0]


def _capture_size(stream):
    # Metadata inspection must not seek a cursor shared with a writing child.
    return os.fstat(stream.fileno()).st_size


def _smoke_command(binary, args, project, env, logs):
    with (logs / (args[-1] + ".stdout")).open("wb") as stdout, (logs / (args[-1] + ".stderr")).open("wb") as stderr:
        with subprocess.Popen([str(binary), *args], cwd=project, env=env, stdout=stdout, stderr=stderr, stdin=subprocess.DEVNULL) as child:
            started = time.monotonic()
            while child.poll() is None:
                if time.monotonic() - started > 10 or max(_capture_size(stdout), _capture_size(stderr)) > MAX_DOCUMENT_BYTES:
                    child.kill(); child.wait()
                    _fail("smoke_failed", "Candidate command exceeded validation limits")
                time.sleep(0.01)
            if child.returncode:
                _fail("smoke_failed", "Candidate command failed")
    return _read(logs / (args[-1] + ".stdout"), MAX_DOCUMENT_BYTES)


def smoke(archive, checksum, work_directory):
    manifest, files = _checked_contents(archive, checksum)
    current_os = {"darwin": "macos", "linux": "linux", "win32": "windows"}.get(sys.platform, "unknown")
    current_arch = {"aarch64": "arm64", "AMD64": "x86_64"}.get(platform.machine(), platform.machine().lower())
    if (manifest["os"], manifest["architecture"]) != (current_os, current_arch):
        _fail("invalid_input", "Smoke execution requires the candidate's native platform")
    work_directory = _no_links(work_directory)
    work_directory.mkdir(parents=True, exist_ok=True)
    extracted = Path(tempfile.mkdtemp(prefix="anvilyn-verify-", dir=work_directory))
    for relative, (data, mode) in files.items():
        path = extracted / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        with _exclusive(path) as output:
            output.write(data)
        path.chmod(mode & 0o755)
    binary = extracted / ("anvilyn.exe" if current_os == "windows" else "anvilyn")
    project = extracted / "fixture-project"; project.mkdir()
    logs = extracted / "smoke-logs"; logs.mkdir()
    (project / "Cargo.toml").write_text('[package]\nname="release-acceptance"\nversion="0.1.0"\n')
    env = {key: os.environ[key] for key in ["PATH", "SystemRoot", "WINDIR", "TEMP", "TMP", "TMPDIR"] if key in os.environ}
    version = _smoke_command(binary, ["--version"], project, env, logs).decode().strip()
    if version != "anvilyn " + manifest["version"]:
        _fail("smoke_failed", "Executable version does not match candidate metadata")
    try:
        doctor = json.loads(_smoke_command(binary, ["--json", "doctor"], project, env, logs))
        if doctor["health"]["ready"] is not True:
            _fail("smoke_failed", "Candidate runtime is not ready")
    except (ValueError, KeyError, TypeError):
        _fail("smoke_failed", "Candidate doctor output is invalid")
    protocol = _protocol_smoke(binary, project, env, logs)
    return dict(protocol, verified=True, version=version, doctor_ready=True,
                retained_fixture=str(extracted), scope="native version, runtime initialization and legacy MCP acceptance")


def _protocol_smoke(binary, project, env, logs):
    sentinel = "ANVILYN_RELEASE_FAKE_CREDENTIAL_451a"
    (project / ".env").write_text("TOKEN=" + sentinel + "\n")
    env = dict(env, ANVILYN_RELEASE_FAKE_CREDENTIAL=sentinel)
    output_path, error_path = logs / "mcp.stdout", logs / "mcp.stderr"
    with output_path.open("wb") as stdout, error_path.open("wb") as stderr:
        child = subprocess.Popen([str(binary), "--verbose", "mcp"], cwd=project, env=env,
                                 stdin=subprocess.PIPE, stdout=stdout, stderr=stderr)
        try:
            def send(message):
                child.stdin.write((json.dumps(message) + "\n").encode())
                child.stdin.flush()

            def request(identifier, method, params):
                send({"jsonrpc": "2.0", "id": identifier, "method": method, "params": params})
                started = time.monotonic()
                while time.monotonic() - started < 10:
                    if max(_capture_size(stdout), _capture_size(stderr)) > MAX_DOCUMENT_BYTES:
                        _fail("smoke_failed", "Candidate protocol output exceeded limit")
                    data = _read(output_path, MAX_DOCUMENT_BYTES)
                    complete = data[:data.rfind(b"\n") + 1]
                    for line in complete.splitlines():
                        reply = json.loads(line)
                        if not isinstance(reply, dict):
                            _fail("smoke_failed", "Non-protocol output on stdout")
                        if reply.get("id") == identifier:
                            return reply
                    if child.poll() is not None:
                        break
                    time.sleep(0.01)
                _fail("smoke_failed", "Candidate protocol request timed out")

            response = request(1, "initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                                                "clientInfo": {"name": "anvilyn-release-validation", "version": "1"}})
            if not isinstance(response.get("result", {}).get("capabilities", {}).get("tools"), dict):
                _fail("smoke_failed", "Candidate initialization did not advertise tools")
            send({"jsonrpc": "2.0", "method": "notifications/initialized"})
            tools = request(2, "tools/list", {})["result"]["tools"]
            expected_tools = {"project_inspect", "project_tree", "project_search", "project_context", "capabilities_list", "capabilities_inspect", "skills_list", "skills_validate", "git_inspect", "audit_recent"}
            if len(tools) != 10 or {tool["name"] for tool in tools} != expected_tools or any(tool.get("annotations", {}).get("readOnlyHint") is not True for tool in tools):
                _fail("smoke_failed", "Candidate read-only tool ceiling changed")
            allowed = request(3, "tools/call", {"name": "project_inspect", "arguments": {}})
            denied = request(4, "tools/call", {"name": "project_tree", "arguments": {"path": "../"}})
            searched = request(5, "tools/call", {"name": "project_search", "arguments": {"query": sentinel}})
            if allowed["result"]["isError"] is not False or denied["result"]["isError"] is not True:
                _fail("smoke_failed", "Candidate authorization smoke failed")
            if searched["result"]["isError"] is not False or sentinel in json.dumps(searched):
                _fail("smoke_failed", "Candidate exposed synthetic excluded content")
            child.stdin.close()
            if child.wait(timeout=10) != 0:
                _fail("smoke_failed", "Candidate did not exit cleanly after EOF")
            for path in [output_path, error_path, project / ".anvilyn/audit.jsonl"]:
                if sentinel.encode() in _read(path, MAX_DOCUMENT_BYTES):
                    _fail("smoke_failed", "Synthetic credential appeared in candidate output or audit")
        except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.TimeoutExpired):
            _fail("smoke_failed", "Candidate protocol smoke failed")
        finally:
            if child.stdin and not child.stdin.closed:
                child.stdin.close()
            if child.poll() is None:
                child.kill()
                child.wait(timeout=5)
    return {"mcp_tools": 10, "path_denial": True, "synthetic_credentials_excluded": True,
            "protocol": "2025-11-25", "eof_exit": "clean"}


def _run_metadata(command, root, env=None, timeout=15):
    # Limit collection while the command is running, rather than after an
    # unbounded communicate()/capture_output allocation.
    try:
        with tempfile.TemporaryFile() as stdout:
            with subprocess.Popen(command, cwd=root, env=env, stdout=stdout, stderr=subprocess.DEVNULL,
                                  stdin=subprocess.DEVNULL) as child:
                started = time.monotonic()
                while child.poll() is None:
                    if time.monotonic() - started > timeout or _capture_size(stdout) > MAX_DOCUMENT_BYTES:
                        child.kill(); child.wait()
                        _fail("input_unavailable", "Build metadata command exceeded limits")
                    time.sleep(0.01)
                if child.returncode or _capture_size(stdout) > MAX_DOCUMENT_BYTES:
                    _fail("input_unavailable", "Build metadata could not be read within limits")
            stdout.seek(0)
            return stdout.read(MAX_DOCUMENT_BYTES)
    except OSError:
        _fail("input_unavailable", "Build metadata command is unavailable")


def _external_tool(value, root, explicit_path=False):
    if explicit_path and ("/" in value or "\\" in value or Path(value).is_absolute()):
        candidate = Path(os.path.abspath(value))
        if candidate.is_file():
            return str(candidate)
        _fail("input_unavailable", "Owner-selected build tool is unavailable")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+", value):
        _fail("invalid_input", "Invalid build tool name")
    for directory in [*os.get_exec_path(), "/usr/bin"]:
        if not Path(directory).is_absolute():
            continue
        name = value + ".exe" if os.name == "nt" and not value.lower().endswith(".exe") else value
        lexical = Path(os.path.abspath(Path(directory) / name))
        resolved_directory = Path(directory).resolve()
        candidate = lexical.resolve()
        if root == lexical or root in lexical.parents or root == resolved_directory or root in resolved_directory.parents:
            continue
        if candidate.is_file() and root != candidate and root not in candidate.parents:
            if os.name != "posix" or candidate.stat().st_mode & 0o111:
                # Rustup and other multicall proxies dispatch on argv[0].
                # Validate the target, execute the original absolute alias.
                return str(lexical)
    _fail("input_unavailable", "External build tool is unavailable")


def _metadata_environment(root):
    env = {key: os.environ[key] for key in ["SystemRoot", "WINDIR", "TEMP", "TMP", "TMPDIR", "CARGO_HOME", "RUSTUP_HOME"] if key in os.environ}
    directories = []
    for entry in os.get_exec_path():
        if Path(entry).is_absolute():
            candidate = Path(entry).resolve()
            if root != candidate and root not in candidate.parents:
                directories.append(str(candidate))
    env["PATH"] = os.pathsep.join(directories)
    env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull,
               GIT_OPTIONAL_LOCKS="0", GIT_NO_LAZY_FETCH="1", GIT_ALLOW_PROTOCOL="", GIT_TERMINAL_PROMPT="0")
    return env


def build_identity(root, cargo):
    root = _no_links(root)
    cargo = _external_tool(str(cargo), root, explicit_path=True)
    env = _metadata_environment(root)
    try:
        metadata = json.loads(_run_metadata([cargo, "metadata", "--format-version", "1", "--no-deps", "--locked", "--offline"], root, env))
        version = next(item["version"] for item in metadata["packages"] if item["name"] == "anvilyn-cli")
    except (ValueError, KeyError, StopIteration, TypeError):
        _fail("input_unavailable", "ANVILYN workspace metadata is unavailable")
    # Metadata-only Git commands do not run status/diff clean filters or hooks.
    git = _external_tool("git", root)
    prefix = [git, "-c", "core.fsmonitor=false"]
    revision = _run_metadata(prefix + ["rev-parse", "HEAD"], root, env).decode().strip()
    tree = _run_metadata(prefix + ["ls-tree", "-r", "--full-tree", "-z", "HEAD"], root, env)
    tracked = _run_metadata(prefix + ["ls-files", "--stage", "-z"], root, env)
    untracked = _run_metadata(prefix + ["ls-files", "--others", "--exclude-standard", "-z"], root, env)
    committed, dirty, total = {}, bool(untracked), 0
    for row in tree.split(b"\0"):
        if not row: continue
        details, name = row.split(b"\t", 1)
        mode, kind, oid = details.split()
        relative = name.decode("utf-8")
        committed[name] = (mode, oid)
        if kind != b"blob" or mode not in {b"100644", b"100755"}:
            dirty = True; continue
        if PurePosixPath(relative).is_absolute() or ".." in PurePosixPath(relative).parts or "\\" in relative or ":" in relative:
            _fail("unsafe_path", "Unsafe tracked source path")
        try:
            data = _read(root / relative, MAX_DOCUMENT_BYTES)
        except ReleaseError:
            dirty = True; continue
        total += len(data)
        if total > MAX_PAYLOAD_BYTES:
            _fail("invalid_input", "Source inventory exceeds verification limit")
        digest = hashlib.sha256 if len(oid) == 64 else hashlib.sha1
        actual = digest(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest().encode()
        dirty |= actual != oid
        if os.name == "posix":
            dirty |= bool((root / relative).stat().st_mode & 0o111) != (mode == b"100755")
    index = {}
    for row in tracked.split(b"\0"):
        if not row: continue
        details, name = row.split(b"\t", 1)
        mode, oid, stage = details.split()
        if stage != b"0" or name in index:
            dirty = True
        index[name] = (mode, oid)
    dirty |= committed != index
    identity = {"version": version, "source_revision": revision, "source_dirty": bool(dirty),
                "os": {"darwin": "macos", "win32": "windows", "linux": "linux"}.get(sys.platform, "unknown"),
                "architecture": {"aarch64": "arm64", "AMD64": "x86_64"}.get(platform.machine(), platform.machine().lower()),
                "cargo": _run_metadata([cargo, "--version"], root, env).decode().strip()}
    _identity(identity)
    return identity


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    create = commands.add_parser("package", help="Package a locally built executable without overwriting candidates")
    create.add_argument("--root", type=Path, default=Path.cwd())
    create.add_argument("--binary", type=Path)
    create.add_argument("--output", type=Path, default=Path("dist"))
    create.add_argument("--cargo", default="cargo")
    check = commands.add_parser("verify", help="Validate candidate integrity and inventory; default executes nothing")
    check.add_argument("archive", type=Path)
    check.add_argument("--checksum", type=Path)
    check.add_argument("--smoke", action="store_true", help="Explicitly execute the validated native candidate version/doctor")
    check.add_argument("--work-directory", type=Path, default=Path("work/release-validation"))
    args = parser.parse_args()
    try:
        if args.command == "package":
            identity = build_identity(args.root, args.cargo)
            binary = args.binary or args.root / "target/release" / ("anvilyn.exe" if os.name == "nt" else "anvilyn")
            result = package(args.root, binary, args.output, identity)
        else:
            checksum = args.checksum or args.archive.with_name(args.archive.name + ".sha256")
            result = smoke(args.archive, checksum, args.work_directory) if args.smoke else dict(verified=True, manifest=verify(args.archive, checksum), executed=False)
        print(json.dumps(result, sort_keys=True))
        return 0
    except ReleaseError as error:
        print(json.dumps({"error": {"code": error.code, "message": error.message}}), file=sys.stderr)
        return 1
    except (OSError, ValueError, UnicodeError):
        print(json.dumps({"error": {"code": "operation_failed", "message": "Candidate operation failed; generated outputs retained"}}), file=sys.stderr)
        return 1

if __name__ == "__main__":
    sys.exit(main())
