#!/usr/bin/env python3
"""Small unauthenticated security smoke suite for a running wwv-server."""
import argparse,json,sys,urllib.error,urllib.request
p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099');a=p.parse_args()
checks=[]
def status(path):
 req=urllib.request.Request(a.url+path,headers={'User-Agent':'wwv-security-smoke'})
 try:
  with urllib.request.urlopen(req,timeout=10) as r:return r.status,r.read().decode(errors='replace')
 except urllib.error.HTTPError as e:return e.code,e.read().decode(errors='replace')
 except Exception as e:return 0,str(e)
def check(name,path,expected):
 s,b=status(path);checks.append({'name':name,'pass':s in expected,'detail':f'status={s}'})
check('entity search requires auth','/api/v1/entities/search?q=x',{401})
check('region search requires auth','/api/v1/entities/region?north=1&south=0&east=1&west=0',{401})
check('MCP catalog requires auth','/api/mcp/catalog',{401})
check('execution status requires auth','/api/ai/execution/status',{401})
check('alert rules require auth','/api/alerts',{401})
check('environment file not served','/.env',{404})
check('git metadata not served','/.git/config',{404})
s,b=status('/api/public-config.js');checks.append({'name':'public config avoids obvious secrets','pass':s==200 and 'SECRET' not in b and 'PASSWORD' not in b and 'ENCRYPTION_MASTER_KEY' not in b,'detail':f'status={s}'})
out={'pass':all(x['pass'] for x in checks),'checks':checks};print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
