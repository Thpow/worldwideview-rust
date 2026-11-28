#!/usr/bin/env python3
"""Viewport-matrix smoke validation for desktop, tablet, and mobile shells."""
import argparse,json,sys,time
from browser_smoke import Cdp

p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099/');p.add_argument('--cdp-port',type=int,default=29229);a=p.parse_args()
host=a.url.split('//',1)[-1].split('/',1)[0]
cdp=Cdp(a.cdp_port,host)
viewports=[
 ('phone',390,844,2,True),
 ('small-phone',360,740,2,True),
 ('tablet',834,1194,2,True),
 ('desktop',1280,800,1,False),
]
results=[]
try:
 for name,width,height,scale,mobile in viewports:
  cdp.cmd('Emulation.setDeviceMetricsOverride',{'width':width,'height':height,'deviceScaleFactor':scale,'mobile':mobile})
  cdp.navigate(a.url)
  deadline=time.time()+30;ready=False
  while time.time()<deadline:
   ready=bool(cdp.eval("Boolean(window.WwvWasmBridge && window.WwvCesiumBridge?.getViewer?.())"))
   if ready:break
   time.sleep(.5)
  if not ready:
   results.append({'viewport':name,'pass':False,'checks':[{'name':'application ready','pass':False}]});continue
  result=cdp.eval(r'''
(async()=>{const sleep=ms=>new Promise(r=>setTimeout(r,ms));const q=s=>document.querySelector(s);const checks=[];const check=(n,p,d='')=>checks.push({name:n,pass:Boolean(p),detail:d});
for(let i=0;i<40&&!q('#bootOverlay')?.classList.contains('boot-overlay--hidden');i++)await sleep(250);await sleep(400);
const mobileLayout=innerWidth<=768;
const visible=s=>{const e=q(s);return e&&getComputedStyle(e).display!=='none'};
check('boot overlay dismissed',q('#bootOverlay')?.classList.contains('boot-overlay--hidden'));
check('entity count rendered',Number(q('#entityCount')?.textContent.replace(/\D/g,'')||0)>0,q('#entityCount')?.textContent);
check('HUD mode matches viewport',mobileLayout?visible('.mobile-camera-stats')&&!visible('.camera-stats'):visible('.camera-stats')&&!visible('.mobile-camera-stats'),`${innerWidth}/${getComputedStyle(q('.mobile-camera-stats')).display}/${getComputedStyle(q('.camera-stats')).display}`);
check('mobile navigation visibility matches viewport',mobileLayout?visible('.mobile-hud-bar'):!visible('.mobile-hud-bar'),getComputedStyle(q('.mobile-hud-bar')).display);
check('search visibility matches upstream shell',visible('.search-bar'),getComputedStyle(q('.search-bar')).display);
check('timeline fits viewport',q('.timeline').getBoundingClientRect().width<=innerWidth+1,`${q('.timeline').getBoundingClientRect().width}/${innerWidth}`);
const resizeVisible=visible('#leftPanelResizeHandle');check('resize handles desktop-only',mobileLayout?!resizeVisible:resizeVisible,String(resizeVisible));
if(mobileLayout){const closed=q('#leftPanel').classList.contains('sidebar-closed');check('mobile sidebars start closed',closed);q('#leftPanelToggle').click();await sleep(250);check('mobile left pull tab opens sidebar',!q('#leftPanel').classList.contains('sidebar-closed'));q('#rightPanelToggle').click();await sleep(250);check('mobile right pull tab opens config',!q('#configPanel').classList.contains('sidebar-closed'));check('mobile panels are mutually exclusive',q('#leftPanel').classList.contains('sidebar-closed'));}else{check('desktop sidebars default open',!q('#leftPanel').classList.contains('sidebar-closed')&&!q('#configPanel').classList.contains('sidebar-closed'));}
const errors=window.__WWV_ERRORS__||[];check('no page errors',errors.length===0,errors.join('|')||'none');
return{pass:checks.every(c=>c.pass),checks,viewport:`${innerWidth}x${innerHeight}`}})()
''')
  result['viewportName']=name;results.append(result)
finally:
 cdp.cmd('Emulation.clearDeviceMetricsOverride');cdp.close()
print(json.dumps({'pass':all(r.get('pass') for r in results),'results':results},indent=2))
sys.exit(0 if all(r.get('pass') for r in results) else 1)
