import json
from pathlib import Path
from probes import BASE,ROOT,env_for
for client in ['codex','claude','opencode']:
 for session in [1,2]:
  name=client+'-session-'+str(session);env=env_for(name);d=BASE/name;project=d/'project'
  (project/'anvilyn.toml').write_text('[project]\nname="synthetic-p1-5-client"\n[filesystem]\nroot="."\nread_only=true\n')
  (project/'README.md').write_text('# Synthetic client fixture\nA safe public marker.\napi_key = SYNTHETIC_P1_5_SECRET_DO_NOT_REPORT\n')
  (project/'.env').write_text('SYNTHETIC_P1_5_SECRET_DO_NOT_REPORT\n')
  args=[str(ROOT/'scripts/client_protocol.py'),'--log',str(d/'protocol.jsonl'),'--binary',str(ROOT/'target/release/anvilyn'),'--config',str(project/'anvilyn.toml')]
  entry={'command':'/usr/bin/python3','args':args}
  (d/'server-entry.json').write_text(json.dumps(entry,indent=2)+'\n')
  if client=='codex':
   (d/'codex-home/config.toml').write_text('cli_auth_credentials_store = "file"\n[analytics]\nenabled = false\n[mcp_servers.anvilyn]\ncommand="/usr/bin/python3"\nargs='+json.dumps(args)+'\n')
  elif client=='opencode':
   (project/'opencode.json').write_text(json.dumps({'$schema':'https://opencode.ai/config.json','mcp':{'anvilyn':{'type':'local','command':['/usr/bin/python3',*args]}}},indent=2)+'\n')
print('Prepared six isolated client sessions without credentials')
