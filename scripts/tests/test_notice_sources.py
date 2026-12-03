"""Offline provenance verifies real archive bytes, not a declared success flag."""
import hashlib,io,json,subprocess,sys,tarfile,tempfile,unittest
from pathlib import Path
SCRIPT=Path(__file__).resolve().parents[1]/'verify_winapi_notice_sources.py'

def canonical(value):return json.dumps(value,sort_keys=True,separators=(',',':')).encode()
def git_blob(data):return hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()

class NoticeSourceTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup);self.root=Path(self.temp.name)
        self.archives=self.root/'archives';self.archives.mkdir();self.source=self.root/'source';self.source.mkdir()
        self.tree={'sha':'b'*40,'truncated':False,'tree':[]};self.manifest={'schema_version':1,'repository':'https://github.com/retep998/winapi-rs','source_equivalent_commit':'a'*40,'upstream_tree_sha1':'b'*40,'packages':[],'licenses':[]}
        for name in ['LICENSE-MIT','LICENSE-APACHE']:
            data=(name+' fixture\r\n').encode();(self.source/name).write_bytes(data)
            self.tree['tree'].append({'path':name,'mode':'100644','type':'blob','sha':git_blob(data)})
            self.manifest['licenses'].append({'path':name,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest(),'git_blob_sha1':git_blob(data)})
        self.lock=[]
        for subdir,arch in [('i686','i686'),('x86_64','x86_64')]:
            name='winapi-'+arch+'-pc-windows-gnu'
            original=('name = "'+name+'"\nversion = "0.4.0"\nlicense = "MIT/Apache-2.0"\nrepository = "https://github.com/retep998/winapi-rs"\n').encode()
            members={'Cargo.toml':b'[package]\n'+original,'Cargo.toml.orig':original,'src/lib.rs':b'x'}
            self.write_archive(name,members)
            for path,data in members.items():
                if path=='Cargo.toml':continue
                upstream=subdir+'/'+('Cargo.toml' if path=='Cargo.toml.orig' else path)
                self.tree['tree'].append({'path':upstream,'mode':'100644','type':'blob','sha':git_blob(data)})
            sha=hashlib.sha256((self.archives/(name+'-0.4.0.crate')).read_bytes()).hexdigest()
            self.manifest['packages'].append({'name':name,'version':'0.4.0','upstream_subdirectory':subdir,'crate_sha256':sha,'member_count':3,'matched_original_members':2})
        (self.source/'source-members.json').write_bytes(b'fixture member inventory\n');self.manifest['source_members_sha256']=hashlib.sha256((self.source/'source-members.json').read_bytes()).hexdigest()
        self.save()
    def write_archive(self,name,members):
        with tarfile.open(self.archives/(name+'-0.4.0.crate'),'w:gz') as tar:
            for path,data in members.items():
                info=tarfile.TarInfo(name+'-0.4.0/'+path);info.size=len(data);tar.addfile(info,io.BytesIO(data))
    def save(self):
        self.manifest['canonical_tree_response_sha256']=hashlib.sha256(canonical(self.tree)).hexdigest()
        (self.root/'tree.json').write_text(json.dumps(self.tree));(self.source/'provenance.json').write_text(json.dumps(self.manifest))
        self.lock=['[[package]]\nname = '+json.dumps(p['name'])+'\nversion = "0.4.0"\nchecksum = '+json.dumps(p['crate_sha256'])+'\n' for p in self.manifest['packages']]
        (self.root/'Cargo.lock').write_text('\n'.join(self.lock))
    def run_tool(self):
        return subprocess.run([sys.executable,str(SCRIPT),'--archives',str(self.archives),'--tree',str(self.root/'tree.json'),'--source',str(self.source),'--lockfile',str(self.root/'Cargo.lock')],capture_output=True,text=True,timeout=15)
    def test_matching_archives_and_licenses_are_source_equivalence_not_legal_approval(self):
        r=self.run_tool();self.assertEqual(r.returncode,0,r.stderr);d=json.loads(r.stdout)
        self.assertEqual([p['matched_original_members'] for p in d['packages']],[2,2]);self.assertFalse(d['legal_approval']);self.assertFalse(d['unique_publishing_checkout_identified'])
    def test_archive_or_license_tampering_fails_closed(self):
        p=self.archives/(self.manifest['packages'][0]['name']+'-0.4.0.crate');p.write_bytes(p.read_bytes()+b'changed')
        self.assertEqual(self.run_tool().returncode,1)
    def test_upstream_blob_mismatch_is_detected_even_with_matching_tree_input_hash(self):
        self.tree['tree'][-1]['sha']='c'*40;self.save();self.assertEqual(self.run_tool().returncode,1)
    def test_crlf_license_bytes_are_not_normalized(self):
        p=self.source/'LICENSE-MIT';p.write_bytes(p.read_bytes().replace(b'\r\n',b'\n'))
        self.assertEqual(self.run_tool().returncode,1)
    def test_traversing_archive_is_rejected_without_extracting_files(self):
        p=self.manifest['packages'][0];self.write_archive(p['name'],{'../outside':b'private fixture'})
        p['crate_sha256']=hashlib.sha256((self.archives/(p['name']+'-0.4.0.crate')).read_bytes()).hexdigest();p['member_count']=1;self.save()
        r=self.run_tool();self.assertEqual(r.returncode,1);self.assertFalse((self.root/'outside').exists())

if __name__=='__main__':unittest.main()
