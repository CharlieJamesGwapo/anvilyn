import hashlib,json,subprocess,time,shutil
from pathlib import Path
from gemini_probe import BASE,ROOT,PROFILE,env_for,ENTRY,run_gemini
results=[]
for session in [1,2]:
 name='gemini-session-'+str(session);env_for(name);d=BASE/name;project=d/'project'
 (project/'anvilyn.toml').write_text('[project]\nname="synthetic-p1-5-gemini"\n[filesystem]\nroot="."\n')
 home=d/'gemini-home/.gemini';home.mkdir(parents=True,exist_ok=True)
 args=[str(ROOT/'scripts/client_protocol.py'),'--log-directory',str(d/'transports'),'--binary',str(ROOT/'target/release/anvilyn'),'--config',str(project/'anvilyn.toml')]
 # Select only the synthetic local server. Leave authentication, workspace trust,
 # approval and security controls at the client's defaults.
 (home/'settings.json').write_text(json.dumps({'mcpServers':{'anvilyn':{'command':'/usr/bin/python3','args':args}},'telemetry':{'enabled':False,'logPrompts':False},'privacy':{'usageStatisticsEnabled':False}},indent=2)+'\n')
 version=run_gemini(name,['--version'],'version');r=run_gemini(name,['mcp','list'],'health',timeout=40);time.sleep(.3)
 files=sorted((d/'transports').glob('*.jsonl'));groups=[[json.loads(l) for l in f.read_text().splitlines()] for f in files];rows=[x for g in groups for x in g]
 init=any(x.get('method') in ['initialize','server/discover'] and x.get('has_result') and not x.get('has_error') for x in rows)
 discovery=any(x.get('expected_inventory') and x.get('all_read_only') and not x.get('has_error') for x in rows)
 stop=bool(groups) and all(g and g[-1]=={'event':'server_exited','returncode':0} for g in groups)
 audit=project/'.anvilyn/audit.jsonl';records=[json.loads(l) for l in audit.read_text().splitlines()] if audit.exists() else []
 audit_stop=any(x.get('operation')=='runtime_stop' and x.get('outcome')=='success' for x in records)
 state='PASS' if r['exit_code']==0 and init and discovery else 'BLOCKED'
 result={'client':'Gemini CLI','session':session,'version':version['stdout'].strip(),'version_exit_code':version['exit_code'],'source_revision':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'source_dirty':bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT)),'server_binary_sha256':hashlib.sha256((ROOT/'target/release/anvilyn').read_bytes()).hexdigest(),'observer_sha256':hashlib.sha256((ROOT/'scripts/client_protocol.py').read_bytes()).hexdigest(),'client_entrypoint_sha256':hashlib.sha256(ENTRY.read_bytes()).hexdigest(),'profile_sha256':hashlib.sha256(PROFILE.read_bytes()).hexdigest(),'command':r['command'],'client_exit_code':r['exit_code'],'timed_out':r['timed_out'],'connection_discovery_scope':state,'initialization_observed':init,'exact_read_only_discovery_observed':discovery,'relay_exit0_scope':'PASS' if stop else 'UNVERIFIED','runtime_audit_shutdown_scope':'PASS' if audit_stop else 'UNVERIFIED','invocation_scope':'UNTESTED','model_requests':False,'credentials_forwarded':False,'trust_or_security_controls_changed':False,'network':'OS denied'}
 (d/'acceptance.json').write_text(json.dumps(result,indent=2)+'\n');results.append(result);print(json.dumps(result),flush=True)
(BASE/'gemini-acceptance.json').write_text(json.dumps(results,indent=2)+'\n')
