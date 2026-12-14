const $=selector=>document.querySelector(selector)
const esc=value=>String(value??'').replace(/[&<>"]/g,ch=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[ch]))
const pct=value=>`${Number(value||0).toFixed(1)}%`
const age=ms=>ms==null?'never':ms<60e3?`${Math.round(ms/1000)}s`:ms<3600e3?`${Math.round(ms/60e3)}m`:ms<86400e3?`${Math.round(ms/3600e3)}h`:`${Math.round(ms/86400e3)}d`
function metric(label,value,cls=''){return `<article class="metric ${cls}"><small>${label}</small><b>${value}</b></article>`}
function bar(row,key){return `<div class="barrow"><label title="${esc(row[key])}">${esc(row[key])}</label><div class="bar"><i style="width:${Math.max(0,Math.min(100,row.freshnessPct||0))}%"></i></div><em>${pct(row.freshnessPct)}</em></div>`}
async function load(){
 const response=await fetch('/api/health/ingest-slo',{cache:'no-store'})
 if(!response.ok)throw new Error(`SLO request failed: ${response.status}`)
 const data=await response.json()
 const t=data.totals||{}
 $('#metrics').innerHTML=[
  metric('active sources',t.total??0),
  metric('availability',pct(t.availabilityPct),(t.availabilityPct??100)>=95?'good':(t.availabilityPct??0)>=80?'warn':'bad'),
  metric('freshness',pct(t.freshnessPct),(t.freshnessPct??100)>=95?'good':(t.freshnessPct??0)>=80?'warn':'bad'),
  metric('current errors',t.error??0,(t.error??0)?'bad':'good')
 ].join('')
 const rankGroup=(a,b)=>((a.error??0)-(b.error??0))||(a.freshnessPct??100)-(b.freshnessPct??100)||(b.total??0)-(a.total??0)
 const groups=(rows,key,limit)=>[...(rows||[])].sort(rankGroup).slice(0,limit).map(row=>bar(row,key)).join('')
 const categoryRows=groups(data.byCategory,'category',12)
 const familyRows=groups(data.byFamily,'family',12)
 $('#categories').innerHTML=(categoryRows||familyRows)?`<h3>category freshness</h3>${categoryRows}<h3>source-family freshness</h3>${familyRows}`:'<p class="muted">No active categories reported.</p>'
 $('#errors').innerHTML=(data.byErrorKind||[]).map(row=>`<div class="err"><b>${esc(row.kind)} × ${row.count}</b><small>${esc((row.examples||[]).slice(0,5).join(' · '))}</small></div>`).join('')||'<p class="muted">No current machine-classified errors.</p>'
 $('#omitted').textContent=data.omittedSources?`${data.omittedSources} additional healthy sources hidden`:'worst first'
 $('#sources').innerHTML=(data.sources||[]).slice(0,80).map(row=>`<tr><td><span class="pill ${esc(row.status)}">${esc(row.status)}</span></td><td><b>${esc(row.name||row.id)}</b><br><span class="muted">${esc(row.id)}</span></td><td>${esc(row.category)}</td><td>${age(row.ageMs)}</td><td>${row.failureCount||0}</td><td><span class="muted">${esc(row.errorKind||'')}</span><br>${esc((row.lastError||'').slice(0,130))}</td></tr>`).join('')
 $('#updated').textContent=`live · ${new Date(data.generatedAt||Date.now()).toLocaleTimeString()}`
}
async function tick(){try{await load()}catch(error){$('#updated').textContent=error.message}}
tick()
setInterval(tick,10000)
