import json
from probes import BASE,ROOT,env_for
from probe_codex import execute
for session in [6,7]:
 name='codex-session-'+str(session);env_for(name);d=BASE/name;project=d/'project'
 (project/'anvilyn.toml').write_text('[project]\nname="synthetic-p1-5-client"\n[filesystem]\nroot="."\nread_only=true\n')
 (project/'README.md').write_text('# Synthetic client fixture\nA safe public marker.\napi_key = SYNTHETIC_P1_5_SECRET_DO_NOT_REPORT\n')
 (project/'.env').write_text('SYNTHETIC_P1_5_SECRET_DO_NOT_REPORT\n')
 args=[str(ROOT/'scripts/client_protocol.py'),'--log-directory',str(d/'transports'),'--binary',str(ROOT/'target/release/anvilyn'),'--config',str(project/'anvilyn.toml')]
 (d/'codex-home/config.toml').write_text('cli_auth_credentials_store = "file"\n[analytics]\nenabled = false\n[mcp_servers.anvilyn]\ncommand="/usr/bin/python3"\nargs='+json.dumps(args)+'\n')
 r=execute(session);print('SESSION_RESULT',session,r['status'],flush=True)
