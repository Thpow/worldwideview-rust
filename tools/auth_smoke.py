#!/usr/bin/env python3
"""End-to-end email auth smoke against a running PostgreSQL-backed wwv-server."""
import argparse,base64,http.cookiejar,json,sys,time,urllib.error,urllib.request
p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099');a=p.parse_args()
jar=http.cookiejar.CookieJar();op=urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar))
def req(path,method='GET',body=None):
 data=None if body is None else json.dumps(body).encode();r=urllib.request.Request(a.url+path,data=data,method=method,headers={'Content-Type':'application/json'})
 try:
  with op.open(r,timeout=15) as x:return x.status,json.loads(x.read() or b'null')
 except urllib.error.HTTPError as e:
  raw=e.read()
  try:payload=json.loads(raw or b'null')
  except Exception:payload=raw.decode(errors='replace')
  return e.code,payload
checks=[]
def check(name,ok,detail=''):checks.append({'name':name,'pass':bool(ok),'detail':detail})
email=f'wwv-smoke-{int(time.time()*1000)}@example.com';password='Sm0ke-Trail-923x'
s,b=req('/api/ba/sign-up/email','POST',{'name':'Smoke Test','email':email,'password':password});check('email sign-up creates session',s==200 and b.get('user',{}).get('email')==email and len(jar)>0,f'status={s}')
s,b=req('/api/ba/session');check('session endpoint returns user',s==200 and b and b.get('user',{}).get('email')==email,f'status={s}')
s,b=req('/api/v1/entities/search?q=quake');check('authenticated entity search authorized',s==200 and isinstance(b,dict),f'status={s}')
s,b=req('/api/ba/one-time-token/generate');check('one-time token generation succeeds',s==200 and bool(b.get('token')),f'status={s}')
ott=b.get('token','') if s==200 else ''
s,b=req('/api/ba/one-time-token/verify','POST',{'token':ott});check('one-time token verify restores session',s==200 and b.get('user',{}).get('email')==email,f'status={s}')
s,b=req('/api/ba/jwks');check('jwks endpoint lazily exposes ed25519 key',s==200 and len(b.get('keys',[]))>0 and b['keys'][0].get('kty')=='OKP' and b['keys'][0].get('alg')=='EdDSA',f'status={s}')
s,b=req('/api/ba/token');check('jwt token endpoint issues signed token',s==200 and len(b.get('token','').split('.'))==3,f'status={s}')
if s==200 and b.get('token'):
 try:
  header=json.loads(base64.urlsafe_b64decode(b['token'].split('.')[0]+'=='))
  check('jwt header uses eddsa key id',header.get('alg')=='EdDSA' and bool(header.get('kid')),str(header))
 except Exception as e:check('jwt header uses eddsa key id',False,str(e))
s,b=req('/api/ba/sign-out','POST',{});check('sign-out succeeds',s==200 and b.get('success') is True,f'status={s}')
s,b=req('/api/ba/session');check('sign-out invalidates session',s==200 and b is None,f'status={s}')
s,b=req('/api/v1/entities/search?q=quake');check('protected API rejects signed-out session',s==401,f'status={s}')
s,b=req('/api/ba/sign-in/email','POST',{'email':email,'password':password});check('email sign-in creates fresh session',s==200 and b.get('user',{}).get('email')==email,f'status={s}')
s,b=req('/api/ba/sign-out','POST',{});check('cleanup sign-out succeeds',s==200,f'status={s}')
out={'pass':all(x['pass'] for x in checks),'checks':checks};print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
