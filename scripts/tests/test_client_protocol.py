import importlib.util,json,os,subprocess,sys,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
SCRIPT=Path(__file__).resolve().parents[1]/'client_protocol.py'
sys.path.insert(0,str(SCRIPT.parent))

def load():
 spec=importlib.util.spec_from_file_location('client_protocol',SCRIPT);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);return m

def wire(value):return (json.dumps(value)+'\n').encode()
def request(method,params=None,identity=1):return wire({'jsonrpc':'2.0','id':identity,'method':method,'params':params or {}})
def response(result,identity=1):return wire({'jsonrpc':'2.0','id':identity,'result':result})

class ClientProtocolTests(unittest.TestCase):
 def setUp(self):self.m=load();self.o=self.m.Observer()
 def test_metadata_redacts_all_arbitrary_request_and_response_values(self):
  secret='SYNTHETIC_CLIENT_SECRET_123'
  a=self.o.observe(request('tools/call',{'name':'project_tree','arguments':{'path':secret},'_meta':{'secret':secret}}),'request')
  b=self.o.observe(response({'isError':True,'structuredContent':{'error':{'code':'permission_denied','message':secret}},'content':[{'text':secret}]}),'response')
  self.assertNotIn(secret,json.dumps([a,b]));self.assertEqual(b['tool'],'project_tree');self.assertTrue(b['tool_error']);self.assertEqual(b['error_code'],'permission_denied')
 def test_discovery_requires_exact_read_only_inventory_not_just_count(self):
  self.o.observe(request('tools/list'),'request')
  tools=[{'name':n,'annotations':{'readOnlyHint':True}} for n in sorted(self.m.TOOLS)]
  d=self.o.observe(response({'tools':tools}),'response');self.assertTrue(d['expected_inventory']);self.assertTrue(d['all_read_only'])
  for wrong in [tools[:-1]+[tools[0]],tools[:-1]+[{'name':'SYNTHETIC_PRIVATE_NAME'}]]:
   self.o.observe(request('tools/list'),'request');d=self.o.observe(response({'tools':wrong}),'response');self.assertFalse(d['expected_inventory']);self.assertNotIn('SYNTHETIC_PRIVATE_NAME',json.dumps(d))
 def test_unknown_method_tool_version_and_error_never_escape_allowlists(self):
  s='SYNTHETIC_UNKNOWN_PRIVATE'
  a=self.o.observe(request(s,{'protocolVersion':s}),'request');b=self.o.observe(response({}),'response')
  c=self.o.observe(request('tools/call',{'name':s}),'request');d=self.o.observe(response({'isError':True,'structuredContent':{'error':{'code':s}}}),'response')
  self.assertNotIn(s,json.dumps([a,b,c,d]));self.assertEqual(a['method'],'other');self.assertEqual(a['protocol_version'],'other');self.assertEqual(c['tool'],'other');self.assertEqual(d['error_code'],'other')
 def test_unmatched_duplicate_and_overflowing_request_ids_fail_closed(self):
  with self.assertRaises(ValueError):self.o.observe(response({}),'response')
  self.o.observe(request('ping'),'request')
  with self.assertRaises(ValueError):self.o.observe(request('ping'),'request')
  with patch.object(self.m,'MAX_PENDING',1):
   with self.assertRaises(ValueError):self.o.observe(request('ping',identity=2),'request')
 def test_malformed_duplicate_json_and_oversized_records_fail_closed(self):
  bad=[b'not-json\n',b'[]\n',b'{"jsonrpc":"2.0","id":1,"id":2,"method":"ping"}\n',request('ping',{'_meta':'not-an-object'}),request('tools/call',{'name':[]} )]
  for value in bad:
   with self.subTest(value=value[:50]):
    with self.assertRaises(ValueError):self.m.Observer().observe(value,'request')
  with patch.object(self.m,'MAX_LINE_BYTES',8):
   with self.assertRaises(ValueError):self.m.Observer().observe(request('ping'),'request')
  with patch.object(self.m,'MAX_RECORDS',1):
   o=self.m.Observer();o.observe(request('ping'),'request')
   with self.assertRaises(ValueError):o.observe(response({}),'response')
 def test_server_notifications_do_not_consume_pending_client_requests(self):
  self.o.observe(request('ping'),'request')
  note=wire({'jsonrpc':'2.0','method':'notifications/message','params':{'data':'SYNTHETIC_PRIVATE'}})
  d=self.o.observe(note,'response');self.assertNotIn('SYNTHETIC_PRIVATE',json.dumps(d));self.assertEqual(d['direction'],'notification')
  self.assertEqual(self.o.observe(response({}),'response')['method'],'ping')
 def test_unanswered_requests_prevent_successful_session_completion(self):
  self.o.finish();self.o.observe(request('ping'),'request')
  with self.assertRaises(ValueError):self.o.finish()
  self.o.observe(response({}),'response');self.o.finish()
 def test_nonstandard_json_and_contradictory_responses_are_rejected(self):
  with self.assertRaises(ValueError):self.o.observe(b'{"jsonrpc":"2.0","method":"ping","params":{"x":NaN}}\n','request')
  self.o.observe(request('ping'),'request')
  with self.assertRaises(ValueError):self.o.observe(wire({'jsonrpc':'2.0','id':1,'result':{},'error':{}}),'response')
 def test_log_creation_is_exclusive_and_link_paths_are_rejected(self):
  with tempfile.TemporaryDirectory() as d:
   p=Path(d).resolve()/'evidence.jsonl'
   with self.m.open_log(p) as f:f.write(b'prior evidence\n')
   with self.assertRaises(Exception):self.m.open_log(p)
   self.assertEqual(p.read_bytes(),b'prior evidence\n')
   if os.name=='posix':
    self.assertEqual(p.stat().st_mode & 0o777,0o600)
    alias=p.parent/'alias';alias.symlink_to(p.parent,target_is_directory=True)
    with self.assertRaises(self.m.release.ReleaseError):self.m.open_log(alias/'new.jsonl')
 def test_log_failure_before_forwarding_starts_reaps_the_real_server(self):
  binary=Path(os.environ.get('ANVILYN_RELEASE_TEST_BINARY',SCRIPT.parents[1]/'target/debug'/('anvilyn.exe' if os.name=='nt' else 'anvilyn')))
  if not binary.is_file():
   if os.environ.get('CI'):self.fail('Built native binary is required')
   self.skipTest('Build native ANVILYN before proxy execution')
  with tempfile.TemporaryDirectory() as d:
   root=Path(d).resolve();config=root/'anvilyn.toml';config.write_bytes(b'[filesystem]\nroot="."\n')
   prior={s:self.m.signal.getsignal(s) for s in [self.m.signal.SIGINT,self.m.signal.SIGTERM]}
   children=[];original=self.m.subprocess.Popen
   def start(*args,**kwargs):
    child=original(*args,**kwargs);children.append(child);return child
   with self.m.open_log(root/'failed.jsonl') as log, patch.object(self.m,'MAX_LOG_BYTES',1), patch.object(self.m.subprocess,'Popen',side_effect=start):
    self.assertEqual(self.m.relay(binary.resolve(),config,log),1)
   self.assertEqual({s:self.m.signal.getsignal(s) for s in prior},prior)
   self.assertEqual(len(children),1);self.assertIsNotNone(children[0].returncode)
   self.assertTrue(children[0].stdin.closed);self.assertTrue(children[0].stdout.closed)
 def test_session_log_directory_keeps_each_transport_exclusive(self):
  with tempfile.TemporaryDirectory() as d:
   folder=Path(d).resolve()/'transports';folder.mkdir();prior=folder/'prior.jsonl';prior.write_bytes(b'prior evidence\n')
   with self.m.open_session_log(folder) as a:a.write(b'first transport\n')
   with self.m.open_session_log(folder) as b:b.write(b'second transport\n')
   created=[p for p in folder.iterdir() if p!=prior]
   self.assertEqual(len(created),2);self.assertEqual(prior.read_bytes(),b'prior evidence\n')
   self.assertEqual({p.read_bytes() for p in created},{b'first transport\n',b'second transport\n'})
   for p in created:self.assertRegex(p.name,r'^session-[0-9a-f]{32}\.jsonl$')
   if os.name=='posix':
    alias=folder.parent/'alias';alias.symlink_to(folder,target_is_directory=True)
    with self.assertRaises(self.m.release.ReleaseError):self.m.open_session_log(alias)
 def test_real_multiple_transport_launches_use_independent_logs(self):
  binary=Path(os.environ.get('ANVILYN_RELEASE_TEST_BINARY',SCRIPT.parents[1]/'target/debug'/('anvilyn.exe' if os.name=='nt' else 'anvilyn')))
  if not binary.is_file():
   if os.environ.get('CI'):self.fail('Built native binary is required')
   self.skipTest('Build native ANVILYN before proxy execution')
  with tempfile.TemporaryDirectory() as d:
   root=Path(d).resolve();config=root/'anvilyn.toml';config.write_bytes(b'[filesystem]\nroot="."\n');logs=root/'sessions'
   init=request('initialize',{'protocolVersion':'2025-11-25','capabilities':{},'clientInfo':{'name':'synthetic-multiple-transports','version':'1'}})+wire({'jsonrpc':'2.0','method':'notifications/initialized'})
   for _ in range(2):
    r=subprocess.run([sys.executable,str(SCRIPT),'--binary',str(binary.resolve()),'--config',str(config),'--log-directory',str(logs)],input=init,capture_output=True,timeout=30)
    self.assertEqual(r.returncode,0,r.stderr.decode(errors='replace'));self.assertIn('result',json.loads(r.stdout))
   files=list(logs.glob('session-*.jsonl'));self.assertEqual(len(files),2)
   for p in files:self.assertEqual(json.loads(p.read_text().splitlines()[-1]),{'event':'server_exited','returncode':0})
 def test_proxy_forwards_real_server_protocol_and_records_only_metadata(self):
  binary=Path(os.environ.get('ANVILYN_RELEASE_TEST_BINARY',SCRIPT.parents[1]/'target/debug'/('anvilyn.exe' if os.name=='nt' else 'anvilyn')))
  if not binary.is_file():
   if os.environ.get('CI'):self.fail('Built native binary is required')
   self.skipTest('Build native ANVILYN before proxy execution')
  with tempfile.TemporaryDirectory() as d:
   root=Path(d).resolve();config=root/'anvilyn.toml';config.write_bytes(b'[filesystem]\nroot="."\n')
   log=root/'protocol.jsonl'
   init=request('initialize',{'protocolVersion':'2025-11-25','capabilities':{},'clientInfo':{'name':'synthetic-client-proxy-test','version':'1'}})
   r=subprocess.run([sys.executable,str(SCRIPT),'--binary',str(binary.resolve()),'--config',str(config),'--log',str(log)],input=init+wire({"jsonrpc":"2.0","method":"notifications/initialized"}),capture_output=True,timeout=30)
   self.assertEqual(r.returncode,0,r.stderr.decode(errors='replace'))
   reply=json.loads(r.stdout);self.assertEqual(reply['id'],1);self.assertIn('result',reply)
   rows=[json.loads(line) for line in log.read_text().splitlines()];self.assertTrue(any(x.get('method')=='initialize' and x.get('has_result') for x in rows));self.assertEqual(rows[-1],{'event':'server_exited','returncode':0})

if __name__=='__main__':unittest.main()
