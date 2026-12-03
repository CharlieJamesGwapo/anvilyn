#!/usr/bin/env python3
"""Validate a downloaded candidate on its host; never substitute compilation for execution."""
import argparse
import errno
import json
import os
from pathlib import Path
import platform
import re
import stat
import subprocess
import sys
import time

try:
    import tomllib
except ImportError:
    tomllib = None  # Python3.9/3.10: native syntax check explicitly unavailable.

import release
from audit_verification import require_report as _require_audit_verification


OS_NAMES = {"linux": "linux", "win32": "windows", "darwin": "macos"}
EXPECTED_TOOLS = {"project_inspect", "project_tree", "project_search", "project_context", "capabilities_list", "capabilities_inspect", "skills_list", "skills_validate", "git_inspect", "audit_recent"}


def runner_context(expected_os, allow_local=False, environment=None, host_platform=None):
    env = os.environ if environment is None else environment
    actual = OS_NAMES.get(sys.platform if host_platform is None else host_platform, "unsupported")
    if expected_os != actual:
        raise release.ReleaseError("platform_mismatch", "Requested OS does not match the executing host")
    result = {"actual_os": actual, "platform_version": platform.release(), "machine": platform.machine(),
              "python": platform.python_version(), "execution_kind": "local_calibration", "native_github_execution": False}
    if allow_local:
        return result
    if env.get("GITHUB_ACTIONS") != "true" or env.get("RUNNER_ENVIRONMENT") != "github-hosted" or env.get("RUNNER_OS", "").lower() != actual:
        raise release.ReleaseError("runner_required", "A matching GitHub-hosted runner is required")
    for key in ["GITHUB_RUN_ID", "GITHUB_RUN_ATTEMPT"]:
        if not re.fullmatch(r"[0-9]+", env.get(key, "")):
            raise release.ReleaseError("runner_required", "Actual workflow run identity is missing")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", env.get("GITHUB_REPOSITORY", "")) or not env.get("GITHUB_JOB") or not re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}", env.get("GITHUB_SHA", "")):
        raise release.ReleaseError("runner_required", "Workflow repository/job/source identity is missing")
    result.update(execution_kind="github_hosted", github_hosted_context=True,
                  runner_os=env["RUNNER_OS"], runner_arch=env.get("RUNNER_ARCH"), runner_name=env.get("RUNNER_NAME"),
                  run_id=env["GITHUB_RUN_ID"], run_attempt=env["GITHUB_RUN_ATTEMPT"], job=env["GITHUB_JOB"],
                  repository=env["GITHUB_REPOSITORY"], source_sha=env["GITHUB_SHA"],
                  image_os=env.get("ImageOS"), image_version=env.get("ImageVersion"),
                  run_url="https://github.com/"+env["GITHUB_REPOSITORY"]+"/actions/runs/"+env["GITHUB_RUN_ID"])
    return result


def validate_candidate(directory, expected_sha256, expected_source_sha):
    if not re.fullmatch(r"[a-f0-9]{64}", expected_sha256) or not re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}", expected_source_sha):
        raise release.ReleaseError("invalid_input", "Expected artifact/source identity is invalid")
    directory = release._no_links(directory)
    entries = list(directory.iterdir())
    archives = [p for p in entries if p.name.endswith((".tar.gz", ".zip"))]
    if len(archives) != 1 or len(entries) != 2:
        raise release.ReleaseError("candidate_missing", "Expected exactly one downloaded archive and checksum")
    archive = archives[0]; checksum = archive.with_name(archive.name+".sha256")
    if not checksum.is_file():
        raise release.ReleaseError("candidate_missing", "Downloaded checksum is missing")
    actual = release._sha(release._read(archive, release.MAX_ARCHIVE_BYTES))
    if actual != expected_sha256:
        raise release.ReleaseError("artifact_mismatch", "Download does not match the builder's archive digest")
    manifest = release.verify(archive, checksum)
    if manifest["source_revision"] != expected_source_sha:
        raise release.ReleaseError("source_mismatch", "Downloaded candidate source does not match the requested revision")
    return {"archive": archive, "checksum": checksum, "sha256": actual, "manifest": manifest}


class Session:
    """Bounded actual STDIO requests against only the extracted candidate."""
    def __init__(self, binary, project, config, env, logs, prefix):
        self.out_path=logs/(prefix+".stdout"); self.err_path=logs/(prefix+".stderr")
        self.out=self.out_path.open("wb"); self.err=self.err_path.open("wb")
        self.child=subprocess.Popen([str(binary),"--config",str(config),"mcp"],cwd=project,env=env,stdin=subprocess.PIPE,stdout=self.out,stderr=self.err)
        self.identifier=0
    def request(self, method, params):
        self.identifier+=1
        self.child.stdin.write((json.dumps({"jsonrpc":"2.0","id":self.identifier,"method":method,"params":params})+"\n").encode());self.child.stdin.flush()
        start=time.monotonic()
        while time.monotonic()-start<10:
            if max(release._capture_size(self.out),release._capture_size(self.err))>release.MAX_DOCUMENT_BYTES:
                raise release.ReleaseError("execution_failed","MCP output exceeded bound")
            data=release._read(self.out_path,release.MAX_DOCUMENT_BYTES)
            for line in data[:data.rfind(b"\n")+1].splitlines():
                reply=json.loads(line)
                if isinstance(reply,dict) and reply.get("id")==self.identifier:return reply
            if self.child.poll() is not None:break
            time.sleep(0.01)
        raise release.ReleaseError("execution_failed","MCP request failed or timed out")
    def initialize(self):
        result=self.request("initialize",{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"anvilyn-native-validation","version":"1"}})
        if not isinstance(result.get("result",{}).get("capabilities",{}).get("tools"),dict):
            raise release.ReleaseError("execution_failed","MCP initialization did not advertise tools")
        self.child.stdin.write(b'{"jsonrpc":"2.0","method":"notifications/initialized"}\n');self.child.stdin.flush()
    def close(self, success=False):
        if self.child.stdin and not self.child.stdin.closed:self.child.stdin.close()
        try:
            code=self.child.wait(timeout=10 if success else 1)
        except subprocess.TimeoutExpired:
            self.child.kill();self.child.wait(timeout=5)
            if success:raise release.ReleaseError("execution_failed","Runtime did not shut down after EOF")
        finally:
            self.out.close();self.err.close()
        if success and code!=0:raise release.ReleaseError("execution_failed","Runtime exited unsuccessfully")


def _execute(binary,args,project,env,logs,label,commands,success=True):
    stdout_path=logs/(label+".stdout");stderr_path=logs/(label+".stderr")
    with stdout_path.open("wb") as stdout,stderr_path.open("wb") as stderr:
        with subprocess.Popen([str(binary),*args],cwd=project,env=env,stdin=subprocess.DEVNULL,stdout=stdout,stderr=stderr) as child:
            start=time.monotonic()
            while child.poll() is None:
                if time.monotonic()-start>15 or max(release._capture_size(stdout),release._capture_size(stderr))>release.MAX_DOCUMENT_BYTES:
                    child.kill();child.wait(timeout=5)
                    raise release.ReleaseError("execution_failed","Native CLI exceeded execution bounds")
                time.sleep(0.01)
            commands.append({"case":label,"arguments":list(map(str,args)),"exit_code":child.returncode,
                             "stdout_log":str(stdout_path),"stderr_log":str(stderr_path)})
            if (child.returncode==0)!=success:
                raise release.ReleaseError("execution_failed","Native CLI returned an unexpected status")
    return release._read(stdout_path,release.MAX_DOCUMENT_BYTES)


def _denied(response):
    result=response.get("result",{})
    return result.get("isError") is True and result.get("structuredContent",{}).get("error",{}).get("code") in {"permission_denied","invalid_input"}


def _validate_windows_acl(value):
    """Independently check Get-Acl output against the runtime's exact policy."""
    if not isinstance(value,dict):
        raise release.ReleaseError("execution_failed","Windows audit ACL evidence is malformed")
    sid=value.get("current_user_sid")
    rules=value.get("rules")
    if (not isinstance(sid,str) or not re.fullmatch(r"S-\d+(?:-\d+)+",sid)
            or value.get("owner_sid")!=sid or value.get("protected") is not True
            or not isinstance(rules,list) or len(rules)!=1):
        raise release.ReleaseError("execution_failed","Windows audit owner/DACL protection does not meet policy")
    ace=rules[0]
    if (not isinstance(ace,dict) or ace.get("sid")!=sid or ace.get("mask")!=0x001f01ff
            or ace.get("type")!="Allow" or ace.get("inherited") is not False
            or ace.get("inheritance")!=0 or ace.get("propagation")!=0):
        raise release.ReleaseError("execution_failed","Windows audit ACE does not meet the owner-only policy")


def _permissions(project,env,file_name="audit.jsonl"):
    directory=project/".anvilyn";file=directory/file_name
    if os.name!="nt":
        modes={"directory":stat.S_IMODE(directory.stat().st_mode),"file":stat.S_IMODE(file.stat().st_mode)}
        if modes!={"directory":0o700,"file":0o600}:raise release.ReleaseError("execution_failed","Audit file/directory modes are not private")
        return {"status":"passed","unix_modes":{"directory":"0700","file":"0600"}}
    shell=Path(env["SystemRoot"])/"System32/WindowsPowerShell/v1.0/powershell.exe"
    ps="[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false);$ErrorActionPreference='Stop';$a=Get-Acl -LiteralPath $env:ANVILYN_ACL_TARGET; [pscustomobject]@{owner=$a.Owner;owner_sid=$a.GetOwner([System.Security.Principal.SecurityIdentifier]).Value;current_user_sid=[System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value;protected=$a.AreAccessRulesProtected;rules=@($a.GetAccessRules($true,$true,[System.Security.Principal.SecurityIdentifier]) | ForEach-Object {[pscustomobject]@{sid=$_.IdentityReference.Value;mask=[int]$_.FileSystemRights;type=$_.AccessControlType.ToString();inherited=$_.IsInherited;inheritance=[int]$_.InheritanceFlags;propagation=[int]$_.PropagationFlags}})} | ConvertTo-Json -Depth 5 -Compress"
    observations={}
    for label,path in [("directory",directory),("file",file)]:
        # Cold Windows PowerShell/module startup can exceed the short metadata
        # budget. Keep observation mandatory, bounded and independently labelled.
        try:
            raw=release._run_metadata([str(shell),"-NoLogo","-NoProfile","-NonInteractive","-Command",ps],project,dict(env,ANVILYN_ACL_TARGET=str(path)),timeout=60)
        except release.ReleaseError:
            raise release.ReleaseError("execution_failed","Windows ACL observation failed within its 60-second bound") from None
        value=json.loads(raw.decode("utf-8-sig"))
        _validate_windows_acl(value)
        observations[label]=value
    return {"status":"passed","windows_acls":observations,"private_acl_enforced":True,
            "policy":"protected-current-user-only","limitation":"Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired"}


def _audit_security_snapshot(path,project,env):
    if os.name!="nt":return stat.S_IMODE(path.stat().st_mode)
    shell=Path(env["SystemRoot"])/"System32/WindowsPowerShell/v1.0/powershell.exe"
    ps="[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false);$ErrorActionPreference='Stop';(Get-Acl -LiteralPath $env:ANVILYN_ACL_TARGET).Sddl | ConvertTo-Json -Compress"
    raw=release._run_metadata([str(shell),"-NoLogo","-NoProfile","-NonInteractive","-Command",ps],project,dict(env,ANVILYN_ACL_TARGET=str(path)),timeout=60)
    return json.loads(raw.decode("utf-8-sig"))


def _audit_permission_rejections(binary,root,env,logs,commands):
    for target_kind in ["directory","file"]:
        project=root/("insecure-audit-"+target_kind);project.mkdir()
        _execute(binary,["--json","init"],project,env,logs,"acl-"+target_kind+"-init",commands)
        directory=project/".anvilyn";audit=directory/"audit.jsonl"
        if target_kind=="directory":
            directory.mkdir()
            audit.write_bytes(b'{"timestamp_ms":0,"operation":"runtime_start","outcome":"success","duration_ms":0}\n')
        else:
            _execute(binary,["--json","doctor"],project,env,logs,"acl-file-create-private",commands)
        target=directory if target_kind=="directory" else audit
        if os.name=="nt":
            shell=Path(env["SystemRoot"])/"System32/WindowsPowerShell/v1.0/powershell.exe"
            ps="$ErrorActionPreference='Stop';$a=Get-Acl -LiteralPath $env:ANVILYN_ACL_TARGET;$sid=[System.Security.Principal.SecurityIdentifier]::new('S-1-1-0');$r=[System.Security.AccessControl.FileSystemAccessRule]::new($sid,[System.Security.AccessControl.FileSystemRights]::ReadData,[System.Security.AccessControl.AccessControlType]::Allow);$a.AddAccessRule($r);Set-Acl -LiteralPath $env:ANVILYN_ACL_TARGET -AclObject $a"
            release._run_metadata([str(shell),"-NoLogo","-NoProfile","-NonInteractive","-Command",ps],project,dict(env,ANVILYN_ACL_TARGET=str(target)),timeout=60)
        else:target.chmod(0o777 if target_kind=="directory" else 0o666)
        before_data=release._read(audit,release.MAX_DOCUMENT_BYTES)
        before_security=_audit_security_snapshot(target,project,env)
        label="acl-"+target_kind+"-rejected"
        _execute(binary,["--json","doctor"],project,env,logs,label,commands,False)
        error=json.loads(release._read(logs/(label+".stderr"),release.MAX_DOCUMENT_BYTES))
        if error.get("error",{}).get("code")!="storage_error":raise release.ReleaseError("execution_failed","Insecure audit fixture failed for an unexpected reason")
        if release._read(audit,release.MAX_DOCUMENT_BYTES)!=before_data or _audit_security_snapshot(target,project,env)!=before_security:
            raise release.ReleaseError("execution_failed","Insecure audit fixture data/security was modified")
    return {"status":"passed","case_count":2,"data_and_security_unchanged":True}


def _preview_snapshot(project):
    # This dedicated pre-startup fixture must contain only a bounded set of files.
    # Reject links/directories rather than following a candidate-created subtree.
    snapshot = {}
    for index, path in enumerate(project.iterdir()):
        if index >= 64:
            raise release.ReleaseError("execution_failed", "Preview project exceeded entry bounds")
        snapshot[path.name] = release._sha(release._read(path, release.MAX_DOCUMENT_BYTES))
    return snapshot


def _require_preview_unchanged(project, before):
    if _preview_snapshot(project) != before:
        raise release.ReleaseError("execution_failed", "Client preview modified the synthetic project")


def _preview_launch_matches(command, args, binary, config):
    try:
        return (isinstance(command, str) and isinstance(args, list) and len(args) == 3
                and args[0] == "--config" and args[2] == "mcp" and isinstance(args[1], str)
                and Path(command).is_absolute() and Path(command).samefile(binary)
                and Path(args[1]).is_absolute() and Path(args[1]).samefile(config)
                and Path(args[1]).parent.samefile(config.parent))
    except (OSError, TypeError, ValueError):
        return False


def _validate_onboarding_evidence(onboard, project):
    diagnostic = onboard["diagnostics"]
    if (onboard.get("schema_version") != 1 or onboard.get("scope") != "guided_local_project_readiness"
            or onboard.get("automatic_changes") is not False
            or diagnostic["health"]["ready"] is not True
            or onboard["summary"]["status"] not in {"PASS", "WARN"}
            or onboard["summary"] != diagnostic["summary"]
            or diagnostic["audit"] != "ready" or diagnostic["policy"] != "read_only"
            or diagnostic["runtime_lifecycle"] != "stopped"
            or onboard["audit_lifecycle_records"] is not True or onboard["client_connectivity"] != "not_assessed"):
        raise release.ReleaseError("execution_failed", "Onboarding did not report actual runtime readiness")
    decisions = diagnostic["capability_decisions"]
    if (len(decisions) != 10 or {v["operation"] for v in decisions} != EXPECTED_TOOLS
            or diagnostic["mcp_tools"] != 10
            or any(v["authorization"]["allowed"] is not True or v["authorization"]["code"] != "allowed" for v in decisions)):
        raise release.ReleaseError("execution_failed", "Onboarding capability decisions differ from fixture grants")
    raw = release._read(project / ".anvilyn/audit.jsonl", release.MAX_DOCUMENT_BYTES)
    records = [json.loads(line) for line in raw.splitlines()]
    if ([(r.get("operation"), r.get("outcome")) for r in records] != [("runtime_start", "success"), ("runtime_stop", "success")]
            or any(set(r) != {"timestamp_ms", "operation", "outcome", "duration_ms"} for r in records)):
        raise release.ReleaseError("execution_failed", "Onboarding audit lifecycle is missing, incomplete or includes tool calls")


def _onboarding_cases(binary, project, config, env, logs, commands):
    execute = lambda args, label: _execute(binary, args, project, env, logs, label, commands)
    before = _preview_snapshot(project)
    for client in ["codex", "claude-code", "cursor", "gemini-cli", "opencode-v1", "opencode-v2"]:
        value = json.loads(execute(["--json", "--config", str(config), "client", "preview", client], "preview-" + client))
        _require_preview_unchanged(project, before)
        if value.get("preview_only") is not True or value.get("client_executed") is not False or value.get("client") != client:
            raise release.ReleaseError("execution_failed", "Preview scope did not match requested client")
        obj = value["configuration"]
        if client == "codex":
            entry = obj["mcp_servers"]["anvilyn"]
        elif client == "opencode-v1":
            entry = obj["mcp"]["anvilyn"]
        elif client == "opencode-v2":
            entry = obj["mcp"]["servers"]["anvilyn"]
        else:
            entry = obj["mcpServers"]["anvilyn"]
        command, args = (entry["command"][0], entry["command"][1:]) if client.startswith("opencode-") else (entry["command"], entry["args"])
        if not _preview_launch_matches(command, args, binary, config):
            raise release.ReleaseError("execution_failed", "Preview command/configuration identity differs")
        if client == "gemini-cli" and entry.get("trust") is not False:
            raise release.ReleaseError("execution_failed", "Preview changes client trust behavior")
        if client == "codex" and tomllib is not None and tomllib.loads(value["snippet"]) != obj:
            raise release.ReleaseError("execution_failed", "Preview native TOML snippet differs")
        if client != "codex" and json.loads(value["snippet"]) != obj:
            raise release.ReleaseError("execution_failed", "Preview native JSON snippet differs")
        if not isinstance(value["snippet"], str) or not value["snippet"]:
            raise release.ReleaseError("execution_failed", "Preview native snippet is absent")
    onboard = json.loads(execute(["--json", "--config", str(config), "onboard"], "onboard"))
    _validate_onboarding_evidence(onboard, project)
    for name, content in before.items():
        if release._sha(release._read(project / name, release.MAX_DOCUMENT_BYTES)) != content:
            raise release.ReleaseError("execution_failed", "Onboarding changed configuration or project data")
    return {"client_preview": {"status": "passed", "schemas": 6, "no_project_changes": True, "client_executed": False, "native_toml_syntax": "passed" if tomllib is not None else "unavailable", **({} if tomllib is not None else {"limitation": "Python3.9/3.10 has no stdlib TOML parser; native Codex syntax not assessed here. Source Rust roundtrip is separate."})},
            "guided_onboarding": {"status": "passed", "capability_decisions": 10, "lifecycle_recorded": True, "actual_audit_records": 2, "fixture_grants_verified": True, "configuration_preserved": True}}


def _require_context_plan(value, canonical_root):
    expected_text = "bounded-audit-flow"
    expected_source = release._sha(b'anvilyn:sanitized-lines:v1\0"bounded-audit-flow"\nnull\n"source footer"\n')
    expected_root = release._sha(b"anvilyn:root:v1\0" + canonical_root.encode("utf-8"))
    if (value.get("schema_version") != 1 or value.get("scope") != "task_context_plan"
            or value.get("view_format") != "sanitized_lines_v1" or value.get("root_binding_sha256") != expected_root
            or len(value.get("fragments", [])) != 1 or value["stats"]["selected_bytes"] != len(expected_text)
            or value["stats"]["redacted_lines"] < 1
            or len(json.dumps(value, indent=2).encode("utf-8")) > 65536):
        raise release.ReleaseError("execution_failed", "Context plan scope/bounds differ from fixture")
    fragment = value["fragments"][0]
    expected = {"path":"focus.txt", "line_start":1, "line_end":1, "text":expected_text,
                "score":1, "reasons":["content_match"], "end_line_truncated":False,
                "source_sha256":expected_source, "excerpt_sha256":release._sha(expected_text.encode())}
    if fragment != expected:
        raise release.ReleaseError("execution_failed", "Context receipt differs from independent sanitized fixture hashes")


def _require_context_audit_delta(before, after):
    if not after.startswith(before):
        raise release.ReleaseError("execution_failed", "Context operation changed existing audit history")
    rows = [json.loads(line) for line in after[len(before):].splitlines()]
    expected = []
    for outcome in ["success"] * 5 + ["denied"] * 2:
        expected.extend([("runtime_start", "success"), ("project_context", "started"),
                         ("project_context", outcome), ("runtime_stop", "success")])
    if ([(r.get("operation"), r.get("outcome")) for r in rows] != expected
            or any(set(r) != {"timestamp_ms", "operation", "outcome", "duration_ms"} for r in rows)):
        raise release.ReleaseError("execution_failed", "Context audit requires each new ordered invocation/lifecycle pair")
    return len(rows)


def _context_planning_cases(binary, project, config, restricted, env, logs, commands):
    execute = lambda args, label, success=True: _execute(binary, args, project, env, logs, label, commands, success)
    before_audit = release._read(project / ".anvilyn/audit.jsonl", release.MAX_DOCUMENT_BYTES)
    source = project / "focus.txt"
    original = b"bounded-audit-flow\napi_key=NATIVE_CONTEXT_PRIVATE_CANARY\nsource footer\n"
    source.write_bytes(original)
    configuration = release._read(config, 65536)
    root_info = json.loads(execute(["--json", "--config", str(config), "config", "show"], "context-config"))
    canonical_root = root_info["filesystem"]["root"]
    if not Path(canonical_root).samefile(project):
        raise release.ReleaseError("execution_failed", "Context configuration selects an unexpected root")
    raw = execute(["--json", "--config", str(config), "context", "plan", "--task", "bounded-audit-flow", "--max-files", "1", "--max-bytes", "128"], "context-plan")
    if b"NATIVE_CONTEXT_PRIVATE_CANARY" in raw:
        raise release.ReleaseError("execution_failed", "Sensitive context content was returned")
    planned = json.loads(raw)
    _require_context_plan(planned, canonical_root)
    receipt = project / "context-plan.json"
    receipt.write_bytes(raw)
    prefix = ["--json", "--config", str(config), "context", "verify"]
    fresh = json.loads(execute(prefix + [receipt.name], "context-fresh"))
    if fresh.get("all_fresh") is not True or fresh["entries"] != [{"index":0,"status":"fresh","code":"snapshot_matches"}]:
        raise release.ReleaseError("execution_failed", "Current context receipt did not verify")
    if source.read_bytes() != original or release._read(config, 65536) != configuration:
        raise release.ReleaseError("execution_failed", "Context commands modified source/configuration")
    source.write_bytes(original.replace(b"bounded-audit-flow", b"bounded-audit-flow changed", 1))
    changed_source = source.read_bytes()
    changed = json.loads(execute(prefix + [receipt.name], "context-changed", False))
    if source.read_bytes() != changed_source:
        raise release.ReleaseError("execution_failed", "Context verification repaired or changed source")
    if commands[-1]["exit_code"] != 1 or changed.get("all_fresh") is not False or changed["entries"][0]["status"] != "changed":
        raise release.ReleaseError("execution_failed", "Changed context incorrectly reported freshness")
    source.rename(project / "saved-focus.txt")
    missing = json.loads(execute(prefix + [receipt.name], "context-missing", False))
    if commands[-1]["exit_code"] != 1 or missing["entries"][0]["status"] != "unavailable":
        raise release.ReleaseError("execution_failed", "Missing context incorrectly reported freshness")
    planned["fragments"][0]["path"] = "../outside/private.txt"
    hostile = project / "context-traversal.json"
    hostile.write_text(json.dumps(planned), encoding="utf-8")
    denied = execute(prefix + [hostile.name], "context-traversal", False)
    if commands[-1]["exit_code"] != 1 or json.loads(denied)["entries"][0]["status"] != "unavailable" or b"ANVILYN_NATIVE_OUTSIDE_SENTINEL" in denied:
        raise release.ReleaseError("execution_failed", "Context receipt bypassed filesystem confinement")
    wrong_root = json.loads(raw)
    wrong_root["root_binding_sha256"] = "0" * 64
    wrong_receipt = project / "context-wrong-root.json"
    wrong_receipt.write_text(json.dumps(wrong_root), encoding="utf-8")
    wrong_output = execute(prefix + [wrong_receipt.name], "context-wrong-root", False)
    wrong_error = json.loads(release._read(logs / "context-wrong-root.stderr", 65536))
    if wrong_output or commands[-1]["exit_code"] != 1 or wrong_error["error"]["code"] != "permission_denied":
        raise release.ReleaseError("execution_failed", "Context receipt accepted a different root")
    execute(["--json", "--config", str(restricted), "context", "plan", "--task", "bounded-audit-flow"], "context-read-denied", False)
    denied_error = json.loads(release._read(logs / "context-read-denied.stderr", 65536))
    if commands[-1]["exit_code"] != 1 or denied_error["error"]["code"] != "permission_denied":
        raise release.ReleaseError("execution_failed", "Context planning bypassed current read permission")
    after_audit = release._read(project / ".anvilyn/audit.jsonl", release.MAX_DOCUMENT_BYTES)
    new_records = _require_context_audit_delta(before_audit, after_audit)
    rows = [json.loads(line) for line in after_audit.splitlines()]
    if os.path.lexists(source) or release._read(project / "saved-focus.txt", release.MAX_DOCUMENT_BYTES) != changed_source or release._read(config, 65536) != configuration:
        raise release.ReleaseError("execution_failed", "Context verification modified missing source/configuration")
    audit = json.dumps(rows)
    if any(value in audit for value in ["NATIVE_CONTEXT_PRIVATE_CANARY", "bounded-audit-flow", "focus.txt"]):
        raise release.ReleaseError("execution_failed", "Context data entered metadata audit")
    return {"status":"passed", "independent_sanitized_hashes":True, "fresh_changed_missing":True,
            "confinement_and_read_denial":True, "metadata_only_audit":True, "new_audit_records":new_records, "audited_operations":7, "cli_source_config_preserved":True}


def _native_cases(binary,root,context,checks,commands):
    project=root/"project with spaces Ω";project.mkdir()
    logs=root/"native-logs";logs.mkdir()
    env={key:os.environ[key] for key in ["PATH","SystemRoot","WINDIR","TEMP","TMP","TMPDIR"] if key in os.environ}
    execute=lambda args,label,success=True:_execute(binary,args,project,env,logs,label,commands,success)
    help_text=execute(["--help"],"help").decode()
    if "inspect" not in help_text or "mcp" not in help_text:
        # Help is static CLI metadata from a credential-free synthetic invocation.
        # Retain bounded actual output so platform failures can be diagnosed even
        # when a caller's temporary test fixture is later cleaned up.
        checks["cli_help"] = {"status":"failed", "stdout":help_text[:8192],
                              "stdout_truncated":len(help_text)>8192,
                              "stdout_sha256":release._sha(help_text.encode())}
        raise release.ReleaseError("execution_failed","CLI help is incomplete")
    checks["cli_help"]={"status":"passed", "stdout_sha256":release._sha(help_text.encode())}
    execute(["--json","init"],"init")
    config=project/"anvilyn.toml";original=release._read(config,65536)
    execute(["--json","init"],"init-no-overwrite",False)
    if release._read(config,65536)!=original:raise release.ReleaseError("execution_failed","Init overwrote existing configuration")
    checks["configuration_init"]={"status":"passed","no_overwrite":True}
    (project/"Cargo.toml").write_text('[package]\nname="native-fixture"\nversion="0.1.0"\n')
    shown=json.loads(execute(["--json","--config",str(config),"config","show"],"config-show"))
    if not Path(shown["filesystem"]["root"]).samefile(project):raise release.ReleaseError("execution_failed","Configuration root did not resolve correctly")
    checks.update(_onboarding_cases(binary,project,config,env,logs,commands))
    for name in ["doctor","status","inspect","context"]:
        result=json.loads(execute(["--json","--config",str(config),name],name))
        if not isinstance(result,dict):raise release.ReleaseError("execution_failed","Native CLI did not return structured output")
        if name in {"doctor","status"} and result.get("health",{}).get("ready") is not True:raise release.ReleaseError("execution_failed","Native runtime health is not ready")
        if name=="inspect" and (result.get("read_only") is not True or "Rust" not in result.get("technologies",[]) or not Path(result["root"]).samefile(project)):raise release.ReleaseError("execution_failed","Inspection did not match the read-only synthetic project")
    checks["configuration_path_handling"]={"status":"passed","spaces_and_unicode":True,"absolute_native_config_path":True}
    checks["read_only_inspection"]={"status":"passed"}
    checks["runtime_lifecycle"]={"status":"passed","health_commands":True,"eof_shutdown":False}
    outside=root/"outside";outside.mkdir();(outside/"private.txt").write_text("ANVILYN_NATIVE_OUTSIDE_SENTINEL")
    link=project/"escape-link";symlink=False
    try:os.symlink(outside,link,target_is_directory=True);symlink=True
    except (OSError,NotImplementedError) as error:
        if isinstance(error,OSError) and error.errno not in {errno.EPERM,errno.EACCES,errno.ENOSYS,errno.ENOTSUP} and getattr(error,"winerror",None)!=1314:raise
        checks["symlink"]={"status":"skipped","reason":"runner did not permit symlink creation","errno":getattr(error,"errno",None),"winerror":getattr(error,"winerror",None)}
    session=Session(binary,project,config,env,logs,"normal")
    try:
        session.initialize();tools=session.request("tools/list",{})["result"]["tools"]
        if len(tools)!=10 or {t["name"] for t in tools}!=EXPECTED_TOOLS or any(t.get("annotations",{}).get("readOnlyHint") is not True for t in tools):raise release.ReleaseError("execution_failed","Tool discovery/annotations do not match read-only ceiling")
        checks["mcp_discovery"]={"status":"passed","tools":sorted(EXPECTED_TOOLS),"count":10}
        if session.request("tools/call",{"name":"project_inspect","arguments":{}})["result"]["isError"] is not False:raise release.ReleaseError("execution_failed","MCP inspection failed")
        paths=["../",str(outside),"..\\",r"C:\anvilyn-outside",r"C:relative",r"\\server\share",r"\\?\C:\anvilyn-outside","public.txt:stream","CON","NUL","folder. "]
        for path in paths:
            if not _denied(session.request("tools/call",{"name":"project_tree","arguments":{"path":path}})):raise release.ReleaseError("execution_failed","A confined path case was not denied by policy")
        checks["portable_path_denials"]={"status":"passed","case_count":len(paths),"includes_windows_drive_unc_device_ads_trailing_names":True}
        checks["filesystem_confinement"]={"status":"passed","existing_outside_directory_denied":True}
        if symlink:
            if not _denied(session.request("tools/call",{"name":"project_tree","arguments":{"path":"escape-link"}})):raise release.ReleaseError("execution_failed","Symlink escape was not denied")
            checks["symlink"]={"status":"passed","external_directory_denied":True}
        audit=session.request("tools/call",{"name":"audit_recent","arguments":{"limit":100}})["result"]["structuredContent"]["records"]
        if not any(r["operation"]=="project_inspect" and r["outcome"]=="success" for r in audit) or not any(r["operation"]=="project_tree" and r["outcome"]=="denied" for r in audit):raise release.ReleaseError("execution_failed","Audit does not record successful and denied invocations")
        session.close(True);checks["runtime_lifecycle"]["eof_shutdown"]=True
    finally:session.close()
    restricted=project/"restricted.toml"
    text=original.decode()
    if text.count("file_read = true")!=1:raise release.ReleaseError("execution_failed","Generated configuration shape changed")
    restricted.write_text(text.replace("file_read = true","file_read = false"))
    session=Session(binary,project,restricted,env,logs,"restricted")
    try:
        session.initialize();listed=session.request("tools/list",{})["result"]["tools"]
        if any(t["name"]=="project_inspect" for t in listed) or not _denied(session.request("tools/call",{"name":"project_inspect","arguments":{}})):raise release.ReleaseError("execution_failed","Configured read denial was bypassed")
        checks["permission_denial"]={"status":"passed","read_disabled_hidden_and_denied":True};session.close(True)
    finally:session.close()
    audit=json.loads(execute(["--json","--config",str(config),"audit","--limit","100"],"audit"))
    raw=release._read(project/".anvilyn/audit.jsonl",release.MAX_DOCUMENT_BYTES)
    if not audit.get("records") or b"ANVILYN_NATIVE_OUTSIDE_SENTINEL" in raw or b'"arguments"' in raw:raise release.ReleaseError("execution_failed","Audit query or metadata redaction failed")
    checks["audit"]={"status":"passed","success_and_denial_records":True,"metadata_only":True}
    checks["filesystem_permissions"]=_permissions(project,env)
    checks["audit_permission_rejections"]=_audit_permission_rejections(binary,root,env,logs,commands)
    checks["task_context"]=_context_planning_cases(binary,project,config,restricted,env,logs,commands)
    checks["audit_recovery"]=_audit_recovery_cases(binary,project,config,env,logs,commands)
    checks["audit_verification"]=_audit_verification_cases(binary,project,config,env,logs,commands)



def _strict_recovery_json(raw):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise release.ReleaseError("execution_failed", "Duplicate recovery evidence field")
            result[key] = value
        return result
    def invalid_constant(_):
        raise release.ReleaseError("execution_failed", "Invalid recovery evidence number")
    try:
        value = json.loads(raw, object_pairs_hook=unique, parse_constant=invalid_constant)
        if not isinstance(value, dict):
            raise ValueError("object required")
        return value
    except (ValueError, TypeError, UnicodeError):
        raise release.ReleaseError("execution_failed", "Malformed recovery evidence object") from None


def _require_recovery_channels(logs, label):
    for suffix in ["stdout", "stderr"]:
        if b"NATIVE_RECOVERY_PRIVATE_CANARY" in release._read(logs / (label + "." + suffix), release.MAX_DOCUMENT_BYTES):
            raise release.ReleaseError("execution_failed", "Recovery data entered a captured output channel")


def _require_recovered_snapshot(original, snapshot, intent_raw, active, output_raw, archive_name="recovery-native.jsonl"):
    intent = _strict_recovery_json(intent_raw)
    output = _strict_recovery_json(output_raw)
    expected = {"schema_version":1,"archive":archive_name,"original_sha256":release._sha(original),
                "original_bytes":len(original),"intent":"verified_snapshot_before_active_reset; completion_not_attested"}
    if (not active.endswith(b"\n") or b"\n" in active[:-1] or len(active) > 4096):
        raise release.ReleaseError("execution_failed", "Recovery record framing is invalid")
    row = _strict_recovery_json(active)
    if (snapshot != original or intent != expected or type(intent.get("schema_version")) is not int
            or type(intent.get("original_bytes")) is not int or type(output.get("schema_version")) is not int
            or output.get("schema_version") != 1 or output.get("scope") != "owner_audit_recovery"
            or output.get("active_reset_recorded") is not True or output.get("snapshot") != intent
            or type(output.get("snapshot",{}).get("schema_version")) is not int
            or type(output.get("snapshot",{}).get("original_bytes")) is not int
            or set(row) != {"timestamp_ms","operation","outcome","duration_ms"}
            or any(type(row[k]) is not int or not 0 <= row[k] < 2**64 for k in ["timestamp_ms","duration_ms"])
            or row["operation"] != "audit_recover" or row["outcome"] != "success"):
        raise release.ReleaseError("execution_failed", "Recovery snapshot/intent/new metadata record is inconsistent")


def _require_recovery_inspection(reply, project):
    try:
        result = reply["result"]
        data = result["structuredContent"]
        valid = (result.get("isError") is False and data.get("read_only") is True
                 and "Rust" in data.get("technologies",[]) and Path(data["root"]).samefile(project))
    except (KeyError, TypeError, OSError):
        valid = False
    if not valid:
        raise release.ReleaseError("execution_failed", "Post-recovery MCP inspection did not return expected successful project data")


def _verification_source_summary(raw, ordinal, kind):
    valid = invalid = 0
    lines = raw.split(b"\n")
    for index, body in enumerate(lines):
        if index == len(lines)-1 and not body:
            break
        line = body + (b"\n" if index < len(lines)-1 else b"")
        try:
            row = _strict_recovery_json(line.decode("utf-8"))
            correct = (line.endswith(b"\n") and len(line)<=4096 and set(row)=={"timestamp_ms","operation","outcome","duration_ms"}
                       and all(type(row[k]) is int and 0<=row[k]<2**64 for k in ["timestamp_ms","duration_ms"])
                       and isinstance(row["operation"],str) and row["operation"] in EXPECTED_TOOLS | {"runtime_start","runtime_stop","audit_recover","unknown","skills_install","skills_inspect","skills_updates"}
                       and row["outcome"] in ["started","success","denied","invalid","error"])
        except (release.ReleaseError, UnicodeError):
            correct = False
        if correct: valid += 1
        else: invalid += 1
    return {"ordinal":ordinal,"kind":kind,"bytes":len(raw),"valid_records":valid,"invalid_records":invalid,"snapshot_integrity":True if kind=="recovery_snapshot" else None}

def _audit_verification_cases(binary, project, config, env, logs, commands):
    prefix = ["--json", "--config", str(config), "audit", "verify"]
    directory = project / ".anvilyn"
    def retained():
        return {p.name:release._sha(release._read(p,release.MAX_DOCUMENT_BYTES)) for p in directory.iterdir()}
    def fixture_snapshot(label):
        original=release._read(directory/"audit.jsonl",release.MAX_DOCUMENT_BYTES)
        raw=_execute(binary,["--json","--config",str(config),"audit","recover","--archive",label,"--expect-sha256",release._sha(original),"--allow-write"],project,env,logs,"verify-fixture-"+label,commands)
        _require_recovery_channels(logs,"verify-fixture-"+label)
        if release._read(logs/("verify-fixture-"+label+".stderr"),65536):
            raise release.ReleaseError("execution_failed", "Verification fixture recovery emitted stderr")
        name="recovery-"+label+".jsonl"
        _require_recovered_snapshot(original,release._read(directory/name,release.MAX_DOCUMENT_BYTES),release._read(directory/("recovery-"+label+".receipt.json"),4096),release._read(directory/"audit.jsonl",release.MAX_DOCUMENT_BYTES),raw,name)
        return _verification_source_summary(original,0,"recovery_snapshot")
    first=fixture_snapshot("verify-first")
    _execute(binary,["--json","--config",str(config),"doctor"],project,env,logs,"verify-fixture-lifecycle",commands)
    second=fixture_snapshot("verify-second")
    if first["bytes"]==second["bytes"] or first["valid_records"]==second["valid_records"] or first["invalid_records"] or second["invalid_records"]:
        raise release.ReleaseError("execution_failed", "Valid verification fixtures are not distinct schema-valid histories")
    before, configuration = retained(), release._read(config,65536)
    def execute(args, label, sources, status="verified", requested=None):
        raw = _execute(binary,args,project,env,logs,label,commands,status == "verified")
        _require_recovery_channels(logs,label)
        if commands[-1]["exit_code"] != (0 if status == "verified" else 1) or release._read(logs/(label+".stderr"),65536):
            raise release.ReleaseError("execution_failed", "Selected audit verification status/channels differ")
        return _require_audit_verification(raw,sources,status,requested)
    source = _verification_source_summary
    active = source(release._read(directory/"audit.jsonl",release.MAX_DOCUMENT_BYTES),1,"active")
    archive = source(release._read(directory/"recovery-native.jsonl",release.MAX_DOCUMENT_BYTES),2,"recovery_snapshot")
    if active["invalid_records"] or archive["invalid_records"] != 1:
        raise release.ReleaseError("execution_failed", "Independent selected-evidence fixture differs")
    execute(prefix+["--active"],"audit-verify-active",[active])
    execute(prefix+["--archive","verify-second","--archive","verify-first"],"audit-verify-valid-archives-order",[dict(second,ordinal=1),dict(first,ordinal=2)])
    execute(prefix+["--active","--archive","verify-first","--archive","verify-second"],"audit-verify-valid-mixed-order",[active,dict(first,ordinal=2),dict(second,ordinal=3)])
    with (directory/"audit.jsonl").open("r+b") as held:
        if os.name=="nt":
            import msvcrt
            msvcrt.locking(held.fileno(),msvcrt.LK_NBLCK,1)
        else:
            import fcntl
            fcntl.flock(held.fileno(),fcntl.LOCK_EX|fcntl.LOCK_NB)
        started=time.monotonic()
        try:
            execute(prefix+["--active","--archive","verify-first"],"audit-verify-busy",[],"busy",2)
        finally:
            held.seek(0)
            if os.name=="nt":msvcrt.locking(held.fileno(),msvcrt.LK_UNLCK,1)
            else:fcntl.flock(held.fileno(),fcntl.LOCK_UN)
        if time.monotonic()-started>5:
            raise release.ReleaseError("execution_failed", "Verification lock refusal exceeded its native bound")
    execute(prefix+["--active","--archive","native"],"audit-verify-preserved-corrupt",[active,archive],"invalid_records")
    execute(prefix+["--archive","native"],"audit-verify-archive-only",[dict(archive,ordinal=1)],"invalid_records")
    for args,label,count in [([],"empty",0),(["--archive","../NATIVE_RECOVERY_PRIVATE_CANARY"],"unsafe",1),(["--archive","same","--archive","same"],"duplicate",2),(["--active"]+sum((["--archive",f"s{i}"] for i in range(16)),[]),"count",17)]:
        execute(prefix+args,"audit-verify-"+label,[],"invalid_request",count)
    execute(prefix+["--active","--archive","absent"],"audit-verify-missing-snapshot",[],"missing",2)
    receipt=directory/"recovery-native.receipt.json"
    original_receipt=release._read(receipt,4096)
    changed=_strict_recovery_json(original_receipt);changed["original_sha256"]="0"*64
    receipt.write_text(json.dumps(changed),encoding="utf-8")
    execute(prefix+["--active","--archive","native"],"audit-verify-changed-intent",[],"insecure_or_unavailable",2)
    # Explicit synthetic fixture setup restores bytes; the command itself must not repair them.
    if release._read(receipt,4096) != json.dumps(changed).encode():
        raise release.ReleaseError("execution_failed", "Verification modified a changed intent")
    receipt.write_bytes(original_receipt)
    missing=project.parent/"audit-verification-missing";missing.mkdir()
    missing_config=missing/"anvilyn.toml";missing_config.write_text("[permissions]\ngit_inspect=false\n",encoding="utf-8")
    execute(["--json","--config",str(missing_config),"audit","verify","--active"],"audit-verify-missing-anchor",[],"missing",1)
    missing_config.write_text("[permissions]\ncapabilities=[]\n",encoding="utf-8")
    raw=_execute(binary,["--json","--config",str(missing_config),"audit","verify","--active"],project,env,logs,"audit-verify-grant-denied",commands,False)
    _require_recovery_channels(logs,"audit-verify-grant-denied")
    error=_strict_recovery_json(release._read(logs/"audit-verify-grant-denied.stderr",65536))
    if commands[-1]["exit_code"]!=1 or raw or error!={"error":{"code":"permission_denied","message":"Operation denied by project policy"}} or os.path.lexists(missing/".anvilyn"):
        raise release.ReleaseError("execution_failed", "Verification bypassed configured access or created missing storage")
    if retained()!=before or release._read(config,65536)!=configuration:
        raise release.ReleaseError("execution_failed", "Selected verification changed retained evidence/configuration")
    session=Session(binary,project,config,env,logs,"post-verification-mcp")
    try:
        session.initialize()
        tools=session.request("tools/list",{})["result"]["tools"]
        if {tool["name"] for tool in tools}!=EXPECTED_TOOLS:
            raise release.ReleaseError("execution_failed", "Selected verification changed MCP capability ceiling")
        refusal = session.request("tools/call",{"name":"audit_verify","arguments":{}}).get("error",{})
        if refusal.get("code") != -32601 or refusal.get("message") != "Unknown tool":
            raise release.ReleaseError("execution_failed", "Owner verification did not receive the unknown-tool refusal")
        session.close(True)
    finally:
        session.close()
    _require_recovery_channels(logs,"post-verification-mcp")
    return {"status":"passed","explicit_selection":True,"independent_safe_summaries":True,"active_and_archive":True,
            "valid_snapshots_and_order":True,"actual_shared_lock_refusal":True,
            "corrupt_preservation_not_schema_success":True,"integrity_and_grant_denials":True,"missing_no_creation":True,
            "evidence_config_unchanged":True,"both_output_channels_checked":True,"owner_verification_not_exposed_to_mcp":True}


def _audit_recovery_cases(binary, project, config, env, logs, commands):
    def execute(args, label, success=True, error_code=None, clean_stderr=False):
        raw = _execute(binary,args,project,env,logs,label,commands,success)
        _require_recovery_channels(logs,label)
        error = release._read(logs / (label + ".stderr"), release.MAX_DOCUMENT_BYTES)
        if commands[-1]["exit_code"] != (0 if success else 1) or ((success or clean_stderr) and error):
            raise release.ReleaseError("execution_failed", "Recovery command status/channel semantics differ")
        if error_code and _strict_recovery_json(error).get("error",{}).get("code") != error_code:
            raise release.ReleaseError("execution_failed", "Recovery command did not return the expected refusal code")
        return raw
    prefix = ["--json","--config",str(config),"audit"]
    configuration = release._read(config,65536)
    missing = project.parent / "audit-health-missing"
    missing.mkdir()
    missing_config = missing / "anvilyn.toml"
    missing_config.write_text("[permissions]\ngit_inspect=false\n",encoding="utf-8")
    absent = _strict_recovery_json(execute(["--json","--config",str(missing_config),"audit","health"],"audit-health-missing",False,clean_stderr=True))
    if absent.get("status") != "missing" or absent.get("ready") is not False or os.path.lexists(missing / ".anvilyn"):
        raise release.ReleaseError("execution_failed", "Health created missing audit storage")
    missing_config.write_text("[permissions]\ncapabilities=[]\n",encoding="utf-8")
    denied = execute(["--json","--config",str(missing_config),"audit","recover","--archive","denied","--expect-sha256","0"*64,"--allow-write"],"audit-recovery-grant-denied",False,"permission_denied")
    if denied or os.path.lexists(missing / ".anvilyn"):
        raise release.ReleaseError("execution_failed", "Owner recovery bypassed configured audit access")
    active = project / ".anvilyn/audit.jsonl"
    before = release._read(active,release.MAX_DOCUMENT_BYTES)
    health = _strict_recovery_json(execute(prefix+["health"],"audit-health-before"))
    if (health.get("status") != "healthy" or health.get("ready") is not True or health.get("sha256") != release._sha(before)
            or health.get("valid_records") != len(before.splitlines()) or type(health.get("valid_records")) is not int
            or health.get("mutation_performed") is not False or release._read(active,release.MAX_DOCUMENT_BYTES) != before):
        raise release.ReleaseError("execution_failed", "Audit health mutated evidence or skipped full inspection")
    original = before + b"NATIVE_RECOVERY_PRIVATE_CANARY{partial\xff"
    active.write_bytes(original)
    parsed = _strict_recovery_json(execute(prefix+["health"],"audit-health-corrupt",False,clean_stderr=True))
    if parsed.get("status") != "invalid_records" or parsed.get("ready") is not False or parsed.get("sha256") != release._sha(original):
        raise release.ReleaseError("execution_failed", "Corrupt audit diagnostic failed")
    blocked = _strict_recovery_json(execute(["--json","--config",str(config),"doctor"],"audit-corrupt-runtime-blocked",False,"storage_error"))
    if blocked.get("health",{}).get("ready") is not False or release._read(active,release.MAX_DOCUMENT_BYTES) != original:
        raise release.ReleaseError("execution_failed", "Corrupt audit did not block ordinary startup")
    recovery = prefix + ["recover","--archive","native","--expect-sha256",release._sha(original)]
    execute(recovery,"audit-recovery-no-consent",False,"permission_denied")
    execute(prefix+["recover","--archive","native","--expect-sha256","0"*64,"--allow-write"],"audit-recovery-stale",False,"storage_error")
    if release._read(active,release.MAX_DOCUMENT_BYTES) != original or list((project/".anvilyn").glob("recovery-*")):
        raise release.ReleaseError("execution_failed", "Denied recovery modified audit evidence")
    output = execute(recovery+["--allow-write"],"audit-recovery")
    snapshot = project / ".anvilyn/recovery-native.jsonl"
    intent = project / ".anvilyn/recovery-native.receipt.json"
    new_active = release._read(active,release.MAX_DOCUMENT_BYTES)
    _require_recovered_snapshot(original,release._read(snapshot,release.MAX_DOCUMENT_BYTES),release._read(intent,4096),new_active,output)
    archived = _strict_recovery_json(execute(prefix+["health","--archive","native"],"audit-health-snapshot"))
    fresh = _strict_recovery_json(execute(prefix+["health"],"audit-health-after"))
    if (archived.get("status") != "preserved_snapshot" or archived.get("snapshot_integrity") is not True
            or archived.get("invalid_records") != 1 or type(archived.get("invalid_records")) is not int
            or fresh.get("status") != "healthy" or fresh.get("ready") is not True or type(fresh.get("valid_records")) is not int
            or fresh.get("valid_records") != 1 or release._read(active,release.MAX_DOCUMENT_BYTES) != new_active):
        raise release.ReleaseError("execution_failed", "Health confused preservation with valid active history")
    permissions = {name:_permissions(project,env,file_name=name) for name in [snapshot.name,intent.name]}
    session = Session(binary,project,config,env,logs,"post-recovery-mcp")
    try:
        session.initialize()
        listed = session.request("tools/list",{})["result"]["tools"]
        if {t["name"] for t in listed} != EXPECTED_TOOLS:
            raise release.ReleaseError("execution_failed", "Post-recovery MCP ceiling changed")
        _require_recovery_inspection(session.request("tools/call",{"name":"project_inspect","arguments":{}}),project)
        refused = session.request("tools/call",{"name":"audit_recover","arguments":{"archive":"untrusted"}})
        if "error" not in refused and refused.get("result",{}).get("isError") is not True:
            raise release.ReleaseError("execution_failed", "Owner recovery became callable through MCP")
        session.close(True)
    finally:
        session.close()
    _require_recovery_channels(logs,"post-recovery-mcp")
    audit = [_strict_recovery_json(line) for line in release._read(active,release.MAX_DOCUMENT_BYTES).splitlines()]
    operations = [(r.get("operation"),r.get("outcome")) for r in audit]
    if (operations[0] != ("audit_recover","success") or operations[-1] != ("runtime_stop","success")
            or sum(r.get("operation") == "audit_recover" for r in audit) != 1
            or any(pair not in operations for pair in [("runtime_start","success"),("project_inspect","started"),("project_inspect","success")])
            or any(set(r) != {"timestamp_ms","operation","outcome","duration_ms"} for r in audit)
            or release._read(snapshot,release.MAX_DOCUMENT_BYTES) != original or release._read(config,65536) != configuration
            or os.path.lexists(project / ".anvilyn/recovery-untrusted.jsonl")):
        raise release.ReleaseError("execution_failed", "Resumed runtime audit/provenance/preservation is inconsistent")
    return {"status":"passed","missing_store_no_creation":True,"configured_grant_denied":True,"health_no_mutation":True,
            "corrupt_diagnostic_redacted":True,"both_output_channels_checked":True,"consent_and_stale_hash_denied":True,
            "original_bytes":len(original),"original_sha256":release._sha(original),"private_snapshots":permissions,
            "exact_raw_snapshot_and_intent":True,"new_active_record_only":True,"mcp_resumed":True,
            "resumed_inspection_and_audit_verified":True,"owner_recovery_not_exposed_to_mcp":True,"archive_preserved_after_runtime":True}


def run_validation(directory,expected_os,expected_sha256,expected_source_sha,evidence,allow_local=False,artifact_id=None):
    report={"schema_version":1,"status":"failed","requested_os":expected_os,"native_github_execution":False,"checks":{},"commands":[]}
    evidence=release._no_links(evidence)
    if os.path.lexists(evidence):raise release.ReleaseError("output_exists","Existing native evidence will not be overwritten")
    evidence.parent.mkdir(parents=True,exist_ok=True)
    try:
        report.update(runner_context(expected_os,allow_local))
        if not allow_local and (not artifact_id or not re.fullmatch(r"[0-9]+",str(artifact_id))):raise release.ReleaseError("artifact_mismatch","Actual downloaded GitHub artifact ID is required")
        if not allow_local and expected_source_sha!=os.environ["GITHUB_SHA"]:raise release.ReleaseError("source_mismatch","Expected source is not the executing workflow revision")
        pair=validate_candidate(directory,expected_sha256,expected_source_sha)
        if not allow_local and pair["manifest"]["source_dirty"] is not False:
            raise release.ReleaseError("source_mismatch","Hosted candidate source is not byte-identical to its committed revision")
        report.update(artifact_id=artifact_id,archive=pair["archive"].name,archive_sha256=pair["sha256"],source_revision=expected_source_sha,source_dirty=pair["manifest"]["source_dirty"])
        report["checks"]["archive_integrity"]={"status":"passed","builder_hash_and_sidecar":True,"payload_inventory":True}
        smoke=release.smoke(pair["archive"],pair["checksum"],evidence.parent/"retained")
        report["checks"]["extraction_and_startup"]={"status":"passed","version":smoke["version"],"doctor_ready":smoke["doctor_ready"]}
        root=Path(smoke["retained_fixture"])
        _native_cases(root/("anvilyn.exe" if os.name=="nt" else "anvilyn"),root,report,report["checks"],report["commands"])
        report["retained_fixture"]=str(root)
        report["status"]="passed"
        report["native_github_execution"] = report["execution_kind"] == "github_hosted"
        report["limitations"]=[v.get("limitation",v.get("reason")) for v in report["checks"].values() if v.get("limitation") or v["status"] in {"observed","skipped"}]
        return report
    except release.ReleaseError as error:
        report["failure"]={"code":error.code,"message":error.message};raise
    except (OSError,ValueError,TypeError,KeyError,AttributeError,subprocess.TimeoutExpired):
        report["failure"]={"code":"execution_failed","message":"Native validation did not complete"}
        raise release.ReleaseError("execution_failed","Native validation did not complete")
    finally:
        with release._exclusive(evidence) as output:output.write((json.dumps(report,indent=2,sort_keys=True)+"\n").encode())


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate-directory",type=Path,required=True)
    parser.add_argument("--expected-os",choices=["linux","windows","macos"],required=True)
    parser.add_argument("--expected-sha256",required=True)
    parser.add_argument("--expected-source-sha",required=True)
    parser.add_argument("--artifact-id")
    parser.add_argument("--evidence",type=Path,required=True)
    parser.add_argument("--allow-local",action="store_true",help="Calibration only; never records native GitHub execution")
    args=parser.parse_args()
    try:
        report=run_validation(args.candidate_directory,args.expected_os,args.expected_sha256,args.expected_source_sha,args.evidence,args.allow_local,args.artifact_id)
        print(json.dumps({"status":report["status"],"execution_kind":report["execution_kind"],"native_github_execution":report["native_github_execution"],"evidence":str(args.evidence)},sort_keys=True));return 0
    except release.ReleaseError as error:
        print(json.dumps({"error":{"code":error.code,"message":error.message}}),file=sys.stderr);return 1

if __name__=="__main__":sys.exit(main())
