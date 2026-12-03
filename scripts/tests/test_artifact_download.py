import hashlib,io,sys,tempfile,unittest,zipfile
from pathlib import Path
from unittest.mock import Mock
SCRIPTS=Path(__file__).resolve().parents[1]
if str(SCRIPTS) not in sys.path:sys.path.insert(0,str(SCRIPTS))
import download_artifact as download
import release

class ArtifactDownloadTests(unittest.TestCase):
    def pair(self, members=None):
        binary=b'synthetic candidate';name='anvilyn-0.1.0-linux-x86_64.tar.gz';digest=hashlib.sha256(binary).hexdigest()
        output=io.BytesIO()
        with zipfile.ZipFile(output,'w',zipfile.ZIP_DEFLATED) as z:
            for key,value in (members or {name:binary,name+'.sha256':(digest+'  '+name+'\n').encode()}).items():z.writestr(key,value)
        raw=output.getvalue();return raw,hashlib.sha256(raw).hexdigest(),digest
    def test_retry_only_not_found_then_validate_exact_pair(self):
        raw,outer,inner=self.pair();fetch=Mock(side_effect=[download.MissingArtifact(),raw]);sleep=Mock()
        with tempfile.TemporaryDirectory() as d:
            report=download.download_pair(fetch,Path(d).resolve()/'fresh',outer,inner,sleep=sleep)
            self.assertEqual(report['download_attempt'],2);self.assertEqual(len(list((Path(d).resolve()/'fresh').iterdir())),2)
        sleep.assert_called_once_with(2)
    def test_404_exhaustion_is_failure_and_creates_no_destination(self):
        fetch=Mock(side_effect=download.MissingArtifact());sleep=Mock()
        with tempfile.TemporaryDirectory() as d:
            target=Path(d).resolve()/'fresh'
            with self.assertRaises(release.ReleaseError):download.download_pair(fetch,target,'a'*64,'b'*64,sleep=sleep,attempts=3)
            self.assertFalse(target.exists())
        self.assertEqual(fetch.call_count,3);self.assertEqual(sleep.call_count,2)
    def test_auth_network_and_validation_failures_are_never_retried(self):
        raw,outer,inner=self.pair()
        for failure in [PermissionError('denied'),TimeoutError('network'),release.ReleaseError('invalid_archive','invalid')]:
            fetch=Mock(side_effect=failure);sleep=Mock()
            with tempfile.TemporaryDirectory() as d:
                with self.assertRaises((OSError,release.ReleaseError)):download.download_pair(fetch,Path(d).resolve()/'fresh',outer,inner,sleep=sleep)
            self.assertEqual(fetch.call_count,1);sleep.assert_not_called()
    def test_outer_and_candidate_hash_mismatches_are_not_retried(self):
        raw,outer,inner=self.pair()
        for expected_outer,expected_inner in [('0'*64,inner),(outer,'0'*64)]:
            fetch=Mock(return_value=raw);sleep=Mock()
            with tempfile.TemporaryDirectory() as d:
                target=Path(d).resolve()/'fresh'
                with self.assertRaises(release.ReleaseError):download.download_pair(fetch,target,expected_outer,expected_inner,sleep=sleep)
                self.assertFalse(target.exists())
            self.assertEqual(fetch.call_count,1);sleep.assert_not_called()
    def test_traversal_unexpected_and_wrong_sidecar_rejected(self):
        for entries in [{'../escape':b'bad'},{'unexpected':b'bad'},{'anvilyn-0.1.zip':b'bad','anvilyn-0.1.zip.sha256':b'wrong'}]:
            raw,outer,inner=self.pair(entries)
            with tempfile.TemporaryDirectory() as d:
                with self.assertRaises(release.ReleaseError):download.download_pair(lambda:raw,Path(d).resolve()/'fresh',outer,inner)
                self.assertFalse((Path(d).resolve()/'fresh').exists())
    def test_duplicate_and_link_members_are_rejected_before_writes(self):
        for symlink in [False,True]:
            stream=io.BytesIO()
            with zipfile.ZipFile(stream,'w') as z:
                entry=zipfile.ZipInfo('anvilyn-0.1.zip')
                if symlink:entry.create_system=3;entry.external_attr=0o120777<<16
                z.writestr(entry,b'target')
                z.writestr('anvilyn-0.1.zip' if not symlink else 'anvilyn-0.1.zip.sha256',b'target')
            raw=stream.getvalue()
            with tempfile.TemporaryDirectory() as d:
                target=Path(d).resolve()/'fresh'
                with self.assertRaises(release.ReleaseError):download.download_pair(lambda:raw,target,hashlib.sha256(raw).hexdigest(),'a'*64)
                self.assertFalse(target.exists())

    def test_existing_destination_is_preserved_before_network(self):
        fetch=Mock(side_effect=AssertionError('must not fetch'))
        with tempfile.TemporaryDirectory() as d:
            target=Path(d).resolve();(target/'sentinel').write_text('preserve')
            with self.assertRaises(release.ReleaseError):download.download_pair(fetch,target,'a'*64,'b'*64)
            self.assertEqual((target/'sentinel').read_text(),'preserve')
        fetch.assert_not_called()

if __name__=='__main__':unittest.main()
