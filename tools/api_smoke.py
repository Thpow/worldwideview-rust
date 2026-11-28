#!/usr/bin/env python3
"""Small unauthenticated API smoke suite for a running wwv-server."""
import argparse, json, sys, urllib.request

parser=argparse.ArgumentParser();parser.add_argument('--url',default='http://127.0.0.1:18099');args=parser.parse_args()
checks=[]
def check(name,path,predicate):
 try:
  with urllib.request.urlopen(args.url+path,timeout=10) as r: body=r.read(); status=r.status
 except Exception as e:
  checks.append({'name':name,'pass':False,'detail':str(e)});return
 try: data=json.loads(body)
 except Exception: data=body.decode(errors='replace')
 ok=predicate(status,data)
 checks.append({'name':name,'pass':bool(ok),'detail':f'status={status}'})
check('health','/api/health',lambda s,d:s==200 and isinstance(d,dict))
check('readiness','/api/health/readiness',lambda s,d:s in (200,503))
check('layers','/api/layers',lambda s,d:s==200 and isinstance(d,list) and len(d)>0)
check('data catalog','/api/data-sources/catalog',lambda s,d:s==200)
check('entity summary','/api/entities/summary',lambda s,d:s==200 and 'total_entities' in d)
check('earthquake proxy','/api/earthquake',lambda s,d:s in (200,502))
check('iss position','/api/iss',lambda s,d:s in (200,502))
check('public config','/api/public-config.js',lambda s,d:s==200 and 'WWV_ENGINE_CONFIG' in d)
check('build metadata','/api/build',lambda s,d:s==200)
check('weather layers','/api/weather/layers',lambda s,d:s in (200,401,503))
result={'pass':all(x['pass'] for x in checks),'checks':checks}
print(json.dumps(result,indent=2))
sys.exit(0 if result['pass'] else 1)
