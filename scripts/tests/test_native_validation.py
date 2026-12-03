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
    def test_verification_counter_matches_lf_utf8_framing_and_invalid_operation_types(self):
        good=b'{"timestamp_ms":1,\r"operation":"runtime_stop","outcome":"success","duration_ms":0}\n'
        value=native._verification_source_summary(good,1,"active")
        self.assertEqual((value["valid_records"],value["invalid_records"]),(1,0))
        object_operation=b'{"timestamp_ms":1,"operation":{},"outcome":"success","duration_ms":0}\n'
        value=native._verification_source_summary(object_operation,1,"active")
        self.assertEqual((value["valid_records"],value["invalid_records"]),(0,1))
        utf16=good.decode().encode("utf-16")
        value=native._verification_source_summary(utf16,1,"active")
        self.assertEqual(value["valid_records"],0)
        self.assertGreater(value["invalid_records"],0)
        self.assertEqual(native._verification_source_summary(b"",1,"active")["invalid_records"],0)

    def test_selected_verification_evidence_requires_exact_safe_summary(self):
        import copy
        source={"ordinal":1,"kind":"active","bytes":0,"valid_records":0,"invalid_records":0,"snapshot_integrity":None}
        value={"schema_version":1,"scope":"owner_audit_verification","verified":True,"status":"verified","code":"audit_selected_evidence_verified",
               "remediation":"Selected records match the metadata schema and selected snapshots match their local intents; authenticity, completeness, chronology and reset completion remain unassessed.",
               "requested_sources":1,"sources":[source],"all_selected_schema_valid":True,"all_selected_snapshot_integrity_verified":None,
               "maximum_sources":16,"maximum_source_bytes":16*1024*1024,"maximum_total_bytes":32*1024*1024,"mutation_performed":False,
               "not_assessed":["record_authenticity","historical_completeness","cross_source_chronology","record_deduplication","reset_completion","unselected_evidence","future_write_success","power_loss_durability","client_connectivity"]}
        native._require_audit_verification(json.dumps(value).encode(),[source])
        for change in ["extra", "hash", "label", "boolean_count", "boolean_version", "mutation", "authenticity", "records", "schema", "remediation"]:
            bad=copy.deepcopy(value)
            if change=="extra":bad["private_path"]="PRIVATE_CANARY"
            elif change=="hash":bad["sources"][0]["sha256"]="0"*64
            elif change=="label":bad["sources"][0]["label"]="private-label"
            elif change=="boolean_count":bad["sources"][0]["valid_records"]=False
            elif change=="boolean_version":bad["schema_version"]=True
            elif change=="mutation":bad["mutation_performed"]=True
            elif change=="authenticity":bad["not_assessed"].remove("record_authenticity")
            elif change=="records":bad["sources"][0]["valid_records"]=1
            elif change=="schema":bad["all_selected_schema_valid"]=False
            else:bad["remediation"]="PRIVATE_CANARY"
            with self.subTest(change=change),self.assertRaises(release.ReleaseError):
                native._require_audit_verification(json.dumps(bad).encode(),[source])
        duplicate=json.dumps(value).replace('"schema_version": 1','"schema_version": 1, "schema_version": 1').encode()
        with self.assertRaises(release.ReleaseError):native._require_audit_verification(duplicate,[source])

    def test_preview_mutations_are_rejected_without_discarding_evidence(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            config = root / "anvilyn.toml"
            config.write_text("original configuration")
            before = native._preview_snapshot(root)
            native._require_preview_unchanged(root, before)
            config.write_text("changed configuration")
            with self.assertRaises(release.ReleaseError):
                native._require_preview_unchanged(root, before)
            self.assertEqual(config.read_text(), "changed configuration")
            config.write_text("original configuration")
            (root / ".anvilyn").mkdir()
            with self.assertRaises(release.ReleaseError):
                native._require_preview_unchanged(root, before)
            self.assertTrue((root / ".anvilyn").is_dir())

    def test_preview_launch_matches_identity_and_rejects_relative_or_different_objects(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            binary = root / "anvilyn.exe"
            config = root / "anvilyn.toml"
            other = root / "different.toml"
            for file in [binary, config, other]:
                file.write_text("fixture; never executed")
            spellings = [str(config), str(root) + os.sep + "." + os.sep + config.name]
            if os.name == "nt":
                spellings.append("\\\\?\\" + str(config))
            for spelling in spellings:
                self.assertTrue(native._preview_launch_matches(str(binary), ["--config", spelling, "mcp"], binary, config))
            elsewhere = root / "other-project"
            elsewhere.mkdir()
            linked = elsewhere / "anvilyn.toml"
            os.link(config, linked)
            for command, args in [
                (str(binary), ["--config", str(linked), "mcp"]),
                (str(binary), ["--config", str(other), "mcp"]),
                (str(binary), ["--config", config.name, "mcp"]),
                (binary.name, ["--config", str(config), "mcp"]),
                (str(other), ["--config", str(config), "mcp"]),
                (str(binary), ["--config", str(config), "mcp", "extra"]),
                (str(binary), ["--wrong", str(config), "mcp"]),
                (str(binary), ["--config", str(config), "start"]),
            ]:
                self.assertFalse(native._preview_launch_matches(command, args, binary, config))

    def test_onboarding_requires_actual_complete_lifecycle_and_fixture_policy(self):
        import copy
        names = ["project_inspect", "project_tree", "project_search", "project_context", "capabilities_list", "capabilities_inspect", "skills_list", "skills_validate", "git_inspect", "audit_recent"]
        report = {"schema_version":1, "scope":"guided_local_project_readiness", "summary":{"status":"PASS"},
                  "automatic_changes":False, "audit_lifecycle_records":True, "client_connectivity":"not_assessed",
                  "diagnostics":{"summary":{"status":"PASS"}, "health":{"ready":True}, "audit":"ready", "policy":"read_only", "runtime_lifecycle":"stopped", "mcp_tools":10,
                      "capability_decisions":[{"operation":n,"authorization":{"allowed":True,"code":"allowed"}} for n in names]}}
        def record(operation, outcome="success"):
            return {"timestamp_ms":0,"operation":operation,"outcome":outcome,"duration_ms":0}
        with tempfile.TemporaryDirectory() as d:
            project = Path(d).resolve()
            with self.assertRaises(release.ReleaseError):
                native._validate_onboarding_evidence(report, project)
            (project / ".anvilyn").mkdir()
            audit = project / ".anvilyn/audit.jsonl"
            for records in [[record("runtime_start")], [record("runtime_stop"),record("runtime_start")],
                            [record("runtime_start"),record("runtime_stop","error")],
                            [record("runtime_start"),record("project_inspect"),record("runtime_stop")]]:
                audit.write_text("".join(json.dumps(r)+"\n" for r in records))
                with self.assertRaises(release.ReleaseError):
                    native._validate_onboarding_evidence(report, project)
            audit.write_text("".join(json.dumps(record(n))+"\n" for n in ["runtime_start","runtime_stop"]))
            native._validate_onboarding_evidence(report, project)
            wrong = copy.deepcopy(report)
            for decision in wrong["diagnostics"]["capability_decisions"]:
                decision["authorization"]["allowed"] = False
            wrong["diagnostics"]["mcp_tools"] = 0
            with self.assertRaises(release.ReleaseError):
                native._validate_onboarding_evidence(wrong, project)
            wrong = copy.deepcopy(report)
            wrong["diagnostics"]["capability_decisions"][0]["operation"] = "different"
            with self.assertRaises(release.ReleaseError):
                native._validate_onboarding_evidence(wrong, project)

    def test_incomplete_cli_help_retains_actual_bounded_output_before_failure(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            checks, commands = {}, []
            with self.assertRaises(release.ReleaseError):
                native._native_cases(Path(sys.executable), root, {}, checks, commands)
            self.assertEqual(checks["cli_help"]["status"], "failed")
            self.assertIn("usage", checks["cli_help"]["stdout"].lower())
            self.assertLessEqual(len(checks["cli_help"]["stdout"]), 8192)
            self.assertEqual(commands[0]["case"], "help")
            self.assertEqual(commands[0]["exit_code"], 0)
            self.assertTrue(Path(commands[0]["stdout_log"]).is_file())

    def test_repeated_cli_help_capture_matches_pipe_and_retains_complete_commands(self):
        binary = Path(os.environ.get("ANVILYN_RELEASE_TEST_BINARY", SCRIPTS.parent / "target/debug" / ("anvilyn.exe" if os.name == "nt" else "anvilyn"))).resolve()
        if not binary.is_file():
            if os.environ.get("CI"):
                self.fail("Native CLI missing in CI")
            self.skipTest("Build anvilyn-cli for real help capture validation")
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            project = root / "project with spaces Ω"
            logs = root / "logs"
            project.mkdir()
            logs.mkdir()
            env = {key: os.environ[key] for key in ["PATH", "SystemRoot", "WINDIR", "TEMP", "TMP", "TMPDIR"] if key in os.environ}
            commands = []
            for index in range(32):
                reference = subprocess.run([str(binary), "--help"], cwd=project, env=env, capture_output=True, timeout=15)
                self.assertEqual(reference.returncode, 0, reference.stderr[:8192])
                for command in [b"inspect", b"mcp", b"onboard", b"client"]:
                    self.assertIn(command, reference.stdout, reference.stdout[:8192])
                actual = native._execute(binary, ["--help"], project, env, logs, "repeat-" + str(index), commands)
                self.assertEqual(actual, reference.stdout, "round=" + str(index) + " actual=" + repr(actual[:8192]) + " reference=" + repr(reference.stdout[:8192]))
            self.assertEqual(len(commands), 32)
            self.assertTrue(all(row["exit_code"] == 0 for row in commands))
            print(json.dumps({"verification":"cli-help-capture-stress", "rounds":32, "invocations":64,
                              "stdout_bytes":len(reference.stdout), "stdout_sha256":hashlib.sha256(reference.stdout).hexdigest(),
                              "binary_sha256":hashlib.sha256(binary.read_bytes()).hexdigest()}))

    def test_context_native_acceptance_rejects_self_reported_or_raw_sensitive_hashes(self):
        import copy
        root = "canonical-root-fixture"
        text = "bounded-audit-flow"
        value = {"schema_version":1,"scope":"task_context_plan","view_format":"sanitized_lines_v1",
                 "root_binding_sha256":hashlib.sha256(b"anvilyn:root:v1\0"+root.encode()).hexdigest(),
                 "stats":{"selected_bytes":len(text),"redacted_lines":1},
                 "fragments":[{"path":"focus.txt","line_start":1,"line_end":1,"text":text,
                    "score":1,"reasons":["content_match"],"end_line_truncated":False,
                    "excerpt_sha256":hashlib.sha256(text.encode()).hexdigest(),
                    "source_sha256":hashlib.sha256(b'anvilyn:sanitized-lines:v1\0"bounded-audit-flow"\nnull\n"source footer"\n').hexdigest()}]}
        native._require_context_plan(value, root)
        for field in ["source_sha256","excerpt_sha256","text","path"]:
            bad = copy.deepcopy(value)
            bad["fragments"][0][field] = "private-input-canary"
            with self.assertRaises(release.ReleaseError):
                native._require_context_plan(bad, root)
        bad = copy.deepcopy(value)
        bad["fragments"] = []
        with self.assertRaises(release.ReleaseError):
            native._require_context_plan(bad, root)

    def test_context_audit_requires_new_ordered_pairs_not_historical_success(self):
        def row(operation,outcome):
            return json.dumps({"timestamp_ms":0,"operation":operation,"outcome":outcome,"duration_ms":0}).encode()+b"\n"
        legacy=row("project_context","success")
        new=[]
        for outcome in ["success"]*5+["denied"]*2:
            new.extend([row("runtime_start","success"),row("project_context","started"),row("project_context",outcome),row("runtime_stop","success")])
        self.assertEqual(native._require_context_audit_delta(legacy,legacy+b"".join(new)),28)
        with self.assertRaises(release.ReleaseError):
            native._require_context_audit_delta(legacy,legacy+b"".join(new[:5]+new[6:]))
        with self.assertRaises(release.ReleaseError):
            native._require_context_audit_delta(legacy,b"".join(new))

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

    def test_recovery_evidence_requires_exact_private_original_intent_and_new_event(self):
        import copy
        original=b'private-invalid-record\xff'
        event={"timestamp_ms":1,"operation":"audit_recover","outcome":"success","duration_ms":0}
        intent={"schema_version":1,"archive":"recovery-native.jsonl","original_sha256":release._sha(original),"original_bytes":len(original),"intent":"verified_snapshot_before_active_reset; completion_not_attested"}
        output={"schema_version":1,"scope":"owner_audit_recovery","active_reset_recorded":True,"snapshot":intent}
        native._require_recovered_snapshot(original,original,json.dumps(intent).encode(),(json.dumps(event)+"\n").encode(),json.dumps(output).encode())
        for mutation in ["snapshot","hash","bytes","operation","extra","empty","completion","schema_bool","output_schema_bool"]:
            with self.subTest(mutation=mutation):
                i=copy.deepcopy(intent);e=copy.deepcopy(event);o=copy.deepcopy(output);snapshot=original;active=None
                if mutation=="snapshot":snapshot=original[:-1]
                elif mutation=="hash":i["original_sha256"]="0"*64
                elif mutation=="bytes":i["original_bytes"]+=1
                elif mutation=="operation":e["operation"]="runtime_start"
                elif mutation=="extra":e["secret"]="canary"
                elif mutation=="empty":active=b""
                elif mutation=="schema_bool":i["schema_version"]=True
                elif mutation=="output_schema_bool":o["schema_version"]=True
                else:o["active_reset_recorded"]=False
                with self.assertRaises(release.ReleaseError):native._require_recovered_snapshot(original,snapshot,json.dumps(i).encode(),active if active is not None else (json.dumps(e)+"\n").encode(),json.dumps(o).encode())

    def test_recovery_independent_verifier_rejects_wrong_types_duplicates_and_framing(self):
        raw=b"original"
        intent={"schema_version":1,"archive":"recovery-native.jsonl","original_sha256":release._sha(raw),"original_bytes":len(raw),"intent":"verified_snapshot_before_active_reset; completion_not_attested"}
        output={"schema_version":1,"scope":"owner_audit_recovery","active_reset_recorded":True,"snapshot":intent}
        for active in [b'{"timestamp_ms":"PRIVATE","operation":"audit_recover","outcome":"success","duration_ms":false}\n',b'{"timestamp_ms":1,"operation":"fake","operation":"audit_recover","outcome":"success","duration_ms":0}\n',b'{"timestamp_ms":1,"operation":"audit_recover","outcome":"success","duration_ms":0}']:
            with self.subTest(active=active):
                with self.assertRaises(release.ReleaseError):native._require_recovered_snapshot(raw,raw,json.dumps(intent).encode(),active,json.dumps(output).encode())

    def test_recovery_requires_successful_actual_inspection_not_a_storage_error(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d).resolve()
            good={"result":{"isError":False,"structuredContent":{"root":str(root),"read_only":True,"technologies":["Rust"]}}}
            native._require_recovery_inspection(good,root)
            for bad in [{"result":{"isError":True,"structuredContent":{"error":{"code":"storage_error"}}}},{"result":{"isError":False,"structuredContent":{}}}]:
                with self.assertRaises(release.ReleaseError):native._require_recovery_inspection(bad,root)

    def test_recovery_privacy_checks_both_captured_channels(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d).resolve();(root/"case.stdout").write_bytes(b"{}");(root/"case.stderr").write_bytes(b"NATIVE_RECOVERY_PRIVATE_CANARY")
            with self.assertRaises(release.ReleaseError):native._require_recovery_channels(root,"case")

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
            self.assertEqual(value["checks"]["client_preview"]["native_toml_syntax"], "passed" if native.tomllib is not None else "unavailable")
            self.assertEqual(value["checks"]["guided_onboarding"]["actual_audit_records"], 2)
            for control in ["valid_snapshots_and_order","actual_shared_lock_refusal"]:
                with self.subTest(control=control):
                    self.assertIs(value["checks"]["audit_verification"][control],True)
            self.assertEqual(value["execution_kind"],"local_calibration")
            self.assertFalse(value["native_github_execution"])
            self.assertEqual(value["checks"]["audit_permission_rejections"],{"status":"passed","case_count":2,"data_and_security_unchanged":True})
            for name in ["cli_help","configuration_init","runtime_lifecycle","mcp_discovery","read_only_inspection","permission_denial","filesystem_confinement","portable_path_denials","audit","client_preview","guided_onboarding","task_context","audit_recovery","audit_verification"]:
                self.assertEqual(value["checks"][name]["status"],"passed",name)

if __name__=="__main__":unittest.main()
