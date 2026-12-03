import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import unittest

SCRIPTS=Path(__file__).resolve().parents[1]
if str(SCRIPTS) not in sys.path:sys.path.insert(0,str(SCRIPTS))
import native_validation as native
import release

class NativeValidationTests(unittest.TestCase):
    def private_acl(self):
        sid="S-1-5-21-1-2-3-1000"
        return {"owner_sid":sid,"current_user_sid":sid,"protected":True,"rules":[{"sid":sid,"mask":0x001f01ff,"type":"Allow","inherited":False,"inheritance":0,"propagation":0}]}

    def test_windows_acl_acceptance_requires_protected_exact_current_user_policy(self):
        native._validate_windows_acl(self.private_acl())

    def test_windows_acl_acceptance_rejects_every_unexpected_security_property(self):
        import copy
        for mutation in ["owner","null","extra","principal","inherited","protection","mask","deny","inheritance","propagation"]:
            with self.subTest(mutation=mutation):
                value=copy.deepcopy(self.private_acl())
                if mutation=="owner":value["owner_sid"]="S-1-5-18"
                elif mutation=="null":value["rules"]=None
                elif mutation=="extra":value["rules"].append(dict(value["rules"][0],sid="S-1-1-0"))
                elif mutation=="principal":value["rules"][0]["sid"]="S-1-5-32-544"
                elif mutation=="inherited":value["rules"][0]["inherited"]=True
                elif mutation=="protection":value["protected"]=False
                elif mutation=="mask":value["rules"][0]["mask"]=0x00120089
                elif mutation=="deny":value["rules"][0]["type"]="Deny"
                elif mutation=="inheritance":value["rules"][0]["inheritance"]=3
                else:value["rules"][0]["propagation"]=1
                with self.assertRaises(release.ReleaseError):native._validate_windows_acl(value)

    def test_windows_acl_observation_errors_never_count_as_enforcement(self):
        for value in [None,{},True,{"owner_sid":"S-1-5-21-1","current_user_sid":"S-1-5-21-1","protected":True,"rules":[]}]:
            with self.subTest(value=value):
                with self.assertRaises(release.ReleaseError):native._validate_windows_acl(value)

    def test_local_cannot_claim_github_execution(self):
        with self.assertRaises(release.ReleaseError) as e:
            native.runner_context("linux",environment={},host_platform="linux")
        self.assertEqual(e.exception.code,"runner_required")

    def test_wrong_host_cannot_claim_linux(self):
        env={"GITHUB_ACTIONS":"true","RUNNER_ENVIRONMENT":"github-hosted","RUNNER_OS":"Linux","GITHUB_RUN_ID":"123","GITHUB_RUN_ATTEMPT":"1","GITHUB_JOB":"native","GITHUB_REPOSITORY":"example/repo","GITHUB_SHA":"1"*40}
        with self.assertRaises(release.ReleaseError) as e:
            native.runner_context("linux",environment=env,host_platform="darwin")
        self.assertEqual(e.exception.code,"platform_mismatch")

    def test_metadata_parser_requires_run_identity_and_hosted_runner(self):
        env={"GITHUB_ACTIONS":"true","RUNNER_ENVIRONMENT":"self-hosted","RUNNER_OS":"Windows"}
        with self.assertRaises(release.ReleaseError):native.runner_context("windows",environment=env,host_platform="win32")

    def test_local_mode_is_labelled_local_even_with_ci_variables(self):
        context=native.runner_context("macos",True,{"GITHUB_ACTIONS":"true"},"darwin")
        self.assertEqual(context["execution_kind"],"local_calibration")
        self.assertFalse(context["native_github_execution"])

    def test_hosted_metadata_retains_actual_image_and_run_fields(self):
        env={"GITHUB_ACTIONS":"true","RUNNER_ENVIRONMENT":"github-hosted","RUNNER_OS":"Linux","RUNNER_ARCH":"X64","GITHUB_RUN_ID":"123","GITHUB_RUN_ATTEMPT":"2","GITHUB_JOB":"native","GITHUB_REPOSITORY":"example/repo","GITHUB_SHA":"1"*40,"ImageOS":"ubuntu24","ImageVersion":"fixture-image"}
        context=native.runner_context("linux",environment=env,host_platform="linux")
        self.assertEqual(context["run_id"],"123")
        self.assertEqual(context["image_version"],"fixture-image")
        self.assertEqual(context["execution_kind"],"github_hosted")

    def test_candidate_directory_must_contain_exactly_one_archive_pair(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(release.ReleaseError) as e:native.validate_candidate(Path(d).resolve(),"a"*64,"1"*40)
        self.assertEqual(e.exception.code,"candidate_missing")

    def test_downloaded_pair_is_bound_to_external_hash_and_source_revision(self):
        with tempfile.TemporaryDirectory() as d:
            base=Path(d).resolve();source=base/"source";source.mkdir()
            for name in release.PAYLOAD_FILES:
                p=source/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text("fixture")
            binary=source/"binary";binary.write_bytes(b"not executed")
            identity={"version":"0.1.0","source_revision":"1"*40,"source_dirty":False,"os":"linux","architecture":"x86_64","cargo":"fixture"}
            result=release.package(source,binary,base/"download",identity)
            directory=base/"download"
            with self.assertRaises(release.ReleaseError) as e:native.validate_candidate(directory,"b"*64,"1"*40)
            self.assertEqual(e.exception.code,"artifact_mismatch")
            with self.assertRaises(release.ReleaseError) as e:native.validate_candidate(directory,result["sha256"],"2"*40)
            self.assertEqual(e.exception.code,"source_mismatch")
            verified=native.validate_candidate(directory,result["sha256"],"1"*40)
            self.assertEqual(verified["manifest"]["source_revision"],"1"*40)

    def test_missing_hosted_context_writes_failed_evidence_without_execution(self):
        with tempfile.TemporaryDirectory() as d:
            base=Path(d).resolve();evidence=base/"evidence.json"
            from unittest.mock import patch
            with patch.dict(os.environ,{},clear=True):
                with self.assertRaises(release.ReleaseError):
                    native.run_validation(base,"linux","a"*64,"1"*40,evidence)
            value=json.loads(evidence.read_text())
            self.assertEqual(value["status"],"failed")
            self.assertFalse(value["native_github_execution"])

    def test_hosted_dirty_candidate_is_rejected_before_execution(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as d:
            base=Path(d).resolve();evidence=base/"evidence.json"
            with patch.dict(os.environ,{"GITHUB_SHA":"1"*40}), patch.object(native,"runner_context",return_value={"execution_kind":"github_hosted"}), patch.object(native,"validate_candidate",return_value={"manifest":{"source_dirty":True}}), patch.object(release,"smoke") as smoke:
                with self.assertRaises(release.ReleaseError) as error:
                    native.run_validation(base,"windows","a"*64,"1"*40,evidence,artifact_id="123")
            self.assertEqual(error.exception.code,"source_mismatch")
            smoke.assert_not_called()
            self.assertFalse(json.loads(evidence.read_text())["native_github_execution"])

    def test_existing_evidence_is_preserved_before_any_validation(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as d:
            base=Path(d).resolve();evidence=base/"existing.json";evidence.write_text("existing evidence")
            current={"darwin":"macos","linux":"linux","win32":"windows"}[sys.platform]
            with patch.object(native,"validate_candidate",side_effect=AssertionError("Existing report must block validation")) as validate:
                with self.assertRaises(release.ReleaseError) as error:
                    native.run_validation(base,current,"a"*64,"1"*40,evidence,True)
            validate.assert_not_called()
            self.assertEqual(error.exception.code,"output_exists")
            self.assertEqual(evidence.read_text(),"existing evidence")

    def test_available_host_runs_downloaded_artifact_without_native_claim(self):
        os_name={"darwin":"macos","linux":"linux","win32":"windows"}[sys.platform]
        binary=Path(os.environ.get("ANVILYN_RELEASE_TEST_BINARY",SCRIPTS.parent/"target/debug"/("anvilyn.exe" if os.name=="nt" else "anvilyn")))
        if not binary.is_file():
            if os.environ.get("CI"):self.fail("Native CLI missing in CI")
            self.skipTest("Build anvilyn-cli for integration validation")
        with tempfile.TemporaryDirectory() as d:
            base=Path(d).resolve();source=base/"source";source.mkdir()
            for name in release.PAYLOAD_FILES:
                p=source/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text("fixture")
            identity={"version":"0.1.0","source_revision":"1"*40,"source_dirty":True,"os":os_name,"architecture":{"AMD64":"x86_64","aarch64":"arm64"}.get(platform.machine(),platform.machine().lower()),"cargo":"fixture"}
            result=release.package(source,binary,base/"download",identity)
            evidence=base/"evidence.json"
            completed=subprocess.run([sys.executable,str(SCRIPTS/"native_validation.py"),"--candidate-directory",str(base/"download"),"--expected-os",os_name,"--expected-sha256",result["sha256"],"--expected-source-sha","1"*40,"--evidence",str(evidence),"--allow-local"],capture_output=True,text=True,timeout=600 if os.name=="nt" else 180)
            self.assertEqual(completed.returncode,0,completed.stderr + (evidence.read_text() if evidence.exists() else "no retained evidence"))
            value=json.loads(evidence.read_text());self.assertEqual(value["status"],"passed")
            self.assertEqual(value["execution_kind"],"local_calibration")
            self.assertFalse(value["native_github_execution"])
            self.assertEqual(value["checks"]["audit_permission_rejections"],{"status":"passed","case_count":2,"data_and_security_unchanged":True})
            for name in ["cli_help","configuration_init","runtime_lifecycle","mcp_discovery","read_only_inspection","permission_denial","filesystem_confinement","portable_path_denials","audit"]:
                self.assertEqual(value["checks"][name]["status"],"passed",name)

if __name__=="__main__":unittest.main()
