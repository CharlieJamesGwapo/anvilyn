import hashlib,json,subprocess,time
from pathlib import Path
from probes import BASE,ROOT,PROFILE,env_for,run
results=[]
for client in ['claude','opencode']:
 for session in [3,4]:
  name=client+'-session-'+str(session);env_for(name);d=BASE/name;project=d/'project'
  (project/'anvilyn.toml').write_text('[project]\nname="synthetic-p1-5-client"\n[filesystem]\nroot="."\nread_only=true\n')
  args=[str(ROOT/'scripts/client_protocol.py'),'--log-directory',str(d/'transports'),'--binary',str(ROOT/'target/release/anvilyn'),'--config',str(project/'anvilyn.toml')]
  if (d/'health-discovery.json').exists():
   # Recover the already executed command after the collector's missing-import error.
   version=json.loads((d/'current-version.json').read_text());r=json.loads((d/'health-discovery.json').read_text())
  else:
   if client=='claude':
    entry={'command':'/usr/bin/python3','args':args};a=run(name,['--bare','mcp','add-json','--scope','user','anvilyn',json.dumps(entry)],'configure-isolated-server');assert a['exit_code']==0;cmd=['--bare','mcp','list']
   else:
    (project/'opencode.json').write_text(json.dumps({'$schema':'https://opencode.ai/config.json','mcp':{'anvilyn':{'type':'local','command':['/usr/bin/python3',*args]}}},indent=2)+'\n');cmd=['--pure','mcp','list']
   version=run(name,['--version'],'current-version');r=run(name,cmd,'health-discovery');assert not r['timed_out'];time.sleep(.3)
  files=sorted((d/'transports').glob('session-*.jsonl'));groups=[[json.loads(l) for l in p.read_text().splitlines()] for p in files];rows=[x for group in groups for x in group]
  init=any(x.get('direction')=='response' and x.get('method') in ['initialize','server/discover'] and x.get('has_result') and not x.get('has_error') for x in rows)
  inventory=any(x.get('method')=='tools/list' and x.get('expected_inventory') and x.get('all_read_only') and not x.get('has_error') for x in rows)
  complete=not any(x.get('event')=='observation_failed' for x in rows)
  stopped=bool(groups) and all(g and g[-1]=={'event':'server_exited','returncode':0} for g in groups)
  audit=project/'.anvilyn/audit.jsonl';records=[json.loads(l) for l in audit.read_text().splitlines()] if audit.exists() else []
  audit_stop=any(x.get('operation')=='runtime_stop' and x.get('outcome')=='success' for x in records)
  discovery=r['exit_code']==0 and init and inventory and complete
  h=hashlib.sha256();entrypoint=Path(r['command'][0]).resolve()
  with entrypoint.open('rb') as f:
   for part in iter(lambda:f.read(1024*1024),b''):h.update(part)
  result={'client':client,'session':session,'source_revision':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'source_dirty':bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT)),'version':version['stdout'].strip(),'version_exit_code':version['exit_code'],'client_entrypoint_sha256':h.hexdigest(),'client_entrypoint_resolved':str(entrypoint),'command':r['command'],'client_exit_code':r['exit_code'],'transport_count':len(files),'connection_discovery_scope':'PASS' if discovery else 'FAIL','exact_read_only_discovery_observed':inventory,'observation_complete':complete,'runtime_audit_shutdown_scope':'PASS' if audit_stop else 'UNVERIFIED','relay_exit0_scope':'PASS' if stopped else 'UNVERIFIED','invocation_scope':'UNTESTED','status':'PASS' if discovery and audit_stop and stopped else ('PARTIAL' if discovery else 'FAIL'),'model_requests':False,'provider_credentials_forwarded':False,'network':'OS denied','profile_sha256':hashlib.sha256(PROFILE.read_bytes()).hexdigest()}
  (d/'acceptance.json').write_text(json.dumps(result,indent=2)+'\n');(d/'audit-lifecycle.json').write_text(json.dumps(records,indent=2)+'\n');results.append(result);print(json.dumps(result),flush=True)
(BASE/'clean-health-acceptance.json').write_text(json.dumps(results,indent=2)+'\n')
