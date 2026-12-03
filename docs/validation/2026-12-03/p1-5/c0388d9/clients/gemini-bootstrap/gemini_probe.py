import hashlib,json,subprocess,signal,os,time
from pathlib import Path
from probes import BASE,ROOT,PROFILE,env_for
ENTRY=ROOT/'work/p1-5/gemini-tools/installation/node_modules/@google/gemini-cli/bundle/gemini.js'
NODE='/usr/local/bin/node'

def run_gemini(name,args,label,timeout=30):
 env=env_for(name);d=BASE/name;env.update(GEMINI_CLI_HOME=str(d/'gemini-home'),GEMINI_TELEMETRY_ENABLED='false',GEMINI_TELEMETRY_LOG_PROMPTS='false',NO_BROWSER='true')
 (d/'gemini-home').mkdir(exist_ok=True)
 cmd=[NODE,str(ENTRY),*args];p=subprocess.Popen(['/usr/bin/sandbox-exec','-f',str(PROFILE),*cmd],cwd=d/'project',env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
 timed=False
 try:out,err=p.communicate(timeout=timeout)
 except subprocess.TimeoutExpired:
  timed=True;os.killpg(p.pid,signal.SIGTERM)
  try:out,err=p.communicate(timeout=3)
  except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);out,err=p.communicate(timeout=3)
 result={'command':cmd,'exit_code':p.returncode,'timed_out':timed,'stdout':out.decode(errors='replace'),'stderr':err.decode(errors='replace')}
 (d/(label+'.json')).write_text(json.dumps(result,indent=2)+'\n');print(name,label,p.returncode,result['stdout'][:180],result['stderr'][:300],flush=True);return result

if __name__=='__main__':
 for args,label in [(['--version'],'version'),(['mcp','--help'],'mcp-help'),(['mcp','list','--help'],'list-help')]:run_gemini('gemini-calibration',args,label)
