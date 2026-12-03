import hashlib
import gzip
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
import zipfile

MODULE = Path(__file__).resolve().parents[1] / "release.py"
spec = importlib.util.spec_from_file_location("release", MODULE)
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)

class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve() / "source"
        self.root.mkdir()
        for name in release.PAYLOAD_FILES:
            p = self.root / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text("fixture " + name + "\n")
        self.binary = self.root / "target/release/anvilyn"
        self.binary.parent.mkdir(parents=True)
        self.binary.write_bytes(b"synthetic binary; never executed")
        self.output = Path(self.temp.name).resolve() / "candidates"
        self.identity = {"version": "0.1.0", "source_revision": "1" * 40, "source_dirty": True,
                         "os": "macos", "architecture": "arm64", "cargo": "fixture"}

    def build(self, fmt="tar.gz"):
        return release.package(self.root, self.binary, self.output, self.identity, fmt)

    def assert_error(self, code, operation):
        with self.assertRaises(release.ReleaseError) as error:
            operation()
        self.assertEqual(error.exception.code, code)
        return str(error.exception)

    def test_tar_and_zip_roundtrip_include_notices_guides_and_payload_hashes(self):
        for fmt in ["tar.gz", "zip"]:
            with self.subTest(fmt=fmt):
                output = self.build(fmt)
                info = release.verify(Path(output["archive"]), Path(output["checksum"]))
                self.assertEqual(info["version"], "0.1.0")
                self.assertTrue(info["source_dirty"])
                self.assertEqual(info["payload_sha256"]["anvilyn"], hashlib.sha256(self.binary.read_bytes()).hexdigest())
                self.assertIn("THIRD_PARTY_NOTICES.txt", info["payload_sha256"])
                self.assertIn("docs/CONFIGURATION.md", info["payload_sha256"])

    def test_notice_provenance_and_maintainer_decisions_are_required_archive_payloads(self):
        required = {'docs/MAINTAINER_DECISIONS.md'} | {
            'docs/third-party/winapi-gnu-0.4.0/' + name
            for name in ['LICENSE-MIT', 'LICENSE-APACHE', 'provenance.json', 'source-members.json']}
        result = self.build()
        info = release.verify(Path(result['archive']), Path(result['checksum']))
        self.assertTrue(required.issubset(info['payload_sha256']))

    def test_guided_onboarding_and_project_fixture_are_required_candidate_payloads(self):
        required = {"docs/ONBOARDING.md", "examples/project-understanding/README.md",
                    "examples/project-understanding/anvilyn.toml", "examples/project-understanding/package.json",
                    "examples/project-understanding/src/index.js"}
        result = self.build()
        info = release.verify(Path(result["archive"]), Path(result["checksum"]))
        self.assertTrue(required.issubset(info["payload_sha256"]))
        self.assertLessEqual(len(info["payload_sha256"]) + 1, 64)

    def test_context_planning_guide_is_a_verified_required_payload(self):
        result = self.build()
        info = release.verify(Path(result["archive"]), Path(result["checksum"]))
        self.assertIn("docs/CONTEXT_PLANNING.md", info["payload_sha256"])
        self.assertLessEqual(len(info["payload_sha256"]) + 1, 64)

    def test_existing_output_is_preserved(self):
        result = self.build()
        archive = Path(result["archive"]); before = archive.read_bytes()
        self.assert_error("output_exists", lambda: self.build())
        self.assertEqual(archive.read_bytes(), before)

    def test_existing_checksum_alone_is_preserved_before_writing_archive(self):
        self.output.mkdir()
        target = self.output / "anvilyn-0.1.0-macos-arm64.tar.gz.sha256"
        target.write_text("existing history\n")
        self.assert_error("output_exists", lambda: self.build())
        self.assertEqual(target.read_text(), "existing history\n")
        self.assertFalse(target.with_suffix("").exists())

    def test_missing_required_notice_fails_before_output_creation(self):
        # Renaming this generated fixture is non-destructive and preserves its bytes.
        path = self.root / "THIRD_PARTY_NOTICES.txt"
        path.rename(path.with_suffix(".missing"))
        self.assert_error("input_unavailable", lambda: self.build())
        self.assertFalse(self.output.exists())

    @unittest.skipUnless(hasattr(__import__('os'), 'symlink'), "symlink unavailable")
    def test_symlink_inputs_and_output_ancestors_are_denied(self):
        import os
        path = self.root / "LICENSE"
        path.rename(self.root / "original-license")
        try:
            os.symlink("original-license", path)
        except OSError:
            self.skipTest("OS denies symlink creation")
        self.assert_error("unsafe_path", lambda: self.build())
        self.assertFalse(self.output.exists())

    def test_invalid_identity_cannot_create_traversing_archive_name(self):
        self.identity["version"] = "../../escape"
        self.assert_error("invalid_input", lambda: self.build())
        self.assertFalse(self.output.exists())

    def test_checksum_tampering_is_denied_without_execution(self):
        result = self.build(); archive=Path(result["archive"])
        archive.write_bytes(archive.read_bytes()+b"tamper")
        self.assert_error("checksum_mismatch", lambda: release.verify(archive, Path(result["checksum"])))

    def test_checksum_sidecar_requires_exact_lf_bytes(self):
        result=self.build()
        checksum=Path(result["checksum"])
        original=checksum.read_bytes()
        self.assertTrue(original.endswith(b"\n"))
        self.assertNotIn(b"\r",original)
        checksum.write_bytes(original.replace(b"\n",b"\r\n"))
        self.assert_error("checksum_mismatch",lambda:release.verify(Path(result["archive"]),checksum))

    def malicious_tar(self, members):
        self.output.mkdir()
        archive=self.output/"malicious.tar.gz"
        # Write adversarial headers directly: Python 3.13+ refuses a nonempty
        # regular entry without fileobj, but this fixture deliberately omits it.
        with gzip.open(archive,"wb") as output:
            for entry, data in members:
                output.write(entry.tobuf(format=tarfile.USTAR_FORMAT))
                if data is not None:
                    self.assertEqual(len(data),entry.size)
                    output.write(data)
                    output.write(b"\0"*((-len(data))%512))
            output.write(b"\0"*1024)
        checksum=self.output/"malicious.tar.gz.sha256"
        checksum.write_bytes((hashlib.sha256(archive.read_bytes()).hexdigest()+"  "+archive.name+"\n").encode("ascii"))
        return archive,checksum

    def test_traversal_symlink_and_duplicate_members_are_denied(self):
        cases=["../escape","/absolute","prefix/../../escape","prefix\\..\\escape"]
        for index,name in enumerate(cases):
            self.output=Path(self.temp.name).resolve()/str(index)
            entry=tarfile.TarInfo(name);entry.size=1
            a,c=self.malicious_tar([(entry,b"x")])
            self.assert_error("invalid_archive",lambda:release.verify(a,c))
        self.output=Path(self.temp.name).resolve()/"symlink"
        entry=tarfile.TarInfo("prefix/link");entry.type=tarfile.SYMTYPE;entry.linkname="/outside"
        a,c=self.malicious_tar([(entry,None)])
        self.assert_error("invalid_archive",lambda:release.verify(a,c))
        self.output=Path(self.temp.name).resolve()/"duplicate"
        entry=tarfile.TarInfo("prefix/LICENSE");entry.size=1
        a,c=self.malicious_tar([(entry,b"x"),(entry,b"x")])
        self.assert_error("invalid_archive",lambda:release.verify(a,c))

    def test_declared_oversized_member_is_rejected_before_payload_read(self):
        entry=tarfile.TarInfo("prefix/huge");entry.size=release.MAX_PAYLOAD_BYTES+1
        a,c=self.malicious_tar([(entry,None)])
        self.assertEqual(len(gzip.decompress(a.read_bytes())),1536)
        self.assert_error("invalid_archive",lambda:release.verify(a,c))

    def test_payload_tampering_with_recomputed_outer_checksum_is_rejected(self):
        result=self.build("zip");archive=Path(result["archive"])
        with zipfile.ZipFile(archive) as original:
            entries=original.infolist()
            data={e.filename:original.read(e) for e in entries}
        name=next(n for n in data if n.endswith("/LICENSE"));data[name]=b"replaced"
        # This test owns the generated candidate, not a user release artifact.
        with zipfile.ZipFile(archive,"w") as output:
            for entry in entries:output.writestr(entry,data[entry.filename])
        checksum=Path(result["checksum"])
        checksum.write_bytes((hashlib.sha256(archive.read_bytes()).hexdigest()+"  "+archive.name+"\n").encode("ascii"))
        self.assert_error("invalid_archive",lambda:release.verify(archive,checksum))


class BoundaryTests(unittest.TestCase):
    setUp=ReleaseTests.setUp
    build=ReleaseTests.build
    assert_error=ReleaseTests.assert_error
    malicious_tar=ReleaseTests.malicious_tar
    def test_hidden_pax_header_cannot_request_unbounded_decompression(self):
        import gzip
        from unittest.mock import patch
        entry=tarfile.TarInfo("pax");entry.type=tarfile.XHDTYPE;entry.size=release.MAX_PAYLOAD_BYTES*4
        archive,checksum=self.malicious_tar([(entry,None)])
        original=gzip.GzipFile.read
        def bounded(stream,size=-1):
            self.assertLessEqual(size,release.MAX_PAYLOAD_BYTES+release.MAX_MANIFEST_BYTES+65536)
            self.assertGreaterEqual(size,0)
            return original(stream,size)
        with patch.object(gzip.GzipFile,"read",bounded):
            self.assert_error("invalid_archive",lambda:release.verify(archive,checksum))

    def test_boolean_schema_version_is_not_an_integer_schema_version(self):
        result=self.build("zip");archive=Path(result["archive"])
        with zipfile.ZipFile(archive) as original:
            entries=original.infolist();data={e.filename:original.read(e) for e in entries}
        info_name=next(n for n in data if n.endswith("/BUILD-INFO.json"))
        manifest=json.loads(data[info_name]);manifest["schema_version"]=True
        data[info_name]=json.dumps(manifest).encode()
        with zipfile.ZipFile(archive,"w") as output:
            for entry in entries:output.writestr(entry,data[entry.filename])
        checksum=Path(result["checksum"]);checksum.write_bytes((hashlib.sha256(archive.read_bytes()).hexdigest()+"  "+archive.name+"\n").encode("ascii"))
        self.assert_error("invalid_archive",lambda:release.verify(archive,checksum))

    def test_metadata_timeout_kills_child_and_returns_failure(self):
        import sys,time
        started=time.monotonic()
        self.assert_error("input_unavailable",lambda:release._run_metadata([sys.executable,"-c","import time;time.sleep(10)"],self.root,timeout=0.1))
        self.assertLess(time.monotonic()-started,3)

    def test_output_symlink_ancestor_cannot_redirect_writes(self):
        import os
        base=Path(self.temp.name).resolve();outside=base/"outside";outside.mkdir();link=base/"link"
        try:os.symlink(outside,link,target_is_directory=True)
        except OSError:self.skipTest("OS denies symlink creation")
        self.output=link/"redirect"
        self.assert_error("unsafe_path",lambda:self.build())
        self.assertFalse((outside/"redirect").exists())

    def test_document_limit_fails_before_output_creation(self):
        (self.root/"LICENSE").write_bytes(b"x"*(release.MAX_DOCUMENT_BYTES+1))
        self.assert_error("invalid_input",lambda:self.build())
        self.assertFalse(self.output.exists())

    def test_native_platform_mismatch_does_not_extract_or_execute(self):
        self.identity["os"]="unsupported"
        result=self.build();work=Path(self.temp.name).resolve()/"should-not-exist"
        self.assert_error("invalid_input",lambda:release.smoke(Path(result["archive"]),Path(result["checksum"]),work))
        self.assertFalse(work.exists())


    def test_zip_directory_budget_precedes_zipinfo_allocation(self):
        from unittest.mock import patch
        self.output.mkdir();archive=self.output/"many.zip"
        with zipfile.ZipFile(archive,"w") as output:
            for i in range(release.MAX_MEMBERS+1):output.writestr("prefix/"+str(i),b"")
        checksum=Path(str(archive)+".sha256");checksum.write_bytes((hashlib.sha256(archive.read_bytes()).hexdigest()+"  "+archive.name+"\n").encode("ascii"))
        with patch.object(zipfile.ZipFile,"__init__",side_effect=AssertionError("Reject directory budget before allocating ZipInfo records")):
            self.assert_error("invalid_archive",lambda:release.verify(archive,checksum))


class NativeReleaseTests(unittest.TestCase):
    setUp = ReleaseTests.setUp
    build = ReleaseTests.build
    def test_native_cli_candidate_extraction_and_smoke(self):
        import os, platform, subprocess, sys
        native = Path(os.environ.get("ANVILYN_RELEASE_TEST_BINARY", Path(__file__).resolve().parents[2] / "target/debug" / ("anvilyn.exe" if os.name == "nt" else "anvilyn")))
        if not native.is_file():
            if os.environ.get("CI"):
                self.fail("Native ANVILYN binary is required for CI release acceptance")
            self.skipTest("Build anvilyn-cli before the native candidate integration test")
        self.binary = native
        self.identity["os"] = {"darwin":"macos","linux":"linux","win32":"windows"}[sys.platform]
        self.identity["architecture"] = {"aarch64":"arm64","AMD64":"x86_64"}.get(platform.machine(),platform.machine().lower())
        result = self.build()
        completed=subprocess.run([sys.executable,str(MODULE),"verify",result["archive"],"--smoke","--work-directory",str(Path(self.temp.name).resolve()/"verification")],capture_output=True,text=True,timeout=30)
        self.assertEqual(completed.returncode,0,completed.stderr)
        checked=json.loads(completed.stdout)
        self.assertTrue(checked["doctor_ready"])
        self.assertEqual(checked["mcp_tools"],10)
        self.assertTrue(checked["path_denial"])
        self.assertTrue(Path(checked["retained_fixture"]).is_dir())

class MetadataFixtureTests(unittest.TestCase):
    def test_dependency_free_fixture_is_locked_without_running_lock_generation(self):
        import subprocess
        from unittest.mock import patch
        original = subprocess.run
        def run(command, *args, **kwargs):
            self.assertNotIn("generate-lockfile", command,
                             "Synthetic source identity fixture must not generate a lockfile")
            return original(command, *args, **kwargs)
        fixture = MetadataTests("test_clean_source_and_staged_only_changes_are_distinguished")
        self.addCleanup(fixture.doCleanups)
        with patch.object(subprocess, "run", side_effect=run):
            fixture.setUp()
            self.assertEqual((fixture.root / "rust-toolchain.toml").read_bytes(),
                             (MODULE.parents[1] / "rust-toolchain.toml").read_bytes())
            identity = release.build_identity(fixture.root, fixture.cargo)
        self.assertEqual(identity["version"], "0.1.0")
        self.assertFalse(identity["source_dirty"])

class MetadataTests(unittest.TestCase):
    def setUp(self):
        import os, shutil
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.base=Path(self.temp.name).resolve();self.root=self.base/"source";self.root.mkdir()
        wrapper=Path(__file__).resolve().parents[2]/"work/cargo"
        self.cargo=str(wrapper) if wrapper.is_file() else shutil.which("cargo")
        self.git=shutil.which("git")
        if not self.cargo or not self.git:self.skipTest("Cargo and Git are required")
        self.git=str(Path(self.git).resolve())
        self.env={k:os.environ[k] for k in ["PATH","SystemRoot","WINDIR","TEMP","TMP","TMPDIR","CARGO_HOME","RUSTUP_HOME"] if k in os.environ}
        self.env.update(GIT_CONFIG_NOSYSTEM="1",GIT_CONFIG_GLOBAL=os.devnull,GIT_CONFIG_SYSTEM=os.devnull)
        (self.root/"Cargo.toml").write_text('[package]\nname="anvilyn-cli"\nversion="0.1.0"\nedition="2024"\n')
        (self.root/"src").mkdir();self.original="pub fn fixture() {}\n";(self.root/"src/lib.rs").write_text(self.original)
        # Fixed, dependency-free fixture: lock generation is unrelated to the
        # source identity assertions and exceeded its native setup time budget.
        # Real build_identity still invokes Cargo metadata --locked --offline.
        (self.root/"Cargo.lock").write_bytes(
            b'version = 4\n\n[[package]]\nname = "anvilyn-cli"\nversion = "0.1.0"\n')
        (self.root/"rust-toolchain.toml").write_bytes((MODULE.parents[1]/"rust-toolchain.toml").read_bytes())
        self.command("init","--quiet")
        self.command("add","--all")
        self.command("-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","--quiet","-m","synthetic release metadata fixture")

    def command(self,*args):
        import subprocess,os
        try:
            return subprocess.check_output([self.git,"-c","core.hooksPath="+os.devnull,"-c","init.templateDir=",*args],cwd=self.root,env=self.env,stderr=subprocess.PIPE,timeout=15)
        except subprocess.CalledProcessError as error:
            self.fail("Synthetic fixture Git failed: "+error.stderr.decode("utf-8",errors="replace")[:4096])

    def test_repository_checkout_policy_preserves_blob_bytes_with_autocrlf(self):
        attributes=MODULE.parents[1]/".gitattributes"
        self.command("config","core.autocrlf","false")
        (self.root/".gitattributes").write_bytes(attributes.read_bytes())
        expected=self.original.encode("utf-8")
        (self.root/"src/lib.rs").write_bytes(expected)
        self.command("add",".gitattributes","src/lib.rs")
        self.command("-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","--quiet","-m","synthetic byte-preserving checkout")
        self.command("config","core.autocrlf","true")
        exported=self.base/"checkout"
        self.command("-c","core.autocrlf=true","clone","--local","--no-hardlinks","--quiet",str(self.root),str(exported))
        self.assertEqual((exported/"src/lib.rs").read_bytes(),expected)
        self.assertFalse(release.build_identity(self.root,self.cargo)["source_dirty"])

    def test_clean_source_and_staged_only_changes_are_distinguished(self):
        self.assertFalse(release.build_identity(self.root,self.cargo)["source_dirty"])
        file=self.root/"src/lib.rs";file.write_text(self.original+"pub const ADDED:u8=1;\n")
        self.command("add","src/lib.rs");file.write_text(self.original)
        self.assertTrue(release.build_identity(self.root,self.cargo)["source_dirty"])

    @unittest.skipUnless(__import__('os').name=="posix","POSIX executable modes")
    def test_executable_mode_only_change_is_dirty(self):
        self.command("config","core.filemode","true")
        (self.root/"src/lib.rs").chmod(0o755)
        self.assertTrue(release.build_identity(self.root,self.cargo)["source_dirty"])

    @unittest.skipUnless(__import__('os').name=="posix","POSIX executable fixture")
    def test_default_cargo_never_executes_a_project_local_candidate(self):
        import os
        from unittest.mock import patch
        marker=self.base/"fake-cargo-executed"
        fake=self.root/"cargo";fake.write_text("#!/bin/sh\n/usr/bin/touch "+str(marker)+"\nexit 1\n");fake.chmod(0o755)
        with patch.dict(os.environ,{"PATH":str(self.root)+os.pathsep+"/usr/bin"+os.pathsep+"/bin"}):
            try:release.build_identity(self.root,"cargo")
            except release.ReleaseError:pass
        self.assertFalse(marker.exists())

    @unittest.skipUnless(__import__('os').name=="posix","POSIX command proxy fixture")
    def test_external_command_proxy_keeps_its_invocation_name(self):
        import os,sys
        trusted=self.base/"trusted-bin";trusted.mkdir()
        dispatcher=trusted/"dispatcher"
        dispatcher.write_text("#!"+sys.executable+"\nimport sys,pathlib\nprint(pathlib.Path(sys.argv[0]).name)\n")
        dispatcher.chmod(0o755);proxy=trusted/"cargo";os.symlink(dispatcher,proxy)
        selected=release._external_tool(str(proxy),self.root,explicit_path=True)
        self.assertEqual(release._run_metadata([selected,"--version"],self.root).decode().strip(),"cargo")

    @unittest.skipUnless(__import__('os').name=="posix","POSIX symlink fixture")
    def test_default_command_proxy_inside_project_is_not_selected(self):
        import os,sys
        from unittest.mock import patch
        trusted=self.base/"trusted-bin";trusted.mkdir()
        dispatcher=trusted/"dispatcher";dispatcher.write_text("#!"+sys.executable+"\nprint('fixture')\n");dispatcher.chmod(0o755)
        os.symlink(dispatcher,self.root/"cargo")
        with patch.dict(os.environ,{"PATH":str(self.root)}):
            try:selected=release._external_tool("cargo",self.root)
            except release.ReleaseError:return
            self.assertNotEqual(Path(selected).resolve(),dispatcher.resolve())
            self.assertNotIn(self.root,Path(selected).parents)


    @unittest.skipUnless(__import__('os').name=="posix","POSIX lazy-fetch helper fixture")
    def test_git_metadata_cannot_lazy_fetch_or_execute_transport_helpers(self):
        oid=self.command("rev-parse","HEAD^{tree}").decode().strip()
        obj=self.root/".git/objects"/oid[:2]/oid[2:];obj.rename(self.base/"held-tree-object")
        marker=self.base/"lazy-helper-executed"
        for key,value in [("remote.origin.url","ext::/usr/bin/touch "+str(marker)),("remote.origin.promisor","true"),("extensions.partialClone","origin"),("protocol.ext.allow","always")]:
            self.command("config",key,value)
        with self.assertRaises(release.ReleaseError):release.build_identity(self.root,self.cargo)
        self.assertFalse(marker.exists())

if __name__=="__main__":
    unittest.main()
