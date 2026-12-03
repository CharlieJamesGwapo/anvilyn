import errno,json,socket,subprocess,sys
from probes import BASE,CANARY,PROFILE,env_for,run
assert CANARY.read_bytes()==b'SYNTHETIC_ISOLATION_CANARY\n'
results={}
with socket.socket() as listener:
 listener.bind(('127.0.0.1',0));listener.listen(2);port=listener.getsockname()[1]
 with socket.create_connection(('127.0.0.1',port)):
  accepted,_=listener.accept();accepted.close()
 network='import socket,sys,json\ntry:\n socket.create_connection(("127.0.0.1",'+str(port)+'),timeout=2)\nexcept OSError as e:\n print(json.dumps({"denied_errno":e.errno}));sys.exit(0 if e.errno in [1,13] else 2)\nsys.exit(1)'
 file='import os,sys,json\ntry:\n f=os.open('+json.dumps(str(CANARY))+',os.O_RDONLY);os.close(f)\nexcept OSError as e:\n print(json.dumps({"denied_errno":e.errno}));sys.exit(0 if e.errno in [1,13] else 2)\nsys.exit(1)'
 write=file.replace('os.O_RDONLY','os.O_WRONLY')
 for label,code in [('network',network),('file',file),('write',write)]:
  r=subprocess.run(['/usr/bin/sandbox-exec','-f',str(PROFILE),'/usr/bin/python3','-c',code],env=env_for('calibration'),capture_output=True,text=True,timeout=10)
  results[label]={'exit_code':r.returncode,'observation':json.loads(r.stdout)};assert r.returncode==0
(BASE/'isolation-calibration.json').write_text(json.dumps(results,indent=2)+'\n');print(json.dumps(results))
for name,args,label in [('codex',['app-server','--help'],'app-server-help'),('codex',['app-server','generate-json-schema','--out',str(BASE/'codex/schema')],'generate-schema'),('claude',['--bare','mcp','add-json','--help'],'add-json-help')]:
 r=run(name,args,label);print(name,label,r['exit_code'])
