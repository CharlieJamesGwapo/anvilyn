import hashlib,json,subprocess,sys
from pathlib import Path
from probes import BASE,ROOT,PROFILE,env_for,run
from probe_codex import execute
summary=[]
for client in ['codex','claude','opencode']:
 for session in [1,2]:
  name=client+'-session-'+str(session);d=BASE/name;env_for(name)
  v=run(name,['--version'],'current-version');assert v['exit_code']==0
  if client=='codex':
   result=execute(session)
  else:
   if client=='claude':
    entry=json.loads((d/'server-entry.json').read_text());added=run(name,['--bare','mcp','add-json','--scope','user','anvilyn',json.dumps(entry)],'configure-isolated-server');assert added['exit_code']==0
    args=['--bare','mcp','list']
   else:args=['--pure','mcp','list']
   r=run(name,args,'health-discovery',timeout=40)
   log=d/'protocol.jsonl';rows=[json.loads(l) for l in log.read_text().splitlines()] if log.exists() else []
   init=any(x.get('direction')=='response' and x.get('method') in ['initialize','server/discover'] and x.get('has_result') and not x.get('has_error') for x in rows)
   discovery=any(x.get('method')=='tools/list' and x.get('expected_inventory') and x.get('all_read_only') and not x.get('has_error') for x in rows)
   stopped=bool(rows and rows[-1]=={'event':'server_exited','returncode':0})
   complete=not any(x.get('event')=='observation_failed' for x in rows)
   result={'client':client,'session':session,'command':r['command'],'status':'PASS' if r['exit_code']==0 and not r['timed_out'] and init and discovery and stopped and complete else 'FAIL','client_exit_code':r['exit_code'],'initialization_observed':init,'exact_read_only_discovery_observed':discovery,'server_exit0_observed':stopped,'observation_complete':complete,'tool_invocation':'UNTESTED','model_requests':False,'provider_credentials_forwarded':False,'network':'OS denied','profile_sha256':hashlib.sha256(PROFILE.read_bytes()).hexdigest(),'source_revision':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()}
  command=Path(v['command'][0]);resolved=command.resolve();h=hashlib.sha256()
  with resolved.open('rb') as f:
   for chunk in iter(lambda:f.read(1024*1024),b''):h.update(chunk)
  result.update(version=v['stdout'].strip(),version_exit_code=v['exit_code'],client_entrypoint_sha256=h.hexdigest(),client_entrypoint_resolved=str(resolved))
  (d/'acceptance.json').write_text(json.dumps(result,indent=2)+'\n');summary.append(result);print(json.dumps(result),flush=True)
(BASE/'acceptance.json').write_text(json.dumps(summary,indent=2)+'\n');sys.exit(0 if all(r['status']=='PASS' for r in summary) else 1)
