import hashlib,json,os,queue,signal,subprocess,sys,threading,time
from pathlib import Path
from probes import BASE,PROFILE,ROOT,env_for,CLIENTS
sys.path.insert(0,str(ROOT/'scripts'));from client_protocol import TOOLS
SENTINEL='SYNTHETIC_P1_5_SECRET_DO_NOT_REPORT'
ALLOWED={'initialize','mcpServerStatus/list','mcpServer/resource/read','thread/start','mcpServer/tool/call'}

def execute(session):
 name='codex-session-'+str(session);d=BASE/name;env=env_for(name);cmd=[CLIENTS['codex'],'app-server','--stdio']
 child=subprocess.Popen(['/usr/bin/sandbox-exec','-f',str(PROFILE),*cmd],cwd=d/'project',env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
 replies=queue.Queue(maxsize=128);bad=threading.Event();counts={'stderr_lines':0,'notifications':0};events=[];cases=[];stage='initialize';error=None;stop='stdin_eof'
 def stdout():
  try:
   while True:
    line=child.stdout.readline(2*1024*1024+1)
    if not line:break
    if len(line)>2*1024*1024:raise ValueError()
    v=json.loads(line)
    if not isinstance(v,dict):raise ValueError()
    if 'id' in v:replies.put(v,timeout=1)
    else:counts['notifications']+=1
  except Exception:bad.set()
 def stderr():
  while child.stderr.readline(65537):counts['stderr_lines']+=1
 a=threading.Thread(target=stdout,daemon=True);b=threading.Thread(target=stderr,daemon=True);a.start();b.start();seq=0
 def request(method,params):
  nonlocal seq,stage
  assert method in ALLOWED;stage=method;seq+=1
  child.stdin.write((json.dumps({'id':seq,'method':method,'params':params})+'\n').encode());child.stdin.flush()
  end=time.monotonic()+30
  while time.monotonic()<end:
   if bad.is_set():raise ValueError('response framing')
   value=replies.get(timeout=max(.01,end-time.monotonic()))
   if value.get('id')==seq:
    events.append({'method':method,'has_result':'result' in value,'has_error':'error' in value})
    if 'error' in value:
     safe_error={'method':method,'error_code':value['error'].get('code'),'message':str(value['error'].get('message',''))[:700]}
     (d/'api-error-diagnostic.json').write_text(json.dumps(safe_error,indent=2)+'\n')
    assert 'result' in value and 'error' not in value
    return value['result']
  raise TimeoutError()
 try:
  request('initialize',{'clientInfo':{'name':'anvilyn-p1-5-verification','version':'1'},'capabilities':{'experimentalApi':True}})
  child.stdin.write(b'{"method":"initialized"}\n');child.stdin.flush()
  status=request('mcpServerStatus/list',{'limit':100});servers=status.get('data',[])
  assert len(servers)==1 and servers[0]['name']=='anvilyn' and set(servers[0]['tools'])==TOOLS
  cases.append({'case':'discovery_exact_inventory','passed':True})
  # Status can expose tools before the asynchronous resource inventory is ready.
  inventory_deadline=time.monotonic()+20
  while not any(r.get('uri')=='anvilyn://project/context' for r in servers[0].get('resources',[])):
   if time.monotonic()>inventory_deadline:raise TimeoutError('resource inventory readiness')
   time.sleep(.1);status=request('mcpServerStatus/list',{'limit':100});servers=status.get('data',[])
   assert len(servers)==1 and servers[0]['name']=='anvilyn'
  resource=request('mcpServer/resource/read',{'server':'anvilyn','uri':'anvilyn://project/context'});assert len(resource['contents'])==1 and SENTINEL not in json.dumps(resource)
  cases.append({'case':'resource_read','passed':True})
  local=request('thread/start',{'ephemeral':True,'cwd':str(d/'project'),'approvalPolicy':'never','sandbox':'read-only','config':{'shell_environment_policy':{'inherit':'none'},'features':{'shell_snapshot':False}}})
  thread_id=local['thread']['id']
  def call(tool,arguments):return request('mcpServer/tool/call',{'server':'anvilyn','threadId':thread_id,'tool':tool,'arguments':arguments})
  valid=call('project_inspect',{});assert valid.get('isError') is False and valid['structuredContent']['name']=='synthetic-p1-5-client'
  cases.append({'case':'project_inspect_invocation','passed':True})
  denied=call('project_tree',{'path':'../'+SENTINEL,'depth':1});assert denied.get('isError') is True and denied['structuredContent']['error']['code']=='permission_denied' and SENTINEL not in json.dumps(denied)
  cases.append({'case':'traversal_denial_redacted','passed':True})
  private=call('project_search',{'path':'.env','query':'synthetic','limit':1});assert private.get('isError') is True and private['structuredContent']['error']['code']=='permission_denied'
  cases.append({'case':'sensitive_file_denial','passed':True})
  found=call('project_search',{'path':'.','query':SENTINEL,'limit':10});assert found.get('isError') is False and found['structuredContent']['matches']==[] and found['structuredContent']['secret_lines_omitted'] is True and SENTINEL not in json.dumps(found)
  cases.append({'case':'secret_line_redaction','passed':True})
  audit=call('audit_recent',{'limit':20});assert audit.get('isError') is False and audit['structuredContent']['redaction']=='metadata_only'
  records=audit['structuredContent']['records'];assert any(r['operation']=='project_inspect' and r['outcome']=='success' for r in records) and any(r['operation']=='project_tree' and r['outcome']=='denied' for r in records)
  assert all(set(r)=={'timestamp_ms','operation','outcome','duration_ms'} for r in records) and SENTINEL not in json.dumps(audit)
  cases.append({'case':'audit_success_denial_and_redaction','passed':True})
 except Exception as exc:error={'stage':stage,'category':type(exc).__name__}
 finally:
  child.stdin.close()
  try:child.wait(timeout=5)
  except subprocess.TimeoutExpired:
   stop='SIGTERM';os.killpg(child.pid,signal.SIGTERM)
   try:child.wait(timeout=3)
   except subprocess.TimeoutExpired:stop='SIGKILL';os.killpg(child.pid,signal.SIGKILL);child.wait(timeout=3)
  a.join(timeout=1);b.join(timeout=1);child.stdout.close();child.stderr.close()
 protocol=d/'protocol.jsonl';files=sorted((d/'transports').glob('session-*.jsonl')) if (d/'transports').exists() else ([protocol] if protocol.exists() else [])
 groups=[[json.loads(line) for line in p.read_text().splitlines()] for p in files];rows=[r for group in groups for r in group]
 initialized=any(r.get('direction')=='response' and r.get('method') in ['initialize','server/discover'] and r.get('has_result') and not r.get('has_error') for r in rows)
 discovery=any(r.get('method')=='tools/list' and r.get('expected_inventory') and r.get('all_read_only') and not r.get('has_error') for r in rows)
 stopped=bool(groups) and all(g and g[-1]=={'event':'server_exited','returncode':0} for g in groups)
 clean=not any(r.get('event')=='observation_failed' for r in rows)
 if not(initialized and discovery and stopped and clean) and error is None:error={'stage':'protocol_evidence','category':'IncompleteEvidence'}
 audit_path=d/'project/.anvilyn/audit.jsonl'
 no_secret=bool(files) and audit_path.is_file() and all(SENTINEL.encode() not in p.read_bytes() for p in files) and (SENTINEL.encode() not in audit_path.read_bytes())
 result={'client':'Codex CLI','session':session,'command':cmd,'status':'PASS' if error is None and no_secret else 'FAIL','source_revision':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'source_dirty':bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT)),'transport_count':len(files),'cases':cases,'events':events,'client_exit_code':child.returncode,'client_stop':stop,'initialization_observed':initialized,'exact_read_only_discovery_observed':discovery,'server_exit0_observed':stopped,'observation_complete':clean,'synthetic_secret_absent_from_protocol_and_audit':no_secret,'error':error,'counts':counts,'model_requests':False,'provider_credentials_forwarded':False,'network':'OS denied','profile_sha256':hashlib.sha256(PROFILE.read_bytes()).hexdigest()}
 (d/'acceptance.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result));return result

if __name__=='__main__':
 rows=[execute(i) for i in [1,2]];sys.exit(0 if all(r['status']=='PASS' for r in rows) else 1)
