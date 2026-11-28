#!/usr/bin/env python3
"""Light concurrent load smoke for core read-only server endpoints."""
import argparse,concurrent.futures,json,statistics,sys,time,urllib.request
p=argparse.ArgumentParser();p.add_argument('--url',default='http://127.0.0.1:18099');p.add_argument('--requests',type=int,default=80);p.add_argument('--workers',type=int,default=12);a=p.parse_args()
endpoints=['/api/health','/api/layers','/api/entities/summary','/api/public-config.js']
jobs=[(a.url+endpoints[i%len(endpoints)]) for i in range(a.requests)]
def one(url):
 t=time.perf_counter()
 try:
  with urllib.request.urlopen(url,timeout=10) as r:r.read();return time.perf_counter()-t,r.status,None
 except Exception as e:return time.perf_counter()-t,0,str(e)
start=time.perf_counter()
with concurrent.futures.ThreadPoolExecutor(max_workers=a.workers) as ex:rows=list(ex.map(one,jobs))
wall=time.perf_counter()-start;errs=[e for _,s,e in rows if e or s!=200];times=sorted(x[0] for x in rows)
out={'pass':not errs,'requests':len(rows),'failures':len(errs),'wallSeconds':round(wall,3),'requestsPerSecond':round(len(rows)/wall,2),'p50Ms':round(statistics.median(times)*1000,1),'p95Ms':round(times[int(len(times)*.95)-1]*1000,1),'maxMs':round(max(times)*1000,1),'errors':errs[:3]}
print(json.dumps(out,indent=2));sys.exit(0 if out['pass'] else 1)
