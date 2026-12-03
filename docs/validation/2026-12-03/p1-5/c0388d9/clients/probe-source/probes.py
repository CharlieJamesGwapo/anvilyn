import hashlib,json,os,signal,subprocess,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
BASE=ROOT/'work/p1-5/clients';BASE.mkdir(parents=True,exist_ok=True)
PROFILE=BASE/'no-network.sb'
# Only task fixtures and installed client trees are exempt under the personal home.
allowed=[ROOT,Path('/Users/a1234/.npm-global/lib/node_modules/@anthropic-ai/claude-code'),Path('/Users/a1234/.npm-global/lib/node_modules/opencode-ai'),Path('/Users/a1234/.npm-global/bin')]
ancestors=set()
for path in allowed:
 for a in path.parents:
  if str(a).startswith('/Users/a1234'):ancestors.add(a)
quoted=lambda p:json.dumps(str(p))
CANARY=BASE/'denied-canary.txt';CANARY.write_bytes(b'SYNTHETIC_ISOLATION_CANARY\n')
PROFILE.write_text('(version 1)\n(allow default)\n(deny network*)\n(deny file-read-data (literal '+quoted(CANARY)+'))\n(deny file-write* (literal '+quoted(CANARY)+'))\n(deny file-write* (require-all (subpath \"/Users/a1234\") (require-not (subpath '+quoted(ROOT)+'))))\n(deny file-read-data (require-all (subpath "/Users/a1234")\n'+''.join(' (require-not (subpath '+quoted(p)+'))\n' for p in allowed)+''.join(' (require-not (literal '+quoted(p)+'))\n' for p in sorted(ancestors))+'))\n')
CLIENTS={'codex':'/opt/homebrew/bin/codex','claude':'/Users/a1234/.npm-global/bin/claude','opencode':'/Users/a1234/.npm-global/bin/opencode'}

def env_for(name):
 d=BASE/name
 for p in ['config','data','cache','state','tmp','codex-home','claude-config','project']:(d/p).mkdir(parents=True,exist_ok=True)
 return {'PATH':'/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin','LANG':'en_US.UTF-8','LC_ALL':'en_US.UTF-8','TMPDIR':str(d/'tmp'),'XDG_CONFIG_HOME':str(d/'config'),'XDG_DATA_HOME':str(d/'data'),'XDG_CACHE_HOME':str(d/'cache'),'XDG_STATE_HOME':str(d/'state'),'CODEX_HOME':str(d/'codex-home'),'CLAUDE_CONFIG_DIR':str(d/'claude-config'),'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','ENABLE_CLAUDEAI_MCP_SERVERS':'false','DISABLE_AUTOUPDATER':'1','DISABLE_TELEMETRY':'1','DO_NOT_TRACK':'1','OPENCODE_DISABLE_AUTOUPDATE':'true','OPENCODE_DISABLE_DEFAULT_PLUGINS':'true','OPENCODE_DISABLE_MODELS_FETCH':'true','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null','TERM':'dumb','CI':'1','PYTHONNOUSERSITE':'1'}

def run(name,args,label,timeout=30):
 env=env_for(name);cmd=[CLIENTS[name.split("-session-")[0]],*args];start=time.monotonic()
 p=subprocess.Popen(['/usr/bin/sandbox-exec','-f',str(PROFILE),*cmd],cwd=BASE/name/'project',env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
 timed_out=False
 try:out,err=p.communicate(timeout=timeout)
 except subprocess.TimeoutExpired:
  timed_out=True;os.killpg(p.pid,signal.SIGTERM)
  try:out,err=p.communicate(timeout=3)
  except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);out,err=p.communicate(timeout=3)
 result={'command':cmd,'exit_code':p.returncode,'timed_out':timed_out,'seconds':round(time.monotonic()-start,3),'stdout':out.decode(errors='replace'),'stderr':err.decode(errors='replace')}
 (BASE/name/(label+'.json')).write_text(json.dumps(result,indent=2)+'\n')
 return result

if __name__=='__main__':
 for name in CLIENTS:
  for label,args in [('version',['--version']),('help',['--help']),('mcp-help',['mcp','--help'])]:
   r=run(name,args,label);print(name,label,r['exit_code'],r['stdout'][:100])
