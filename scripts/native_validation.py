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

import release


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
            if max(self.out.tell(),self.err.tell())>release.MAX_DOCUMENT_BYTES:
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
                if time.monotonic()-start>15 or max(stdout.tell(),stderr.tell())>release.MAX_DOCUMENT_BYTES:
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


def _permissions(project,env):
    directory=project/".anvilyn";file=directory/"audit.jsonl"
    if os.name!="nt":
        modes={"directory":stat.S_IMODE(directory.stat().st_mode),"file":stat.S_IMODE(file.stat().st_mode)}
        if modes!={"directory":0o700,"file":0o600}:raise release.ReleaseError("execution_failed","Audit file/directory modes are not private")
        return {"status":"passed","unix_modes":{"directory":"0700","file":"0600"}}
    shell=Path(env["SystemRoot"])/"System32/WindowsPowerShell/v1.0/powershell.exe"
    ps="[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false);$a=Get-Acl -LiteralPath $env:ANVILYN_ACL_TARGET; [pscustomobject]@{owner=$a.Owner;protected=$a.AreAccessRulesProtected;rules=@($a.Access | ForEach-Object {[pscustomobject]@{identity=$_.IdentityReference.Value;rights=$_.FileSystemRights.ToString();type=$_.AccessControlType.ToString();inherited=$_.IsInherited}})} | ConvertTo-Json -Depth 5 -Compress"
    observations={}
    for label,path in [("directory",directory),("file",file)]:
        # Cold Windows PowerShell/module startup can exceed the short metadata
        # budget. Keep observation mandatory, bounded and independently labelled.
        try:
            raw=release._run_metadata([str(shell),"-NoLogo","-NoProfile","-NonInteractive","-Command",ps],project,dict(env,ANVILYN_ACL_TARGET=str(path)),timeout=60)
        except release.ReleaseError:
            raise release.ReleaseError("execution_failed","Windows ACL observation failed within its 60-second bound") from None
        value=json.loads(raw.decode("utf-8-sig"))
        if not value.get("owner") or not isinstance(value.get("rules"),list) or not value["rules"]:
            raise release.ReleaseError("execution_failed","Windows audit ACL could not be observed")
        observations[label]=value
    return {"status":"observed","windows_acls":observations,"private_acl_enforced":False,
            "limitation":"Windows audit privacy inherits owner-provisioned ACLs; observation is not hardening or multi-user proof"}


def _native_cases(binary,root,context,checks,commands):
    project=root/"project with spaces Ω";project.mkdir()
    logs=root/"native-logs";logs.mkdir()
    env={key:os.environ[key] for key in ["PATH","SystemRoot","WINDIR","TEMP","TMP","TMPDIR"] if key in os.environ}
    execute=lambda args,label,success=True:_execute(binary,args,project,env,logs,label,commands,success)
    help_text=execute(["--help"],"help").decode()
    if "inspect" not in help_text or "mcp" not in help_text:raise release.ReleaseError("execution_failed","CLI help is incomplete")
    checks["cli_help"]={"status":"passed"}
    execute(["--json","init"],"init")
    config=project/"anvilyn.toml";original=release._read(config,65536)
    execute(["--json","init"],"init-no-overwrite",False)
    if release._read(config,65536)!=original:raise release.ReleaseError("execution_failed","Init overwrote existing configuration")
    checks["configuration_init"]={"status":"passed","no_overwrite":True}
    (project/"Cargo.toml").write_text('[package]\nname="native-fixture"\nversion="0.1.0"\n')
    shown=json.loads(execute(["--json","--config",str(config),"config","show"],"config-show"))
    if not Path(shown["filesystem"]["root"]).samefile(project):raise release.ReleaseError("execution_failed","Configuration root did not resolve correctly")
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
        report["limitations"]=[v.get("limitation",v.get("reason")) for v in report["checks"].values() if v["status"] in {"observed","skipped"}]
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
