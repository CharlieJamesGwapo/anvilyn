import json,os,subprocess,sys,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]

class BenchmarkTests(unittest.TestCase):
    def test_invalid_sample_budget_fails_before_execution(self):
        with tempfile.TemporaryDirectory() as d:
            output=Path(d).resolve()/'result.json'
            result=subprocess.run([sys.executable,str(ROOT/'scripts/benchmark.py'),'--binary','missing','--iterations','0','--output',str(output)],capture_output=True,timeout=10)
            self.assertEqual(result.returncode,2);self.assertFalse(output.exists())
    def test_actual_binary_baseline_and_no_overwrite(self):
        binary=Path(os.environ.get('ANVILYN_RELEASE_TEST_BINARY',ROOT/'target/debug'/('anvilyn.exe' if os.name=='nt' else 'anvilyn')))
        if not binary.is_file():
            if os.environ.get('CI'):self.fail('Native CLI required in CI')
            self.skipTest('Build anvilyn-cli for actual benchmark calibration')
        with tempfile.TemporaryDirectory() as d:
            output=Path(d).resolve()/'result.json'
            command=[sys.executable,str(ROOT/'scripts/benchmark.py'),'--binary',str(binary),'--iterations','3','--output',str(output)]
            result=subprocess.run(command,capture_output=True,timeout=60)
            self.assertEqual(result.returncode,0,result.stderr)
            raw=output.read_bytes();value=json.loads(raw)
            self.assertEqual(value['iterations'],3);self.assertEqual(len(value['results']),4)
            self.assertIn('memory_high_water',value['unmeasured'])
            for entry in value['results'].values():
                self.assertEqual(len(entry['samples_ms']),3)
                self.assertGreaterEqual(entry['p95_ms'],entry['median_ms'])
            result=subprocess.run(command,capture_output=True,timeout=10)
            self.assertEqual(result.returncode,1);self.assertEqual(output.read_bytes(),raw)

if __name__=='__main__':unittest.main()
