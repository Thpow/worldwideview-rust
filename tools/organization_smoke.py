#!/usr/bin/env python3
"""End-to-end organization and invitation smoke against a running server."""
import argparse,http.cookiejar,json,sys,time,urllib.error,urllib.request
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
stamp=int(time.time()*1000);password='Sm0ke-Trail-923x'
owner=client();member=client();rejecter=client()
owner_email=f'org-owner-{stamp}@example.com';member_email=f'org-member-{stamp}@example.com';reject_email=f'org-reject-{stamp}@example.com';slug=f'org-invite-{stamp}'
s,b=owner('/api/ba/sign-up/email','POST',{'name':'Owner Smoke','email':owner_email,'password':password});check('owner signs up',s==200,f'status={s}')
s,b=owner('/api/ba/organization/create','POST',{'name':'Invitation Smoke Org','slug':slug});check('owner creates organization',s==200 and bool(b.get('id')),f'status={s}');org_id=b.get('id','')
s,b=owner('/api/ba/organization/invite-member','POST',{'organizationId':org_id,'email':member_email,'role':'member'});check('owner creates member invitation',s==200 and b.get('email')==member_email and b.get('status')=='pending',f'status={s}');invite_id=b.get('id','')
s,b=owner('/api/ba/organization/invite-member','POST',{'organizationId':org_id,'email':member_email,'role':'member'});check('duplicate pending invitation rejected',s==400,f'status={s}')
s,b=owner('/api/ba/organization/invite-member','POST',{'organizationId':org_id,'email':member_email,'role':'member','resend':True});check('resend refreshes pending invitation',s==200 and b.get('id')==invite_id,f'status={s}')
s,b=owner('/api/ba/organization/list-invitations');check('owner lists organization invitations',s==200 and any(i.get('id')==invite_id for i in b),f'status={s}')
s,b=owner('/api/ba/organization/get-full-organization?organizationSlug=missing-slug');check('missing full organization slug is not found',s==400 and b.get('code')=='ORGANIZATION_NOT_FOUND',f'status={s}')
s,b=member('/api/ba/sign-up/email','POST',{'name':'Member Smoke','email':member_email,'password':password});check('invitee signs up',s==200,f'status={s}')
s,b=member('/api/ba/organization/list-user-invitations');check('unverified invitee list matches upstream verification gate',s==403 and b.get('code')=='EMAIL_VERIFICATION_REQUIRED_FOR_INVITATION',f'status={s}')
s,b=member('/api/ba/organization/accept-invitation','POST',{'invitationId':invite_id});check('invitee accepts invitation',s==200 and b.get('invitation',{}).get('status')=='accepted' and b.get('member',{}).get('organizationId')==org_id,f'status={s}')
s,b=member('/api/ba/organization/get-full-organization');check('accepted invitation activates organization',s==200 and b.get('id')==org_id,f'status={s}')
s,b=owner('/api/ba/organization/list-members');check('organization lists owner and accepted member',s==200 and b.get('total')==2,f'status={s}')
member_row=next((m for m in b.get('members',[]) if m.get('user',{}).get('email')==member_email),{}) if s==200 else {}
owner_row=next((m for m in b.get('members',[]) if m.get('user',{}).get('email')==owner_email),{}) if s==200 else {}
s,b=owner('/api/ba/organization/list-members?filterField=role&filterOperator=in&filterValue=owner&filterValue=member');check('duplicate filter values become upstream array filter',s==200 and b.get('total')==2,f'status={s}')
s,b=owner('/api/ba/organization/update-member-role','POST',{'organizationId':org_id,'memberId':member_row.get('id'),'role':'bogus'});check('invalid member role rejected with upstream detail',s==400 and b.get('code')=='ROLE_NOT_FOUND' and b.get('message')=='ROLE_NOT_FOUND: bogus',f'status={s}')
s,b=owner('/api/ba/organization/update-member-role','POST',{'organizationId':org_id,'memberId':owner_row.get('id'),'role':'member'});check('sole owner self-demotion rejected',s==400 and b.get('code')=='YOU_CANNOT_LEAVE_THE_ORGANIZATION_WITHOUT_AN_OWNER',f'status={s}')
s,b=member('/api/ba/organization/get-active-member');check('active member lookup succeeds',s==200 and b.get('id')==member_row.get('id'),f'status={s}')
s,b=member('/api/ba/organization/get-active-member-role');check('active member role lookup succeeds',s==200 and b.get('role')=='member',f'status={s}')
s,b=member('/api/ba/organization/list-invitations');check('ordinary member can list organization invitations',s==200 and any(i.get('id')==invite_id for i in b),f'status={s}')
s,b=member('/api/ba/organization/list-invitations?organizationSlug=not-the-org');check('list invitations ignores unknown slug like upstream schema',s==200 and any(i.get('id')==invite_id for i in b),f'status={s}')
s,b=owner('/api/ba/organization/update-member-role','POST',{'organizationId':org_id,'memberId':member_row.get('id'),'role':'admin'});check('owner updates member role',s==200 and b.get('role')=='admin',f'status={s}')
s,b=member('/api/ba/organization/get-active-member-role');check('updated member role visible',s==200 and b.get('role')=='admin',f'status={s}')
s,b=member('/api/ba/organization/remove-member','POST',{'organizationId':org_id,'memberIdOrEmail':owner_email});check('admin cannot remove owner',s==400 and b.get('code')=='YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER',f'status={s}')
s,b=owner('/api/ba/organization/remove-member','POST',{'organizationId':org_id,'memberIdOrEmail':owner_email});check('sole owner cannot remove self',s==400 and b.get('code')=='YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER',f'status={s}')
s,b=owner('/api/ba/organization/remove-member','POST',{'organizationId':org_id,'memberIdOrEmail':member_email});check('owner removes member by email',s==200 and b.get('member',{}).get('id')==member_row.get('id'),f'status={s}')
s,b=member('/api/ba/organization/get-full-organization');check('removed member loses organization access',s==403,f'status={s}')

s,b=owner('/api/ba/organization/invite-member','POST',{'organizationId':org_id,'email':reject_email,'role':'member'});reject_id=b.get('id','') if s==200 else '';check('owner creates rejectable invitation',s==200 and bool(reject_id),f'status={s}')
s,b=rejecter('/api/ba/sign-up/email','POST',{'name':'Reject Smoke','email':reject_email,'password':password});check('rejecting invitee signs up',s==200,f'status={s}')
s,b=rejecter('/api/ba/organization/reject-invitation','POST',{'invitationId':reject_id});check('invitee rejects invitation',s==200 and b.get('invitation',{}).get('status')=='rejected',f'status={s}')
s,b=rejecter('/api/ba/organization/list-user-invitations');check('rejected invitee list remains upstream verification gated',s==403 and b.get('code')=='EMAIL_VERIFICATION_REQUIRED_FOR_INVITATION',f'status={s}')
s,b=owner('/api/ba/organization/invite-member','POST',{'organizationId':org_id,'email':f'org-cancel-{stamp}@example.com','role':'member'});cancel_id=b.get('id','') if s==200 else ''
s,b=owner('/api/ba/organization/cancel-invitation','POST',{'invitationId':cancel_id});check('owner cancels pending invitation',s==200 and b.get('status')=='canceled',f'status={s}')
out={'pass':all(x['pass'] for x in checks),'checks':checks};print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
