import hashlib,json,subprocess,shutil,sys,os
from pathlib import Path
from probes import BASE,ROOT,PROFILE,run
SHA='c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0'
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()==SHA
assert not subprocess.check_output(['git','status','--porcelain'],cwd=ROOT)
client_rows=[];dest=ROOT/'work/p1-5/accepted-clients';dest.mkdir(exist_ok=True)
for name in ['codex-session-6','codex-session-7','claude-session-3','claude-session-4','opencode-session-3','opencode-session-4']:
 d=BASE/name;r=json.loads((d/'acceptance.json').read_text());assert r['source_revision']==SHA and r['source_dirty'] is False
 if name.startswith('codex'):
  version=run(name,['--version'],'current-version');assert version['exit_code']==0
  entrypoint=Path(version['command'][0]).resolve();r.update(version=version['stdout'].strip(),version_exit_code=version['exit_code'],client_entrypoint_sha256=hashlib.sha256(entrypoint.read_bytes()).hexdigest(),client_entrypoint_resolved=str(entrypoint))
  assert all(c['passed'] for c in r['cases'])
 else:assert r['connection_discovery_scope']=='PASS'
 local=dest/name;local.mkdir(exist_ok=True)
 (local/'acceptance.json').write_text(json.dumps(r,indent=2)+'\n')
 logs=sorted((d/'transports').glob('*.jsonl'));metadata=[]
 for i,p in enumerate(logs,1):
  # Retain exact metadata bytes, use deterministic file labels for the review packet.
  target=local/('transport-'+str(i)+'.jsonl');shutil.copyfile(p,target)
  rows=[json.loads(l) for l in p.read_text().splitlines()];metadata.append({'source_filename':p.name,'retained_filename':target.name,'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'closing_record':rows[-1].get('event')=='server_exited','server_returncode':rows[-1].get('returncode')})
 audit=d/'project/.anvilyn/audit.jsonl';data=[json.loads(l) for l in audit.read_text().splitlines()];assert all(set(x)=={'timestamp_ms','operation','outcome','duration_ms'} for x in data)
 (local/'audit-metadata.json').write_text(json.dumps(data,indent=2)+'\n');(local/'transport-inventory.json').write_text(json.dumps(metadata,indent=2)+'\n')
 r['audit_runtime_start_count']=sum(x['operation']=='runtime_start' for x in data);r['audit_runtime_stop_count']=sum(x['operation']=='runtime_stop' for x in data);r['transport_closing_records']=sum(x['closing_record'] for x in metadata)
 client_rows.append(r)
shutil.copyfile(PROFILE,dest/'no-network.sb');shutil.copyfile(BASE/'isolation-calibration.json',dest/'isolation-calibration.json');shutil.copyfile(BASE/'process-observation.json',dest/'process-observation.json')
for script in ['probes.py','calibrate.py','probe_codex.py','health_clean.py','collect_clients.py']:
 # Source helpers contain task paths and synthetic constants, never actual credentials.
 (dest/'probe-source').mkdir(exist_ok=True);shutil.copyfile(ROOT/'work/p1-5'/script,dest/'probe-source'/script)
all_sources={name:hashlib.sha256((ROOT/'scripts'/name).read_bytes()).hexdigest() for name in ['client_protocol.py','release.py']}
summary={'schema_version':1,'source_revision':SHA,'source_dirty':False,'server_binary':json.loads((ROOT/'work/p1-5'/SHA/'local-binary.json').read_text()),'observer_sources':all_sources,'profile_sha256':hashlib.sha256(PROFILE.read_bytes()).hexdigest(),'isolation':json.loads((BASE/'isolation-calibration.json').read_text()),'clients':client_rows,'missing_clients':{'cursor':{'path_executable':shutil.which('cursor'),'status':'BLOCKED'},'gemini':{'path_executable':shutil.which('gemini'),'status':'BLOCKED'}},'human_client_acceptance':'unreviewed','universal_compatibility':False}
assert all(v['path_executable'] is None for v in summary['missing_clients'].values())
apps={}
for folder in [Path('/Applications'),Path('/System/Applications'),Path('/Users/a1234/Applications')]:
 if folder.is_dir():apps[str(folder)]=[p.name for p in folder.iterdir() if any(x in p.name.lower() for x in ['cursor','gemini'])]
summary['inspected_application_matches']=apps
(dest/'client-acceptance-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({'source':SHA,'binary':summary['server_binary']['binary_sha256'],'client_scopes':[(r['client'],r['session'],r.get('status'),r['audit_runtime_stop_count'],r['transport_closing_records']) for r in client_rows],'missing_clients':summary['missing_clients'],'app_matches':apps}))
