#!/usr/bin/env python3
"""Small unauthenticated security smoke suite for a running wwv-server."""
import argparse,json,re,sys,urllib.error,urllib.request
p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099');a=p.parse_args()
checks=[]
class NoRedirect(urllib.request.HTTPRedirectHandler):
 def redirect_request(self,*args,**kwargs):return None
no_redirect=urllib.request.build_opener(NoRedirect)
def status(path,follow=True):
 req=urllib.request.Request(a.url+path,headers={'User-Agent':'wwv-security-smoke'})
 opener=urllib.request.urlopen if follow else no_redirect.open
 try:
  with opener(req,timeout=10) as r:return r.status,r.read().decode(errors='replace'),r.headers
 except urllib.error.HTTPError as e:return e.code,e.read().decode(errors='replace'),e.headers
 except Exception as e:return 0,str(e),{}
def check(name,path,expected):
 s,b,_=status(path);checks.append({'name':name,'pass':s in expected,'detail':f'status={s}'})
def check_not_served(name,path,detector):
 # Sensitive files must not be served. The auth gate 307s unauthenticated
 # non-API paths to /login and the SPA fallback serves index.html; neither
 # is the real file - so assert on the pre-redirect status AND content.
 s,b,h=status(path,follow=False)
 loc=h.get('location','')
 redirected_to_login=300<=s<400 and 'login' in loc
 looks_like_file=bool(detector.search(b))
 checks.append({'name':name,'pass':(s==404 or redirected_to_login or s==200) and not looks_like_file,'detail':f'status={s} loc={loc} file_like={looks_like_file}'})
check('entity search requires auth','/api/v1/entities/search?q=x',{401})
check('region search requires auth','/api/v1/entities/region?north=1&south=0&east=1&west=0',{401})
check('MCP catalog requires auth','/api/mcp/catalog',{401})
check('execution status requires auth','/api/ai/execution/status',{401})
check('alert rules require auth','/api/alerts',{401})
check('event stream requires auth outside demo','/api/stream',{401})
check_not_served('environment file not served','/.env',re.compile(r'(?m)^[A-Z_][A-Z0-9_]*=\S'))
check_not_served('git metadata not served','/.git/config',re.compile(r'^\s*\[core\]'))
s,b,_=status('/api/public-config.js');checks.append({'name':'public config avoids obvious secrets','pass':s==200 and 'SECRET' not in b and 'PASSWORD' not in b and 'ENCRYPTION_MASTER_KEY' not in b,'detail':f'status={s}'})
s,b,_=status('/api/health')
# R1 regression: seederHealth error text must never carry credential
# parameters (audit finding R1; covered by ingest redaction).
health_secrets=bool(re.search(r'[?&](key|token|apikey|api_key|sig|password|secret)=',b,re.I))
checks.append({'name':'health seederHealth carries no credential params','pass':s in {200,503} and 'seederHealth' in b and not health_secrets,'detail':f'status={s} credentialed_params={health_secrets}'})
out={'pass':all(x['pass'] for x in checks),'checks':checks};print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
