#!/usr/bin/env python3
"""End-to-end email auth smoke against a running PostgreSQL-backed wwv-server."""
import argparse,base64,http.cookiejar,json,sys,time,urllib.error,urllib.parse,urllib.request
p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099');a=p.parse_args()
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
class NoRedirect(urllib.request.HTTPRedirectHandler):
 def redirect_request(self,req,fp,code,msg,headers,newurl):return None
no_redirect_op=urllib.request.build_opener(NoRedirect,urllib.request.HTTPCookieProcessor(jar))
def raw_req(path,method='GET',body=None):
 data=None if body is None else json.dumps(body).encode();r=urllib.request.Request(a.url+path,data=data,method=method,headers={'Content-Type':'application/json','Origin':a.url})
 try:
  with no_redirect_op.open(r,timeout=15) as x:return x.status,dict(x.headers),x.read()
 except urllib.error.HTTPError as e:return e.code,dict(e.headers),e.read()
checks=[]
def check(name,ok,detail=''):checks.append({'name':name,'pass':bool(ok),'detail':detail})
def header_location(h):return h.get('Location') or h.get('location','')

def raw_form_req(path,form):
 data=urllib.parse.urlencode(form).encode();r=urllib.request.Request(a.url+path,data=data,method='POST',headers={'Content-Type':'application/x-www-form-urlencoded','Origin':a.url})
 try:
  with no_redirect_op.open(r,timeout=15) as x:return x.status,dict(x.headers),x.read()
 except urllib.error.HTTPError as e:return e.code,dict(e.headers),e.read()

def raw_text_req(path,text):
 r=urllib.request.Request(a.url+path,data=text.encode(),method='POST',headers={'Content-Type':'text/plain','Origin':a.url})
 try:
  with no_redirect_op.open(r,timeout=15) as x:return x.status,dict(x.headers),x.read()
 except urllib.error.HTTPError as e:return e.code,dict(e.headers),e.read()

def raw_stateless_req(path,body,extra_headers=None):
 headers={'Content-Type':'application/json','Origin':a.url};headers.update(extra_headers or {})
 r=urllib.request.Request(a.url+path,data=json.dumps(body).encode(),method='POST',headers=headers)
 stateless=urllib.request.build_opener(NoRedirect)
 try:
  with stateless.open(r,timeout=15) as x:return x.status,dict(x.headers),x.read()
 except urllib.error.HTTPError as e:return e.code,dict(e.headers),e.read()

def raw_method_req(path,method):
 r=urllib.request.Request(a.url+path,method=method,headers={'Origin':a.url})
 try:
  with no_redirect_op.open(r,timeout=15) as x:return x.status,dict(x.headers),x.read()
 except urllib.error.HTTPError as e:return e.code,dict(e.headers),e.read()
email=f'wwv-smoke-{int(time.time()*1000)}@example.com';password='Sm0ke-Trail-923x'
form_email=f'wwv-form-{int(time.time()*1000)}@example.com'
s,h,raw=raw_form_req('/api/ba/sign-up/email',{'name':'Form Smoke','email':form_email,'password':password});payload=json.loads(raw or b'{}');check('email sign-up accepts form-encoded body',s==200 and payload.get('user',{}).get('email')==form_email,f'status={s}')
s,h,raw=raw_text_req('/api/ba/sign-in/email','email=x');check('email sign-in rejects disallowed media type',s==415 and b'UNSUPPORTED_MEDIA_TYPE' in raw and b'text/plain' in raw,f'status={s}')
s,b=req('/api/ba/sign-up/email','POST',{'name':'Smoke Test','email':email,'password':password});check('email sign-up creates session',s==200 and b.get('user',{}).get('email')==email and len(jar)>0,f'status={s}')
s,b=req('/api/ba/session');check('session endpoint returns user',s==200 and b and b.get('user',{}).get('email')==email,f'status={s}')
s,b=req('/api/v1/entities/search?q=quake');check('authenticated entity search authorized',s==200 and isinstance(b,dict),f'status={s}')
s,b=req('/api/ba/one-time-token/generate');check('one-time token generation succeeds',s==200 and bool(b.get('token')),f'status={s}')
ott=b.get('token','') if s==200 else ''
s,b=req('/api/ba/one-time-token/verify','POST',{'token':ott});check('one-time token verify restores session',s==200 and b.get('user',{}).get('email')==email,f'status={s}')
slug=f'org-smoke-{int(time.time()*1000)}'
s,b=req('/api/ba/organization/check-slug','POST',{'slug':slug});check('organization slug availability succeeds',s==200 and b.get('status') is True,f'status={s}')
s,b=req('/api/ba/organization/create','POST',{'name':'Smoke Org','slug':slug,'metadata':{'purpose':'smoke'}});check('organization creation creates owner membership',s==200 and b.get('slug')==slug and len(b.get('members',[]))==1 and b['members'][0].get('role')=='owner',f'status={s}')
org_id=b.get('id','') if s==200 else ''
s,b=req('/api/ba/organization/list');check('organization list includes created organization',s==200 and any(o.get('id')==org_id for o in b),f'status={s}')
s,b=req('/api/ba/organization/set-active','POST',{'organizationId':org_id});check('organization set-active succeeds for member',s==200 and b.get('id')==org_id,f'status={s}')
s,b=req('/api/ba/organization/check-slug','POST',{'slug':slug});check('organization slug conflict rejected',s==400,f'status={s}')
s,b=req('/api/ba/organization/get-full-organization');check('active organization lookup succeeds',s==200 and b.get('id')==org_id,f'status={s}')
s,b=req('/api/ba/organization/get-full-organization');check('full organization includes owner member',s==200 and b.get('id')==org_id and len(b.get('members',[]))==1 and b['members'][0].get('role')=='owner',f'status={s}')
s,b=req('/api/ba/organization/list-members');check('organization member list includes owner user',s==200 and b.get('total')==1 and b.get('members',[{}])[0].get('user',{}).get('email')==email,f'status={s}')
s,b=req('/api/ba/organization/update','POST',{'organizationId':org_id,'data':{'name':'Smoke Org Updated','metadata':{'purpose':'updated-smoke'}}});check('organization owner update succeeds',s==200 and b.get('name')=='Smoke Org Updated' and b.get('metadata',{}).get('purpose')=='updated-smoke',f'status={s}')

s,b=req('/api/ba/organization/set-active','POST',{'organizationId':None});check('organization set-active clears active organization',s==200 and b is None,f'status={s}')
s,b=req('/api/ba/api-key/create','POST',{'name':'Smoke key','expiresIn':86400});check('better-auth api key creation succeeds',s==200 and bool(b.get('key')) and bool(b.get('id')),f'status={s}')
api_key=b.get('key','') if s==200 else ''
api_key_id=b.get('id','') if s==200 else ''
s,b=req('/api/ba/api-key/list');check('better-auth api key list succeeds',s==200 and any(k.get('id')==api_key_id for k in b.get('apiKeys',[])),f'status={s}')
s,b=req('/api/ba/api-key/get?id='+api_key_id);check('better-auth api key get succeeds',s==200 and b.get('id')==api_key_id and 'key' not in b,f'status={s}')
s,b=req('/api/ba/api-key/update','POST',{'keyId':api_key_id,'name':'Smoke key updated','enabled':True});check('better-auth api key update succeeds',s==200 and b.get('name')=='Smoke key updated',f'status={s}')
s,h,raw=raw_req('/api/ba/api-key/verify','POST',{'key':api_key});check('api-key verify is server-only and not an HTTP route',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,b=req('/api/ba/api-key/delete','POST',{'keyId':api_key_id});check('better-auth api key delete succeeds',s==200 and b.get('success') is True,f'status={s}')
s,h,raw=raw_req('/api/ba/api-key/delete-all-expired-api-keys','POST',{});check('api-key delete-all-expired is server-only and not an HTTP route',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,b=req('/api/ba/jwks');check('jwks endpoint lazily exposes ed25519 key',s==200 and len(b.get('keys',[]))>0 and b['keys'][0].get('kty')=='OKP' and b['keys'][0].get('alg')=='EdDSA',f'status={s}')
s,b=req('/api/ba/token');check('jwt token endpoint issues signed token',s==200 and len(b.get('token','').split('.'))==3,f'status={s}')
if s==200 and b.get('token'):
 try:
  header=json.loads(base64.urlsafe_b64decode(b['token'].split('.')[0]+'=='))
  check('jwt header uses eddsa key id',header.get('alg')=='EdDSA' and bool(header.get('kid')),str(header))
 except Exception as e:check('jwt header uses eddsa key id',False,str(e))
s,b=req('/api/ba/organization/delete','POST',{'organizationId':org_id});check('organization owner delete succeeds',s==200 and b.get('id')==org_id,f'status={s}')
s,b=req('/api/ba/organization/list');check('deleted organization absent from list',s==200 and not any(o.get('id')==org_id for o in b),f'status={s}')
s,b=req('/api/ba/sign-out','POST',{});check('sign-out succeeds',s==200 and b.get('success') is True,f'status={s}')
s,b=req('/api/ba/session');check('sign-out invalidates session',s==200 and b is None,f'status={s}')
s,b=req('/api/v1/entities/search?q=quake');check('protected API rejects signed-out session',s==401,f'status={s}')
s,b=req('/api/ba/sign-in/email','POST',{'email':email,'password':password});check('email sign-in creates fresh session',s==200 and b.get('user',{}).get('email')==email,f'status={s}')
s,h,raw=raw_form_req('/api/ba/sign-in/email',{'email':email,'password':password});payload=json.loads(raw or b'{}');check('email sign-in accepts form-encoded body',s==200 and payload.get('user',{}).get('email')==email,f'status={s}')
s,h,raw=raw_form_req('/api/ba/sign-up/email',{'name':'Form Smoke'});check('email sign-up validates form-encoded body',s==400 and b'received undefined' in raw,f'status={s}')
s,b=req('/api/ba/sign-in/email','POST',{'email':'not-an-email','password':password});check('email sign-in rejects invalid email shape',s==400 and b.get('code')=='INVALID_EMAIL',f'status={s}')
s,h,raw=raw_req('/api/ba/update-user','POST',{'name':'Smoke Test Updated'});payload=json.loads(raw or b'{}');cookie=h.get('Set-Cookie') or h.get('set-cookie','');check('update-user refreshes session cookie',s==200 and payload.get('status') is True and 'better-auth.session_token=' in cookie,f'status={s}')
s,b=req('/api/ba/update-user','POST',{'unknown':'ignored'});check('update-user ignores unknown-only input as no fields',s==400 and b.get('message')=='No fields to update',f'status={s}')
s,b=req('/api/ba/update-session','POST',{});check('update-session rejects empty update without error code',s==400 and b.get('message')=='No fields to update' and 'code' not in b,f'status={s} payload={b}')
s,b=req('/api/ba/update-session','POST',{'activeOrganizationId':'org'});check('update-session ignores unknown active organization field',s==400 and b.get('message')=='No fields to update' and 'code' not in b,f'status={s} payload={b}')
s,h,raw=raw_req('/api/ba/delete-user','POST',{});check('disabled delete-user returns empty not-found response',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,h,raw=raw_req('/api/ba/update-user','POST',{'image':None});check('update-user accepts nullable image',s==200 and json.loads(raw or b'{}').get('status') is True,f'status={s}')
s,h,raw=raw_req('/api/ba/update-user','POST',{'name':None});check('update-user null name fails with empty server error',s==500 and raw==b'',f'status={s} body={raw[:80]!r}')
s,h,raw=raw_req('/api/ba/update-user','POST',{'image':42});check('update-user non-string image fails with empty server error',s==500 and raw==b'',f'status={s} body={raw[:80]!r}')
s,b=req('/api/ba/revoke-session','POST',{'token':''});check('revoke-session accepts empty token as upstream no-op',s==200 and b.get('status') is True,f'status={s}')
s,b=req('/api/ba/revoke-session','POST',{});check('revoke-session validates missing token',s==400 and b.get('code')=='VALIDATION_ERROR' and 'received undefined' in b.get('message',''),f'status={s}')
s,b=req('/api/ba/revoke-session','POST',{'token':None});check('revoke-session rejects null token',s==400 and 'received null' in b.get('message',''),f'status={s}')
s,h,raw=raw_req('/api/ba/sign-in/email','POST',{'email':email,'password':password,'callbackURL':'https://untrusted.example/callback'});check('email sign-in rejects untrusted callbackURL',s==403 and b'INVALID_CALLBACK_URL' in raw,f'status={s}')
s,h,raw=raw_req('/api/ba/sign-in/email?callbackURL=https://untrusted.example/query','POST',{'email':email,'password':password});check('query callbackURL is trusted-origin validated',s==403 and b'INVALID_CALLBACK_URL' in raw,f'status={s}')
s,h,raw=raw_req('/api/ba/sign-in/email','POST',{'email':email,'password':password,'callbackURL':{'bad':True}});payload=json.loads(raw or b'{}');check('non-string callbackURL fails before schema validation',s==400 and payload.get('message')=='Invalid callbackURL: expected a string' and 'code' not in payload,f'status={s} payload={payload}')
s,h,raw=raw_req('/api/ba/sign-in/email?callbackURL=/one&callbackURL=/two','POST',{'email':email,'password':password});payload=json.loads(raw or b'{}');check('duplicate query callbackURL becomes invalid array',s==400 and payload.get('message')=='Invalid callbackURL: expected a string',f'status={s} payload={payload}')
s,h,raw=raw_req('/api/ba/sign-in/email','POST',{'email':email,'password':password,'callbackURL':'/signed-in'});loc=header_location(h);payload=json.loads(raw or b'{}');check('email sign-in accepts relative callbackURL',s==200 and loc=='/signed-in' and payload.get('redirect') is True,f'status={s} location={loc}')
s,b=req('/api/ba/request-password-reset','POST',{'email':email,'redirectTo':'https://untrusted.example/reset'});check('password reset redirectTo is trusted-origin validated',s==403 and b.get('code')=='INVALID_REDIRECT_URL',f'status={s}')
s,b=req('/api/ba/request-password-reset','POST',{'email':email,'redirectTo':'/reset'});check('password reset trusted redirect reaches disabled handler',s==400 and b.get('code')=='RESET_PASSWORD_DISABLED',f'status={s}')
s,h,raw=raw_stateless_req('/api/ba/sign-in/email',{'email':email,'password':password},{'Sec-Fetch-Site':'cross-site','Sec-Fetch-Mode':'navigate','Sec-Fetch-Dest':'document'});check('credential endpoints block cross-site navigation after validation',s==403 and b'CROSS_SITE_NAVIGATION_LOGIN_BLOCKED' in raw,f'status={s}')
s,h,raw=raw_stateless_req('/api/ba/sign-in/email',{'email':email},{'Sec-Fetch-Site':'cross-site','Sec-Fetch-Mode':'navigate','Sec-Fetch-Dest':'document'});check('credential schema validation precedes form csrf',s==400 and b'VALIDATION_ERROR' in raw,f'status={s}')
s,h,raw=raw_stateless_req('/api/ba/request-password-reset',{'email':email},{'Sec-Fetch-Site':'cross-site','Sec-Fetch-Mode':'navigate','Sec-Fetch-Dest':'document'});check('non-credential mutations do not apply form csrf',s==400 and b'RESET_PASSWORD_DISABLED' in raw,f'status={s}')
s,h,raw=raw_req('/api/ba/callback/google');loc=header_location(h);check('oauth callback missing state redirects to error',s==302 and 'error=state_not_found' in loc,f'status={s} location={loc}')
s,h,raw=raw_req('/api/ba/callback/google?state=missing&code=abc');loc=header_location(h);check('oauth callback unknown state redirects mismatch',s==302 and 'error=state_mismatch' in loc,f'status={s} location={loc}')
s,h,raw=raw_req('/api/ba/callback/google','POST',{'code':'abc','state':'body'});loc=header_location(h);check('oauth callback post redirects to get callback',s==302 and '/api/ba/callback/google?code=abc&state=body' in loc,f'status={s} location={loc}')
s,h,raw=raw_req('/api/ba/callback/google','POST',{'code':None});check('oauth callback validates nullable fields',s==400 and b'received null' in raw,f'status={s}')
s,h,raw=raw_req('/api/ba/callback/google?code=one&code=two');check('oauth callback duplicate query fields validate as arrays',s==400 and b'[query.code] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/get-invitation?id=one&id=two');check('get-invitation duplicate id validates as array',s==400 and b'[query.id] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/list-user-invitations?email=a%40example.com&email=b%40example.com');check('list-user-invitations duplicate email validates as array',s==400 and b'[query.email] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_method_req('/api/ba/organization/get-organization','GET');check('upstream has no shorthand organization lookup route',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,h,raw=raw_method_req('/api/ba/get-session','HEAD');check('better-auth get route rejects head method as not found',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,h,raw=raw_method_req('/api/ba/verify-email','POST');check('better-auth get-only route rejects post as not found',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,h,raw=raw_method_req('/api/ba/sign-out','GET');check('better-auth post-only route rejects get as not found',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,h,raw=raw_method_req('/api/ba/sign-out','OPTIONS');check('better-auth route rejects options as not found',s==404 and raw==b'',f'status={s} body={raw[:80]!r}')
s,b=req('/api/ba/sign-out','POST',{});check('cleanup sign-out succeeds',s==200,f'status={s}')
s,b=req('/api/ba/revoke-session','POST',{});check('revoke-session validation precedes authentication',s==400 and b.get('code')=='VALIDATION_ERROR',f'status={s}')
s,b=req('/api/ba/revoke-session','POST',{'token':''});check('revoke-session valid shape then requires authentication',s==401,f'status={s}')
s,b=req('/api/ba/change-password','POST',{});check('change-password validation precedes authentication',s==400 and b.get('code')=='VALIDATION_ERROR',f'status={s}')
s,b=req('/api/ba/unlink-account','POST',{});check('unlink-account validation precedes authentication',s==400 and b.get('code')=='VALIDATION_ERROR',f'status={s}')
s,b=req('/api/ba/unlink-account','POST',{'providerId':'credential'});check('unlink-account valid shape then requires authentication',s==401,f'status={s}')
s,h,raw=raw_req('/api/ba/admin/get-user');check('admin get-user validates missing id before authentication',s==400 and b'[query.id] Invalid input: expected string, received undefined' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/admin/get-user?id=one&id=two');check('admin get-user duplicate id validates as array',s==400 and b'[query.id] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/admin/list-users?searchField=invalid');check('admin list-users validates enum before authentication',s==400 and b'[query.searchField] Invalid option' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/list-invitations?organizationId=one&organizationId=two');check('list invitations validates duplicate organization id before authentication',s==400 and b'[query.organizationId] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/get-active-member-role?userId=one&userId=two');check('active member role validates duplicate user id before authentication',s==400 and b'[query.userId] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/list-members?limit=one&limit=two');check('list members validates duplicate limit before authentication',s==400 and b'[query.limit] Invalid input' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/list-members?organizationId=one&organizationId=two');check('list members validates duplicate organization id before authentication',s==400 and b'[query.organizationId] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/organization/get-full-organization?membersLimit=one&membersLimit=two');check('full organization validates duplicate members limit before authentication',s==400 and b'[query.membersLimit] Invalid input' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/delete-user/callback?token=one&token=two');check('delete-user callback validates duplicate token',s==400 and b'[query.token] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/delete-user/callback?token=abc&callbackURL=/one&callbackURL=/two');check('delete-user callback validates duplicate callback url',s==400 and b'[query.callbackURL] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/account-info?accountId=one&accountId=two');check('account-info validates duplicate account id before authentication',s==400 and b'[query.accountId] Invalid input: expected string, received array' in raw,f'status={s} body={raw[:100]!r}')
s,h,raw=raw_req('/api/ba/account-info');check('account-info unauthenticated response is empty',s==401 and raw==b'',f'status={s} body={raw[:80]!r}')
s,b=req('/api/ba/api-key/create','POST',{'name':'Bad prefix','prefix':'bad!'});check('api-key create validates prefix regex',s==400 and b.get('code')=='VALIDATION_ERROR' and 'Invalid prefix format' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/api-key/create','POST',{'name':'Server only','remaining':1});check('api-key create rejects numeric remaining as server-only before authentication',s==400 and b.get('code')=='SERVER_ONLY_PROPERTY' and b.get('message')=="The property you're trying to set can only be set from the server auth instance only.",f'status={s} payload={b}')
s,b=req('/api/ba/api-key/create','POST',{'name':'Null remaining','remaining':None});check('api-key create treats explicit null remaining like the schema default',s==401 and b.get('code')=='UNAUTHORIZED_SESSION',f'status={s} payload={b}')
s,b=req('/api/ba/api-key/create','POST',{'name':'Bad expiry','expiresIn':'86400'});check('api-key create validates expiresIn before authentication',s==400 and b.get('code')=='VALIDATION_ERROR' and '[body.expiresIn] Invalid input: expected number, received string' in b.get('message',''),f'status={s} payload={b}')
s,h,raw=raw_req('/api/ba/api-key/get');check('api-key get validates missing id before authentication',s==400 and b'[query.id] Invalid input: expected string, received undefined' in raw,f'status={s} body={raw[:100]!r}')
s,b=req('/api/ba/api-key/get?id=missing');check('api-key get uses standard session unauthorized shape',s==401 and b.get('code')=='UNAUTHORIZED' and b.get('message')=='Unauthorized',f'status={s} payload={b}')
s,b=req('/api/ba/api-key/list');check('api-key list uses standard session unauthorized shape',s==401 and b.get('code')=='UNAUTHORIZED' and b.get('message')=='Unauthorized',f'status={s} payload={b}')
s,b=req('/api/ba/api-key/delete','POST',{});check('api-key delete validates missing keyId before authentication',s==400 and '[body.keyId] Invalid input: expected string, received undefined' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/api-key/delete','POST',{'keyId':1});check('api-key delete validates keyId type before authentication',s==400 and '[body.keyId] Invalid input: expected string, received number' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/one-time-token/verify','POST',{});check('one-time-token verify validates missing token',s==400 and '[body.token] Invalid input: expected string, received undefined' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/one-time-token/verify','POST',{'token':'invalid'});check('one-time-token invalid error has message without code',s==400 and b.get('message')=='Invalid token' and 'code' not in b,f'status={s} payload={b}')
s,b=req('/api/ba/sign-in/social','POST',{});check('sign-in social validates missing provider',s==400 and '[body.provider] Invalid input' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/sign-in/social','POST',{'provider':1});check('sign-in social validates provider type',s==400 and '[body.provider] Invalid input' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/sign-in/social','POST',{'provider':'google'});check('sign-in social unconfigured provider is not found',s==404 and b.get('code')=='PROVIDER_NOT_FOUND' and b.get('message')=='Provider not found',f'status={s} payload={b}')
s,b=req('/api/ba/link-social','POST',{});check('link-social validates missing provider before authentication',s==400 and '[body.provider] Invalid input' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/link-social','POST',{'provider':'google'});check('link-social requires authentication after validation',s==401 and b.get('code')=='UNAUTHORIZED',f'status={s} payload={b}')
s,b=req('/api/ba/get-access-token','POST',{});check('get-access-token validates missing providerId before authentication',s==400 and '[body.providerId] Invalid input: expected string, received undefined' in b.get('message',''),f'status={s} payload={b}')
s,b=req('/api/ba/refresh-token','POST',{'providerId':1});check('refresh-token validates providerId type before authentication',s==400 and '[body.providerId] Invalid input: expected string, received number' in b.get('message',''),f'status={s} payload={b}')
s,h,raw=raw_req('/api/ba/get-access-token','POST',{'providerId':'google'});check('get-access-token unauthenticated response is empty',s==401 and raw==b'',f'status={s} body={raw[:80]!r}')
s,b=req('/api/ba/sign-in/email','POST',{'email':email,'password':password})
uid=None
if s==200:
 s,b=req('/api/ba/get-session');uid=b.get('user',{}).get('id') if isinstance(b,dict) else None
s,b=req('/api/ba/api-key/create','POST',{'name':'UpdateUserIdKey'}) if uid else (0,{})
key_id=b.get('id') if s==200 else None
s,b=req('/api/ba/api-key/update','POST',{'keyId':key_id,'userId':uid,'name':'CoercedMatch'}) if key_id else (0,{})
check('api-key update accepts matching userId',s==200 and b.get('name')=='CoercedMatch',f'status={s} payload={str(b)[:90]}')
s,b=req('/api/ba/api-key/update','POST',{'keyId':key_id,'userId':'other-user'}) if key_id else (0,{})
check('api-key update rejects mismatched userId with unauthorized session',s==401 and isinstance(b,dict) and b.get('code')=='UNAUTHORIZED_SESSION',f'status={s} payload={b}')
s,b=req('/api/ba/api-key/update','POST',{'keyId':key_id,'userId':12345}) if key_id else (0,{})
check('api-key update coerces numeric userId before comparison',s==401 and isinstance(b,dict) and b.get('code')=='UNAUTHORIZED_SESSION',f'status={s} payload={b}')
s,b=req('/api/ba/api-key/list?limit=abc');check('api-key list rejects non-numeric limit as NaN',s==400 and '[query.limit] Invalid input: expected number, received NaN' in (b.get('message','') if isinstance(b,dict) else ''),f'status={s} payload={b}')
s,b=req('/api/ba/api-key/list?limit=1.5');check('api-key list rejects fractional limit as non-integer',s==400 and '[query.limit] Invalid input: expected int, received number' in (b.get('message','') if isinstance(b,dict) else ''),f'status={s} payload={b}')
s,b=req('/api/ba/api-key/list?offset=-2');check('api-key list rejects negative offset',s==400 and '[query.offset] Too small: expected number to be >=0' in (b.get('message','') if isinstance(b,dict) else ''),f'status={s} payload={b}')
s,b=req('/api/ba/verify-password','POST',{});check('verify-password validates missing password before authentication',s==400 and '[body.password] Invalid input: expected string, received undefined' in (b.get('message','') if isinstance(b,dict) else ''),f'status={s} payload={b}')
s,h,raw=raw_method_req('/api/ba/verify-password','GET');check('verify-password rejects get method as not found',s==404 and raw==b'',f'status={s}')
s,b=req('/api/ba/sign-in/email','POST',{'email':email,'password':password})
s,b=req('/api/ba/verify-password','POST',{'password':'wrong-password'});check('verify-password rejects incorrect password',s==400 and isinstance(b,dict) and b.get('code')=='INVALID_PASSWORD' and b.get('message')=='Invalid password',f'status={s} payload={b}')
s,b=req('/api/ba/verify-password','POST',{'password':password});check('verify-password accepts correct password',s==200 and isinstance(b,dict) and b.get('status')==True,f'status={s} payload={b}')
upper_email=email.upper()
s,b=req('/api/ba/sign-in/email','POST',{'email':upper_email,'password':password});check('sign-in lowercases email lookup',s==200 and isinstance(b,dict) and b.get('user',{}).get('email')==email,f'status={s} payload={str(b)[:80]}')
out={'pass':all(x['pass'] for x in checks),'checks':checks};print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
