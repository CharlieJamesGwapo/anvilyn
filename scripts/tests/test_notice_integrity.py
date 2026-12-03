"""Referenced text must be present, intact and distinct from legal clearance."""
import hashlib,json,subprocess,sys,tempfile,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import check_notices

META={'packages':[{'name':'one','version':'1.0.0','source':'registry+https://example.invalid'}]}
def notice(body='permission fixture\n'):
    identity=hashlib.sha256(body.encode()).hexdigest()[:16]
    return 'one 1.0.0 | MIT | LICENSE ['+identity+']\n\n===== '+identity+' =====\n'+body+'\n\n'

class NoticeIntegrityTests(unittest.TestCase):
    def test_missing_or_forged_references_cannot_look_complete(self):
        for text in ['one 1.0.0 | MIT | LICENSE [0123456789abcdef]\n','one 1.0.0 | MIT | LICENSE\n','one 1.0.0 | MIT | LICENSE [not-a-hash]\n']:
            with self.subTest(text=text):
                with self.assertRaises(ValueError):check_notices.inventory(META,text)
    def test_tampered_empty_duplicate_and_unreferenced_blocks_are_errors(self):
        good=notice();extra=notice('other fixture\n').split('\n\n',1)[1]
        for text in [good.replace('permission fixture','tampered fixture'),good.replace('permission fixture',''),good+good.split('\n\n',1)[1],good+extra]:
            with self.subTest(text=text):
                with self.assertRaises(ValueError):check_notices.inventory(META,text)
    def test_verified_text_preserves_crlf_bytes_and_does_not_grant_legal_approval(self):
        result=check_notices.inventory(META,notice('raw license\r\nline two\r\n'))
        self.assertTrue(result['notice_text_complete'])
        self.assertTrue(result['notice_text_integrity_verified'])
        self.assertEqual(result['notice_text_blocks'],1)
        self.assertFalse(result['legal_approval'])
    def test_cli_requires_text_completeness_not_only_matching_package_rows(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);metadata=root/'metadata.json';metadata.write_text(json.dumps(META))
            text=root/'notices.txt';text.write_bytes(b'one 1.0.0 | MIT | no top-level notice file in crate archive\n')
            result=subprocess.run([sys.executable,str(Path(check_notices.__file__)),'--metadata',str(metadata),'--notices',str(text)],capture_output=True,text=True)
            self.assertEqual(result.returncode,1)
            self.assertEqual(json.loads(result.stdout)['notice_text_gaps'],['one 1.0.0'])
    def test_cli_preserves_crlf_in_real_files(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);(root/'metadata.json').write_text(json.dumps(META));(root/'notices.txt').write_bytes(notice('raw license\r\n').encode())
            result=subprocess.run([sys.executable,str(Path(check_notices.__file__)),'--metadata',str(root/'metadata.json'),'--notices',str(root/'notices.txt')],capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stderr)
            self.assertTrue(json.loads(result.stdout)['notice_text_integrity_verified'])

if __name__=='__main__':unittest.main()
