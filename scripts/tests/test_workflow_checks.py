import json
from pathlib import Path
import sys,tempfile,unittest
SCRIPTS=Path(__file__).resolve().parents[1]
if str(SCRIPTS) not in sys.path:sys.path.insert(0,str(SCRIPTS))
import ci_checks,release_gate

class WorkflowChecks(unittest.TestCase):
    def test_failure_stops_commands_and_retains_exit_result(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d).resolve();evidence=root/"checks.json"
            records=ci_checks.run_commands([("fails",[sys.executable,"-c","raise SystemExit(7)"]),("never",[sys.executable,"-c","raise SystemExit(9)"])],root,evidence)
            self.assertEqual([r["exit_code"] for r in records],[7])
            self.assertEqual(json.loads(evidence.read_text()),records)
            self.assertFalse((root/"never.log").exists())
    def test_real_pass_and_test_count_parsing(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d).resolve()
            result=ci_checks.run_commands([("ok",[sys.executable,"-c","print('fixture')"])],root,root/"checks.json")
            self.assertEqual(result[0]["exit_code"],0)
        self.assertEqual(ci_checks.test_counts("rust-tests","test result: ok. 4 passed; 0 failed; 1 ignored;\ntest result: ok. 2 passed; 0 failed; 0 ignored;")["passed"],6)
        self.assertEqual(ci_checks.test_counts("release-tests","Ran 12 tests in 1s\nOK (skipped=2)")["skipped"],2)
        self.assertEqual(ci_checks.test_counts("release-tests","Ran 40 tests in 1s\nFAILED (failures=7, skipped=5)")["skipped"],5)
    def runs(self):
        return [{"path":path,"id":i+1,"run_number":i+1,"run_attempt":1,"head_sha":"1"*40,"head_repository":{"full_name":"example/repo"},"event":"push" if i<2 else "workflow_dispatch","status":"completed","conclusion":"success","html_url":"https://github.com/example/repo/actions/runs/"+str(i+1)} for i,path in enumerate(release_gate.REQUIRED)]
    def test_exact_revision_successful_gates(self):
        self.assertEqual(len(release_gate.select_gates(self.runs(),"example/repo","1"*40)),3)
    def test_failure_or_missing_or_foreign_gates_cannot_prepare(self):
        for mutation in ["failed","wrong-sha","foreign","missing"]:
            with self.subTest(mutation=mutation):
                rows=self.runs()
                if mutation=="failed":rows[0]["conclusion"]="failure"
                elif mutation=="wrong-sha":rows[0]["head_sha"]="2"*40
                elif mutation=="foreign":rows[0]["head_repository"]["full_name"]="other/repo"
                else:rows.pop()
                with self.assertRaises(ValueError):release_gate.select_gates(rows,"example/repo","1"*40)
    def test_newer_failure_supersedes_older_success(self):
        rows=self.runs();new=dict(rows[0],id=100,run_number=100,conclusion="failure");rows.append(new)
        with self.assertRaises(ValueError):release_gate.select_gates(rows,"example/repo","1"*40)

if __name__=="__main__":unittest.main()
