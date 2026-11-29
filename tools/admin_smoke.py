#!/usr/bin/env python3
"""End-to-end Better Auth admin-plugin smoke against a running local server."""
import argparse,http.cookiejar,json,subprocess,sys,time,urllib.error,urllib.request
p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099');a=p.parse_args()
checks=[]
def check(name,ok,detail=''):checks.append({'name':name,'pass':bool(ok),'detail':detail})
def client():
 jar=http.cookiejar.CookieJar();op=urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar))
 def req(path,method='GET',body=None):
  data=None if body is None else json.dumps(body).encode();r=urllib.request.Request(a.url+path,data=data,method=method,headers={'Content-Type':'application/json','Origin':a.url})
  try:
   with op.open(r,timeout=15) as x:return x.status,json.loads(x.read() or b'null')
  except urllib.error.HTTPError as e:
   raw=e.read()
   try:payload=json.loads(raw or b'null')
   except Exception:payload=raw.decode(errors='replace')
   return e.code,payload
 return req
def promote(email):
 sql=f'UPDATE "user" SET role=\'admin\' WHERE email=\'{email}\''
 r=subprocess.run(['docker','exec','wwv-pg-test','psql','-U','postgres','-d','wwv_authtest','-c',sql],capture_output=True,text=True)
 return r.returncode==0
stamp=int(time.time()*1000);password='Sm0ke-Trail-923x';admin_email=f'admin-smoke-{stamp}@example.com';target_email=f'admin-target-{stamp}@example.com'
admin=client();target=client();plain=client()
s,b=admin('/api/ba/sign-up/email','POST',{'name':'Admin Smoke','email':admin_email,'password':password});check('admin user signs up',s==200,f'status={s}')
check('local test database can promote admin',promote(admin_email))
s,b=admin('/api/ba/admin/list-users');check('promoted admin lists users',s==200 and isinstance(b.get('users'),list),f'status={s}')
admin_id=next((u.get('id') for u in b.get('users',[]) if u.get('email')==admin_email),'') if s==200 else ''
s,b=admin('/api/ba/admin/create-user','POST',{'name':'Target Smoke','email':target_email,'password':password,'role':'user'});check('admin creates target user',s==200 and b.get('user',{}).get('email')==target_email,f'status={s}');target_id=b.get('user',{}).get('id','') if s==200 else ''
s,b=admin('/api/ba/admin/list-users?searchField=email&searchOperator=contains&searchValue='+urllib.parse.quote(target_email));check('admin user search filters results',s==200 and b.get('total')==1 and b.get('users',[{}])[0].get('email')==target_email and 'limit' not in b and 'offset' not in b,f'status={s}')
s,b=admin('/api/ba/admin/create-user','POST',{'name':'Passwordless Smoke','email':'passwordless-'+str(stamp)+'@example.com'});check('admin creates passwordless user',s==200 and b.get('user',{}).get('role')=='user',f'status={s}')
s,b=admin('/api/ba/admin/list-users?filterField=email&filterOperator=eq&filterValue='+urllib.parse.quote(target_email)+'&limit=5&offset=0&sortBy=email&sortDirection=asc');check('admin user filter/sort/pagination shape',s==200 and b.get('total')==1 and b.get('limit')==5 and 'offset' not in b and b.get('users',[{}])[0].get('email')==target_email,f'status={s}')
s,b=admin('/api/ba/admin/set-role','POST',{'userId':target_id,'role':'user'});check('admin sets target role',s==200 and b.get('user',{}).get('role')=='user',f'status={s}')
s,b=plain('/api/ba/sign-in/email','POST',{'email':'passwordless-'+str(stamp)+'@example.com','password':'wrong'});check('passwordless user has no credential account',s==401 and b.get('code')=='INVALID_EMAIL_OR_PASSWORD',f'status={s}')
s,b=target('/api/ba/sign-in/email','POST',{'email':target_email,'password':password});check('target signs in before ban',s==200,f'status={s}')
s,b=admin('/api/ba/admin/list-user-sessions','POST',{'userId':target_id});check('admin lists target sessions',s==200 and len(b.get('sessions',[]))>=1,f'status={s}');session_token=b.get('sessions',[{}])[0].get('token','') if s==200 else ''
s,b=admin('/api/ba/admin/revoke-user-session','POST',{'sessionToken':session_token});check('admin revokes one target session',s==200 and b.get('success') is True,f'status={s}')
s,b=target('/api/ba/sign-in/email','POST',{'email':target_email,'password':password})
s,b=admin('/api/ba/admin/revoke-user-sessions','POST',{'userId':target_id});check('admin revokes all target sessions',s==200 and b.get('success') is True,f'status={s}')
s,b=target('/api/ba/session');check('revoked target session is invalid',s==200 and b is None,f'status={s}')
s,b=admin('/api/ba/admin/ban-user','POST',{'userId':target_id,'banReason':'smoke test'});check('admin bans target user',s==200 and b.get('user',{}).get('banned') is True,f'status={s}')
s,b=target('/api/ba/sign-in/email','POST',{'email':target_email,'password':password});check('banned target cannot sign in',s==403,f'status={s}')
s,b=admin('/api/ba/admin/unban-user','POST',{'userId':target_id});check('admin unbans target user',s==200 and b.get('user',{}).get('banned') is False,f'status={s}')
s,b=target('/api/ba/sign-in/email','POST',{'email':target_email,'password':password});check('unbanned target signs in',s==200,f'status={s}')
s,b=admin('/api/ba/admin/get-user?id='+target_id);check('admin gets target user',s==200 and b.get('id')==target_id,f'status={s}')
s,b=admin('/api/ba/admin/update-user','POST',{'userId':target_id,'data':{'name':'Target Updated','emailVerified':True}});check('admin updates target user',s==200 and b.get('name')=='Target Updated' and b.get('emailVerified') is True,f'status={s}')
s,b=admin('/api/ba/admin/set-user-password','POST',{'userId':target_id,'newPassword':'N3w-Trail-923x'});check('admin sets target password',s==200 and b.get('status') is True,f'status={s}')
s,b=client()('/api/ba/sign-in/email','POST',{'email':target_email,'password':'N3w-Trail-923x'});check('target signs in with admin-set password',s==200,f'status={s}')
s,b=admin('/api/ba/admin/has-permission','POST',{'permissions':{'user':['ban']}});check('admin permission check succeeds',s==200 and b.get('success') is True,f'status={s}')
s,b=admin('/api/ba/admin/impersonate-user','POST',{'userId':target_id});check('admin impersonates target user',s==200 and b.get('user',{}).get('id')==target_id,f'status={s}')
s,b=admin('/api/ba/session');check('impersonated session becomes target',s==200 and b.get('user',{}).get('id')==target_id,f'status={s}')
s,b=admin('/api/ba/admin/stop-impersonating','POST',{});check('admin stops impersonating target',s==200,f'status={s}')
s,b=admin('/api/ba/session');check('restored session becomes admin',s==200 and b.get('user',{}).get('id')==admin_id,f'status={s}')
s,b=plain('/api/ba/sign-up/email','POST',{'name':'Plain Smoke','email':f'plain-{stamp}@example.com','password':password})
s,b=plain('/api/ba/admin/list-users');check('non-admin cannot list users',s==403,f'status={s}')
s,b=admin('/api/ba/admin/remove-user','POST',{'userId':target_id});check('admin removes target user',s==200 and b.get('success') is True,f'status={s}')
s,b=admin('/api/ba/admin/list-users?limit=100');check('removed target absent from user list',s==200 and not any(u.get('id')==target_id for u in b.get('users',[])),f'status={s}')
out={'pass':all(x['pass'] for x in checks),'checks':checks};print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
