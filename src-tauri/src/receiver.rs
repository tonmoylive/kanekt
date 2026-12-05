/// Receiver web page served to ANY device on the same WiFi.
/// No app needed on the other side — just a browser. PIN is taken from the
/// URL (?pin=123456) or typed into the form; it is sent on every request.
/// Light mode only, styled after the approved mobile mockup (v1.0.3).
/// v1.0.10: "Download all (N)" when more than one file is shared
/// (server-side ZIP), and one batch id per Upload click so the PC
/// approves a multi-file upload with a single tap.
pub const RECEIVER_HTML: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Kanekt — Receive files</title><style>
@font-face{font-family:'Inter';font-style:normal;font-weight:400;font-display:swap;src:url(/fonts/Inter-Regular.woff2) format('woff2')}
@font-face{font-family:'Inter';font-style:normal;font-weight:500;font-display:swap;src:url(/fonts/Inter-Medium.woff2) format('woff2')}
@font-face{font-family:'Inter';font-style:normal;font-weight:600;font-display:swap;src:url(/fonts/Inter-SemiBold.woff2) format('woff2')}
@font-face{font-family:'Inter';font-style:normal;font-weight:700;font-display:swap;src:url(/fonts/Inter-Bold.woff2) format('woff2')}
*{box-sizing:border-box}
body{font-family:'Inter',system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;background:#fff;color:#1b1b1b;margin:0;padding:20px;min-height:100vh;min-height:100dvh;display:flex;flex-direction:column}
.page{max-width:480px;width:100%;margin:0 auto;flex:1;display:flex;flex-direction:column}
header{display:flex;align-items:center;gap:10px;margin-bottom:16px}
.logo{width:32px;height:32px;border-radius:8px;display:block}
header strong{font-size:17px}
.pinrow{color:#6b7280;font-size:13px;margin-bottom:16px}
.pinrow b{color:#1b1b1b;letter-spacing:.12em;font-size:15px;margin-left:8px}
/* Cards (v1.0.8): same language as the desktop redesign. */
.card{background:#f8fafc;border:1px solid #e5e7eb;border-radius:12px;padding:12px;margin-bottom:12px}
.card-head{display:flex;align-items:center;gap:8px;margin-bottom:4px}
.card-title{font-size:13px;font-weight:600}
.chip-icon{width:28px;height:28px;flex:none;border-radius:8px;background:#dbeafe;color:#1d4ed8;display:flex;align-items:center;justify-content:center}
.chip-icon svg{width:15px;height:15px}
.chip-icon.green{background:#dcfce7;color:#16a34a}
.gdot{width:9px;height:9px;border-radius:50%;background:#22c55e}
.pill{margin-left:auto;flex:none;font-size:11px;font-weight:700;line-height:1;padding:5px 9px;border-radius:999px;white-space:nowrap}
.pill.blue{background:#1d4ed8;color:#fff}
.pill.green{background:#dcfce7;color:#16a34a}
.avatar{width:36px;height:36px;flex:none;border-radius:50%;background:#dbeafe;color:#1d4ed8;display:flex;align-items:center;justify-content:center;font-size:12px;font-weight:700}
.devrow{display:flex;gap:10px;align-items:center;padding:8px 2px 4px}
.devname{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px}
.devname b{font-size:14px}
.devsub{color:#6b7280;font-size:12px}
.type-chip{width:36px;height:36px;flex:none;border-radius:8px;background:#f3f4f6;color:#4b5563;display:flex;align-items:center;justify-content:center;font-size:11px;font-weight:700}
.type-chip.pdf{background:#dbeafe;color:#1d4ed8}
.type-chip.jpg{background:#dcfce7;color:#16a34a}
.type-chip.mp4{background:#ede9fe;color:#7c3aed}
.type-chip.zip{background:#fef3c7;color:#b45309}
.file{display:flex;align-items:center;gap:10px;padding:10px 2px}
.card .file + .file{border-top:1px solid #e5e7eb}
.file .nm{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px}
.file .nm-t{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:600;font-size:13px}
.file .sub{color:#6b7280;font-size:12px}
.file button{background:#1d4ed8;border:0;color:#fff;border-radius:6px;padding:8px 14px;font-size:12px;font-weight:600;cursor:pointer}
a.dl{background:#1d4ed8;color:#fff;border-radius:6px;padding:8px 14px;font-size:12px;font-weight:600;text-decoration:none;white-space:nowrap}
a.dl-all{background:#1d4ed8;color:#fff;border-radius:6px;padding:6px 10px;font-size:12px;font-weight:600;text-decoration:none;white-space:nowrap;flex:none}
.empty-box{border:1.5px dashed #d1d5db;border-radius:8px;padding:18px 12px;text-align:center;color:#6b7280;font-size:13px;margin-top:8px}
.empty-box p{margin:0}
.drop{display:flex;flex-direction:column;align-items:center;justify-content:center;width:100%;min-height:92px;border:1.5px dashed #c3cbd6;border-radius:8px;padding:18px 12px;text-align:center;background:#fafafa;cursor:pointer;margin-top:8px}
.drop svg{width:26px;height:26px;color:#1d4ed8}
.drop b{margin-top:8px;font-size:14px}
input[type=file]{display:none}
.prog{height:8px;background:#e5e7eb;border-radius:4px;overflow:hidden;margin:12px 0 4px;display:none}
.prog i{display:block;height:100%;width:0;background:#1d4ed8}
.upstat{color:#6b7280;font-size:12px}
#cancelReq{margin-top:8px;background:#fff;border:1px solid #d1d5db;color:#374151;border-radius:6px;padding:8px 14px;font-size:13px;font-weight:600;cursor:pointer}
button.big{width:100%;background:#1d4ed8;border:0;color:#fff;border-radius:6px;padding:12px;font-size:14px;font-weight:600;cursor:pointer;margin-top:12px}
#pinBox{border:1px solid #e5e7eb;border-radius:8px;padding:14px;margin-bottom:8px}
#pinBox input{font-size:16px;padding:10px;border:1px solid #d1d5db;border-radius:6px;width:160px}
#pinBox button{background:#1d4ed8;border:0;color:#fff;border-radius:6px;padding:10px 16px;font-size:14px;font-weight:600;cursor:pointer}
.ok{color:#16a34a} .err{color:#dc2626}
footer{background:#fff;color:#6b7280;font-size:12px;text-align:center;padding:16px 0;border-top:1px solid #eee;margin-top:auto}
.toast{position:fixed;right:14px;bottom:52px;background:#111827;color:#fff;font-size:13px;padding:10px 14px;border-radius:8px;display:none;align-items:center;gap:8px;box-shadow:0 8px 20px rgba(0,0,0,.28)}
.toast .ck{width:18px;height:18px;border-radius:50%;background:#22c55e;color:#fff;display:flex;align-items:center;justify-content:center;font-size:11px;font-weight:700}
</style></head><body><div class="page">
<header><img class="logo" src="/icon.png" alt="Kanekt icon"><strong>Kanekt</strong></header>
<div class="card" id="devCard" style="display:none">
<div class="card-head"><span class="chip-icon green"><span class="gdot"></span></span><span class="card-title">Connected to</span></div>
<div class="devrow"><span class="avatar">PC</span><span class="devname"><b id="devName"></b><span class="devsub" id="devSub"></span></span><span class="pill green">Connected</span></div>
</div>
<div class="pinrow">PIN <b id="pinShow">······</b></div>
<div id="pinBox"><input id="pin" inputmode="numeric" placeholder="6-digit PIN">
<button onclick="savePin()">Connect</button> <span id="pinMsg"></span></div>
<div class="card">
<div class="card-head"><span class="chip-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M19 12l-7 7-7-7"/></svg></span><span class="card-title">Files to download</span><span class="pill blue" id="fileCount" style="display:none"></span><a class="dl-all" id="dlAll" style="display:none"></a></div>
<div id="list"><div class="empty-box"><p>Enter the PIN to see shared files.</p></div></div>
</div>
<div class="card">
<div class="card-head"><span class="chip-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5M5 12l7-7 7 7"/></svg></span><span class="card-title">Send a file to this PC</span></div>
<label class="drop" for="up"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M12 16V4M7 9l5-5 5 5M4 20h16"/></svg><b>Choose files</b></label>
<input type="file" id="up" multiple>
<div id="sel"></div>
<div class="prog" id="prog"><i id="bar"></i></div>
<div class="upstat" id="upStat"></div>
<button id="cancelReq" style="display:none">Cancel request</button>
<button class="big" onclick="upload()">Upload</button>
</div>
<footer>Kanekt 1.1.0 - © MD ANIK BISWAS</footer>
</div>
<div class="toast" id="toast"><span class="ck">✓</span><span id="toastTxt"></span></div>
<script>
const q=new URLSearchParams(location.search); let pin=q.get('pin')||'';
let toastTimer=null; let pcName='';
// v1.1: the shared file list auto-refreshes. `connected` is true
// only after a successful file-list load; `listTimer` polls
// /api/files every 2s while connected, and `lastSig` (id+name+size
// per file) makes re-rendering a no-op when nothing changed.
let connected=false; let lastSig=''; let listTimer=null;
function showDevCard(){
  // v1.1: the "Connected to" card must appear on EVERY successful
  // connection. pcName arrives via /api/health asynchronously and
  // may land AFTER /api/files, so use the 'This PC' fallback until
  // the real name arrives — never depend on which request wins.
  document.getElementById('devName').textContent=pcName||'This PC';
  document.getElementById('devSub').textContent=location.hostname+' · Windows PC';
  document.getElementById('devCard').style.display='';
}
function toast(t){const el=document.getElementById('toast');document.getElementById('toastTxt').textContent=t;el.style.display='flex';clearTimeout(toastTimer);toastTimer=setTimeout(()=>{el.style.display='none';},2000);}
fetch('/api/health').then(r=>r.json()).then(h=>{if(h.device_name){pcName=h.device_name;if(connected){showDevCard();}}}).catch(()=>{});
if(pin){document.getElementById('pin').value=pin;document.getElementById('pinShow').textContent=pin;load();}
function savePin(){pin=document.getElementById('pin').value.trim();document.getElementById('pinShow').textContent=pin||'······';load();}
function typeLabel(name){const e=(name.split('.').pop()||'').toLowerCase();if(!e)return 'FILE';if(e==='jpeg')return 'JPG';return e.toUpperCase();}
function chipFor(name){const e=(name.split('.').pop()||'').toLowerCase();let cls='type-chip';if(e==='pdf')cls+=' pdf';else if(['jpg','jpeg','png','gif','webp','bmp'].includes(e))cls+=' jpg';else if(['mp4','mkv','mov','avi','webm'].includes(e))cls+=' mp4';else if(['zip','rar','7z','tar','gz'].includes(e))cls+=' zip';return '<span class="'+cls+'">'+esc(typeLabel(name))+'</span>';}
function sigOf(files){return files.map(f=>f.id+':'+f.name+':'+f.size).join('|');}
function renderFiles(files){
  // Re-render ONLY when the list actually changed — no flicker, no
  // scroll reset, and the upload card (#sel, progress bar, waiting /
  // cancel state) is never touched: only #list, #fileCount, #dlAll.
  const sig=sigOf(files);
  if(sig===lastSig)return;
  lastSig=sig;
  const el=document.getElementById('list');
  const fc=document.getElementById('fileCount');
  if(files.length){fc.textContent=files.length;fc.style.display='';}else{fc.style.display='none';}
  // Download all (v1.0.10): only when more than one file is shared.
  const dlAll=document.getElementById('dlAll');
  if(files.length>1){dlAll.textContent='Download all ('+files.length+')';dlAll.href='/api/download-all?pin='+encodeURIComponent(pin);dlAll.style.display='';}
  else{dlAll.style.display='none';}
  el.innerHTML=files.length?'':'<div class="empty-box"><p>No files shared yet.</p></div>';
  files.forEach(f=>{const d=document.createElement('div');d.className='file';
    d.innerHTML=chipFor(f.name)+'<span class="nm"><span class="nm-t">'+esc(f.name)+'</span><span class="sub">'+fmt(f.size)+' · '+typeLabel(f.name)+'</span></span>';
    const a=document.createElement('a');a.textContent='Download';a.className='dl';a.href='/download/'+f.id+'?pin='+encodeURIComponent(pin);d.appendChild(a);el.appendChild(d);});
}
async function refreshFiles(){
  if(!connected)return;
  let r; try{r=await fetch('/api/files?pin='+encodeURIComponent(pin));}catch(e){return;}
  if(!r.ok){connected=false;if(listTimer){clearInterval(listTimer);listTimer=null;}
    document.getElementById('pinBox').style.display='';document.getElementById('pinMsg').textContent='Wrong PIN or server busy.';document.getElementById('pinMsg').className='err';return;}
  renderFiles(await r.json());
}
async function load(){
  const r=await fetch('/api/files?pin='+encodeURIComponent(pin));
  if(!r.ok){connected=false;if(listTimer){clearInterval(listTimer);listTimer=null;}
    document.getElementById('pinBox').style.display='';document.getElementById('pinMsg').textContent='Wrong PIN or server busy.';document.getElementById('pinMsg').className='err';return;}
  document.getElementById('pinBox').style.display='none';document.getElementById('pinMsg').textContent='';
  showDevCard();
  connected=true;
  renderFiles(await r.json());
  if(!listTimer){listTimer=setInterval(refreshFiles,2000);}
}
document.getElementById('up').addEventListener('change',e=>{
  const files=e.target.files; const sel=document.getElementById('sel');
  sel.innerHTML='';
  for(const f of files){const d=document.createElement('div');d.className='file';d.innerHTML=chipFor(f.name)+'<span class="nm"><span class="nm-t">'+esc(f.name)+'</span><span class="sub">'+fmt(f.size)+' · '+typeLabel(f.name)+'</span></span>';sel.appendChild(d);}
});
function batchId(){return (window.crypto&&crypto.randomUUID)?crypto.randomUUID():'b-'+Date.now()+'-'+Math.random().toString(36).slice(2);}
function uploadOne(file,bid,rid){
  // One file per request (v1.0.6): each request carries
  // X-Kanekt-File-Size so the PC can show a real progress bar with %,
  // X-Kanekt-Batch-Id (v1.0.10, one id per Upload click) and
  // X-Kanekt-Request-Id (v1.0.11, the approved send request). This is
  // only ever called AFTER the PC approved the request — no bytes are
  // sent before approval.
  return new Promise((resolve)=>{
    const fd=new FormData(); fd.append('file',file);
    const prog=document.getElementById('prog'),bar=document.getElementById('bar'),stat=document.getElementById('upStat');
    prog.style.display='block';bar.style.width='0%';stat.textContent='Uploading '+file.name+'… 0%';
    const x=new XMLHttpRequest();
    x.open('POST','/upload?pin='+encodeURIComponent(pin));
    x.setRequestHeader('X-Kanekt-File-Size',String(file.size));
    x.setRequestHeader('X-Kanekt-Batch-Id',bid);
    x.setRequestHeader('X-Kanekt-Request-Id',rid);
    x.upload.onprogress=e=>{if(e.lengthComputable){const p=Math.round(e.loaded/e.total*100);bar.style.width=p+'%';stat.textContent='Uploading '+file.name+'… '+p+'%';}};
    x.onload=()=>{
      if(!(x.status>=200&&x.status<300)){stat.textContent='Upload failed ('+x.status+')';resolve('failed');return;}
      bar.style.width='100%';
      stat.textContent='Uploaded';toast('Upload complete');resolve('done');
    };
    x.onerror=()=>{stat.textContent='Upload failed.';resolve('failed');};
    x.send(fd);
  });
}
async function upload(){
  const inp=document.getElementById('up'); if(!inp.files.length){return;}
  const bid=batchId();
  const files=[...inp.files];
  const stat=document.getElementById('upStat');
  const cancelBtn=document.getElementById('cancelReq');
  // 1. Metadata first (v1.0.11): send ONLY names + sizes and wait.
  // No file bytes leave the phone until the PC user approves.
  stat.textContent='Asking the PC for permission…';
  let reqId='';
  try{
    const r=await fetch('/api/send-request?pin='+encodeURIComponent(pin),{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({files:files.map(f=>({name:f.name,size:f.size})),batch_id:bid})});
    if(!r.ok){stat.textContent='Request failed ('+r.status+')';return;}
    const j=await r.json(); reqId=j.request_id||'';
    if(!reqId){stat.textContent='Request failed.';return;}
  }catch(e){stat.textContent='Request failed.';return;}
  // 2. Wait for the PC user's decision, with a Cancel button.
  stat.textContent='Waiting for approval on the PC…';
  cancelBtn.style.display='';
  const decision=await new Promise((resolve)=>{
    const poll=setInterval(async()=>{
      try{
        const r=await fetch('/api/send-request-status?id='+encodeURIComponent(reqId));
        const s=await r.json();
        if(s.status==='approved'||s.status==='rejected'||s.status==='cancelled'){clearInterval(poll);resolve(s);}
      }catch(e){}
    },2000);
    cancelBtn.onclick=async()=>{
      clearInterval(poll);
      try{await fetch('/api/send-request-cancel?id='+encodeURIComponent(reqId),{method:'POST'});}catch(e){}
      resolve({status:'cancelled',files:[]});
    };
  });
  cancelBtn.style.display='none';
  if(decision.status!=='approved'){stat.textContent=decision.status==='cancelled'?'Request cancelled.':'Rejected by PC';return;}
  // 3. Upload only the approved files, one by one.
  const approved=new Set((decision.files||[]).filter(f=>f.status==='approved').map(f=>f.name));
  for(const f of files){if(approved.has(f.name)){await uploadOne(f,bid,reqId);}}
  inp.value='';
}
function esc(s){return s.replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
function fmt(n){if(n>1073741824)return (n/1073741824).toFixed(2)+' GB';if(n>1048576)return (n/1048576).toFixed(1)+' MB';if(n>1024)return (n/1024).toFixed(1)+' KB';return n+' B';}
</script></body></html>"#;

