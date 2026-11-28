#!/usr/bin/env python3
"""Mobile-viewport smoke validation for the Rust/WASM browser shell."""
import argparse,json,sys,time
from browser_smoke import Cdp

p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099/');p.add_argument('--cdp-port',type=int,default=29229);a=p.parse_args()
host=a.url.split('//',1)[-1].split('/',1)[0]
cdp=Cdp(a.cdp_port,host)
cdp.cmd('Emulation.setDeviceMetricsOverride',{'width':390,'height':844,'deviceScaleFactor':2,'mobile':True})
cdp.navigate(a.url)
deadline=time.time()+35;ready=False
while time.time()<deadline:
 ready=bool(cdp.eval("Boolean(window.WwvWasmBridge && window.WwvCesiumBridge?.getViewer?.())"))
 if ready:break
 time.sleep(.5)
if not ready:raise RuntimeError('application did not become ready')
result=cdp.eval(r'''
(async()=>{const sleep=ms=>new Promise(r=>setTimeout(r,ms));const q=s=>document.querySelector(s);const checks=[];const check=(n,p,d='')=>checks.push({name:n,pass:Boolean(p),detail:d});
for(let i=0;i<40&&!q('#bootOverlay')?.classList.contains('boot-overlay--hidden');i++)await sleep(250);await sleep(500);
const mobile=q('.mobile-camera-stats'),desktop=q('.camera-stats');const visibleMobile=getComputedStyle(mobile).display!=='none',visibleDesktop=getComputedStyle(desktop).display!=='none';
check('mobile HUD replaces desktop HUD',visibleMobile&&!visibleDesktop,`${getComputedStyle(mobile).display}/${getComputedStyle(desktop).display}`);
check('mobile HUD starts collapsed',mobile.classList.contains('mobile-camera-stats--collapsed'),mobile.className);
mobile.click();await sleep(100);const expanded=!mobile.classList.contains('mobile-camera-stats--collapsed');
mobile.click();await sleep(100);const collapsed=mobile.classList.contains('mobile-camera-stats--collapsed');
check('mobile HUD tap toggles expansion',expanded&&collapsed,`${expanded}/${collapsed}`);
check('compact timeline fits viewport',q('.timeline').getBoundingClientRect().width<=innerWidth-10,`${q('.timeline').getBoundingClientRect().width}/${innerWidth}`);
check('mobile compact search remains visible',getComputedStyle(q('.search-bar')).display!=='none',getComputedStyle(q('.search-bar')).display);
check('region presets hidden on mobile',!q('.region-presets')||getComputedStyle(q('.region-presets')).display==='none');
check('boot overlay dismissed',q('#bootOverlay').classList.contains('boot-overlay--hidden'),q('#bootOverlay').className);
check('entity count rendered',Number(q('#entityCount')?.textContent.replace(/\D/g,'')||0)>0,q('#entityCount')?.textContent);
const errors=window.__WWV_ERRORS__||[];check('no page errors',errors.length===0,errors.join('|')||'none');
return{pass:checks.every(c=>c.pass),checks,viewport:`${innerWidth}x${innerHeight}`}})()
''')
cdp.cmd('Emulation.clearDeviceMetricsOverride');cdp.close()
print(json.dumps(result,indent=2));sys.exit(0 if result and result.get('pass') else 1)
