"""Builds the three-pane showcase console as one self-contained HTML file.

Everything shown is read from a finished run: the store (through the
read-only verifier), the sleep, baseline, kernel and decoy reports, and the
sealed verdict. The page replays the ledger in order; it computes nothing
that is not already on disk.

  python3 scripts/console.py --out console.html --bundle NAME=store:data:run[:decoy_report] [--bundle ...]
"""
import argparse
import glob
import html
import json
import os
import subprocess


def j(path):
    return json.load(open(path)) if os.path.exists(path) else None


def gather(name, store, data, run, bin_dir):
    v = lambda *a: json.loads(subprocess.check_output([os.path.join(bin_dir, "autosense-verify"), *a]))
    ledger = v("ledger", "--store", store)["entries"]
    seal = v("verify-seal", "--store", store, "--dataset", name, "--atoms", os.path.join(data, "atoms.jsonl"))
    events, shots, cum = [], 0, {}
    for e in ledger:
        p, kind = e["payload"], e["kind"]
        if kind == "eval_certify_shot":
            shots += 1
        ev = {"seq": e["seq"], "kind": kind, "subject": e["subject"], "shots": shots, "hash": e["hash"][:12]}
        if kind == "eval_certify_result" and "result" in p:
            r = p["result"]
            track = r.get("track", "")
            ev.update(verdict=r["verdict"], track=track, on=[a.split(" ")[0] for a in r["admitted_on"]], gain=r["outcome"]["gain"]["lower"] if "gain" in r["outcome"] else None,
                      id_gain=r["identity"]["gain"]["lower"] if "gain" in r.get("identity", {}) else None, reason=r["reason"][:140])
        elif kind == "design_screen" and isinstance(p.get("result"), dict) and "status" in p["result"]:
            ev.update(status=p["result"]["status"])
        elif e["subject"] == "panel-frozen":
            ev.update(panel=p["counts"], bits=p["sufficiency_after"]["certified_bits"], entropy=p["sufficiency_after"]["eval_entropy_bits"], id_bits=p["sufficiency_after"]["identity_bits"]["mean"])
        elif e["subject"] == "sealed-verdict":
            ev.update(root=p["merkle_root"])
        events.append(ev)
    # Per panel: [kernel-only fraction at the gate, kernel-first routed fraction at the gate or None, share examined there or None].
    kernels = {os.path.basename(f)[7:-5]: [k["kernel_fraction_at_gate"], k.get("routed_fraction_at_gate"), k.get("routed_scanned_at_gate")] for f in sorted(glob.glob(os.path.join(run, "kernel_*.json"))) for k in [j(f)["kernel"]]}
    sleeps = {}
    for f in sorted(glob.glob(os.path.join(run, "sleep_*.json"))):
        r = j(f)
        if "certification" in r:
            sleeps[os.path.basename(f)[6:-5]] = {"before": r["sufficiency_before"]["certified_bits"], "after": r["sufficiency_after"]["certified_bits"], "entropy": r["sufficiency_after"]["eval_entropy_bits"],
                                                 "steps": [{"name": c["name"], "verdict": c["verdict"], "on": [a.split(" ")[0] for a in c["admitted_on"]],
                                                            "outcome_lower": c["outcome"]["gain"]["lower"], "identity_lower": c["identity"]["gain"]["lower"]} for c in r["certification"]]}
    base = j(os.path.join(run, "baseline_report.json"))
    sealed = j(os.path.join(run, "sealed", "sealed_verdict.json"))
    return {"name": name, "counts": v("counts", "--store", store)["counts"], "seal": {"manifest": seal["manifest_sha256"], "consumed": seal["sealed_consumed"],
            "splits": {k: [s["n_atoms"], s["n_groups"], s["ids_sha256"][:12]] for k, s in seal["splits"].items()}}, "events": events, "kernels": kernels, "sleeps": sleeps,
            "baseline": None if base is None else {k: base.get(k) for k in ("verdict", "status", "deficit_bits", "joint", "refusal") if k in base}, "sealed": sealed,
            "decoy": j(os.path.join(run, "decoy_report.json"))}


PAGE = r"""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>AutoSense console</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{--plane:#f9f9f9;--surface:#fff;--ink:#191919;--ink2:#666;--line:#e4e4e4;--s1:#257de0;--good:#0aac23;--crit:#dc3c3d;--warn:#fbb315}
@media(prefers-color-scheme:dark){:root{--plane:#0b0b0b;--surface:#191919;--ink:#efefef;--ink2:#9c9c9c;--line:#333;--s1:#338ced}}
*{box-sizing:border-box}body{margin:0;background:var(--plane);color:var(--ink);font:14px/1.45 system-ui,Segoe UI,sans-serif}
header{padding:10px 16px;display:flex;gap:16px;align-items:center;flex-wrap:wrap;border-bottom:1px solid var(--line);background:var(--surface)}
h1{font-size:16px;margin:0}h2{font-size:13px;margin:0 0 8px;text-transform:uppercase;letter-spacing:.04em;color:var(--ink2)}h3{font-size:13px;margin:14px 0 4px}
main{display:grid;grid-template-columns:1fr 1.15fr 1fr;gap:12px;padding:12px}@media(max-width:1100px){main{grid-template-columns:1fr}}
section{background:var(--surface);border:1px solid var(--line);border-radius:8px;padding:12px;min-width:0}
table{border-collapse:collapse;width:100%;font-size:12.5px}td,th{padding:3px 6px;text-align:left;border-bottom:1px solid var(--line);vertical-align:top}th{color:var(--ink2);font-weight:500}
td.n{text-align:right;font-variant-numeric:tabular-nums}code{font:12px ui-monospace,Consolas,monospace;word-break:break-all}
.tag{display:inline-block;padding:0 6px;border-radius:9px;border:1px solid currentColor;font-size:11.5px;white-space:nowrap}
.ok{color:var(--good)}.no{color:var(--crit)}.mid{color:var(--ink2)}
.meter{height:10px;background:var(--line);border-radius:5px;overflow:hidden}.meter>i{display:block;height:100%;background:var(--s1);border-radius:0 4px 4px 0}
.log{max-height:300px;overflow:auto;border:1px solid var(--line);border-radius:6px}.big{font-size:26px;font-weight:600;font-variant-numeric:tabular-nums}
.note{color:var(--ink2);font-size:12px}select,input,button{font:inherit;color:inherit;background:var(--surface);border:1px solid var(--line);border-radius:6px;padding:3px 8px}
svg text{fill:var(--ink2);font-size:11px}.tip{position:fixed;pointer-events:none;background:var(--ink);color:var(--surface);padding:4px 8px;border-radius:5px;font-size:12px;display:none;z-index:5}
.card{border:1px solid var(--line);border-radius:6px;padding:8px;margin-bottom:8px}
</style></head><body>
<header><h1>AutoSense console</h1><label>Run <select id="ds"></select></label>
<label>Ledger entry <input id="pos" type="range" min="0" value="0" style="width:260px"> <span id="posn"></span></label>
<button id="play">Replay</button><span class="note">Read-only replay of a finished run. Nothing here is computed in the page.</span></header>
<main><section id="left"></section><section id="mid"></section><section id="right"></section></main><div class="tip" id="tip"></div>
<script>
const DATA=__DATA__;const $=s=>document.querySelector(s);const f=(x,d=3)=>x==null?"n/a":Number(x).toFixed(d);
const esc=s=>String(s).replace(/[&<>]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;"}[c]));
const tag=(t,c)=>`<span class="tag ${c}">${c=="ok"?"✓ ":c=="no"?"✕ ":""}${esc(t)}</span>`;
const vclass=v=>/ADMITTED$/.test(v)&&!/NOT/.test(v)?"ok":/UNDERPOWERED|SELECTED/.test(v)?"mid":"no";
let cur=0,timer=null;
function tip(e,t){const el=$("#tip");el.innerHTML=t;el.style.display="block";el.style.left=e.clientX+12+"px";el.style.top=e.clientY+12+"px"}
function chart(pts,ymax,ref,refLabel,unit){ // one series, one axis; pts=[{x:label,y:value,t:tooltip}]
 const W=420,H=180,L=38,R=30,T=22,B=26,n=Math.max(pts.length-1,1);const X=i=>L+(W-L-R)*i/n,Y=v=>T+(H-T-B)*(1-v/ymax);
 let g="";for(let k=0;k<=4;k++){const v=ymax*k/4;g+=`<line x1="${L}" x2="${W-R}" y1="${Y(v)}" y2="${Y(v)}" stroke="var(--line)"/><text x="${L-5}" y="${Y(v)+4}" text-anchor="end">${v.toFixed(unit=="%"?0:1)}${unit=="%"?"%":""}</text>`}
 if(ref!=null)g+=`<line x1="${L}" x2="${W-R}" y1="${Y(ref)}" y2="${Y(ref)}" stroke="var(--ink2)" stroke-dasharray="4 3"/><text x="${L+4}" y="${Y(ref)-4}">${refLabel}</text>`;
 const d=pts.map((p,i)=>(i?"L":"M")+X(i)+" "+Y(p.y)).join(" ");
 g+=`<path d="${d}" fill="none" stroke="var(--s1)" stroke-width="2" stroke-linejoin="round"/>`;
 pts.forEach((p,i)=>{g+=`<circle cx="${X(i)}" cy="${Y(p.y)}" r="4.5" fill="var(--s1)" stroke="var(--surface)" stroke-width="2"/><circle cx="${X(i)}" cy="${Y(p.y)}" r="13" fill="transparent" onmousemove='tip(event,${JSON.stringify(p.t)})' onmouseout='$("#tip").style.display="none"'/><text x="${X(i)}" y="${H-8}" text-anchor="${i==pts.length-1&&i>0?"end":i==0?"start":"middle"}">${esc(p.x)}</text>`});
 if(pts.length)g+=`<text x="${X(pts.length-1)+6}" y="${Y(pts[pts.length-1].y)+16}" text-anchor="end" style="fill:var(--ink)">${f(pts[pts.length-1].y,unit=="%"?1:3)}${unit=="%"?"%":" bits"}</text>`;
 return `<svg viewBox="0 0 ${W} ${H}" width="100%" role="img">${g}</svg>`}
function bars(rows){ // one measure, one bar per panel; rows=[{x,y}] with y in percent
 const W=420,rowH=26,L=96,R=52;let g="";rows.forEach((r,i)=>{const w=(W-L-R)*r.y/100,y=6+i*rowH;
  g+=`<text x="${L-8}" y="${y+13}" text-anchor="end">${esc(r.x)}</text><rect x="${L}" y="${y}" width="${W-L-R}" height="16" fill="var(--line)" rx="4"/><path d="M${L} ${y}h${Math.max(w-4,0)}a4 4 0 0 1 4 4v8a4 4 0 0 1-4 4h-${Math.max(w-4,0)}z" fill="var(--s1)"><title>${esc(r.x)}: ${f(r.y,1)}% of the corpus</title></path><text x="${L+w+6}" y="${y+13}" style="fill:var(--ink)">${f(r.y,1)}%</text>`});
 return `<svg viewBox="0 0 ${W} ${rows.length*rowH+8}" width="100%" role="img">${g}</svg>`}
function render(){const D=DATA[$("#ds").value];const ev=D.events.slice(0,cur+1);const last=ev[ev.length-1]||{shots:0};
 $("#pos").max=D.events.length-1;$("#pos").value=cur;$("#posn").textContent=`${cur+1} of ${D.events.length}`;
 const results=ev.filter(e=>e.verdict),screens=ev.filter(e=>e.status);const sc={};screens.forEach(e=>sc[e.status]=(sc[e.status]||0)+1);
 const opened=ev.some(e=>/ealed/.test(e.kind)&&/pened/.test(e.kind));
 $("#left").innerHTML=`<h2>Measurement chain and ledger</h2>
 <div class="big">${last.shots} / 50</div><div class="note">Eval-Certify shots spent (each reserved before its test)</div><div class="meter"><i style="width:${last.shots*2}%"></i></div>
 <h3>Store (row counts now)</h3><table>${Object.entries(D.counts).map(([k,v])=>`<tr><td><code>${k}</code></td><td class="n">${v}</td></tr>`).join("")}</table>
 <h3>Split seals</h3><table><tr><th>split</th><th>atoms</th><th>groups</th><th>ids sha256</th></tr>${Object.entries(D.seal.splits).map(([k,s])=>`<tr><td>${k}</td><td class="n">${s[0]}</td><td class="n">${s[1]}</td><td><code>${s[2]}…</code></td></tr>`).join("")}</table>
 <div class="note">manifest <code>${D.seal.manifest.slice(0,16)}…</code> · sealed split ${opened?tag("opened once","mid"):tag("unopened","ok")}</div>
 <h3>Design-Select screen so far</h3><div>${Object.entries(sc).map(([k,v])=>tag(k+" "+v,vclass(k))).join(" ")||'<span class="note">none yet</span>'}</div>
 <h3>Certification results so far</h3><div class="log"><table><tr><th>#</th><th>candidate</th><th>verdict</th><th>anchors</th><th>outcome L</th></tr>${results.map(e=>`<tr><td class="n">${e.shots}</td><td><code>${esc(e.subject)}</code></td><td>${tag(e.verdict,vclass(e.verdict))}</td><td>${esc(e.on.join(", ")||"none")}</td><td class="n">${f(e.gain)}</td></tr>`).join("")}</table></div>
 <h3>Ledger tail</h3><div class="log"><table>${ev.slice(-8).reverse().map(e=>`<tr><td class="n">${e.seq}</td><td>${esc(e.kind)}</td><td><code>${esc(e.subject)}</code></td><td><code>${e.hash}</code></td></tr>`).join("")}</table></div>`;
 let mid=`<h2>Invention and kernel compression</h2>`;
 for(const [name,s] of Object.entries(D.sleeps)){const adm=s.steps.filter(x=>x.verdict=="ADMITTED");if(!s.steps.length)continue;
  if(!adm.some(x=>x.outcome_lower>=0.05)){mid+=`<div class="card"><h3>Run "${esc(name)}"</h3><div class="note">${adm.length} of ${s.steps.length} tested candidates admitted, all on identity only. Certified outcome bits after this run: <b>${f(s.after,4)}</b> of ${f(s.entropy,4)}.</div></div>`;continue}
  let c=0;const pts=[{x:"start",y:Math.max(0,s.before),t:"before this run: "+f(s.before)+" bits"}];
  adm.forEach((x,i)=>{c+=Math.max(0,x.outcome_lower);pts.push({x:"sense "+(i+1),y:Math.min(c,s.entropy),t:esc(x.name)+"<br>outcome lower bound +"+f(x.outcome_lower)+" bits<br>identity lower bound +"+f(x.identity_lower)+" bits<br>admitted on "+esc(x.on.join(", "))})});
  mid+=`<div class="card"><h3>Panel "${esc(name)}": certified outcome bits as senses are admitted</h3>${chart(pts,Math.ceil(s.entropy*4)/4+0.25,s.entropy,"H(Y) = "+f(s.entropy),"bits")}
  <div class="note">Points are running sums of each admitted sense's lower bound on its conditional gain. The panel's certified total after this run (entropy minus the upper bound of held-out log-loss): <b>${f(s.after,4)}</b> of ${f(s.entropy,4)} bits. ${s.steps.length-adm.length} tested candidates were not admitted.</div></div>`}
 const ks=Object.entries(D.kernels);if(ks.length){mid+=`<div class="card"><h3>Lodestar kernel size at recall ≥ 0.95</h3>${bars(ks.map(([k,v])=>({x:k,y:(v[1]==null?v[0]:v[1])*100})))}<div class="note">Share of the design corpus the kernel must keep for kernel-first search (kernel, then graph edges outward) to reach the recall gate on unseen queries; smaller is better. Where a panel has no routed figure, the kernel-only figure is drawn.</div>
  <table><tr><th>panel</th><th>kernel-first</th><th>examined</th><th>kernel only</th></tr>${ks.map(([k,v])=>`<tr><td>${esc(k)}</td><td>${v[1]==null?"not reached":f(v[1]*100,1)+"%"}</td><td>${v[2]==null?"":f(v[2]*100,1)+"%"}</td><td>${f(v[0]*100,1)}%</td></tr>`).join("")}</table></div>`}
 $("#mid").innerHTML=mid;
 let right=`<h2>Two-tier gate output</h2>`;
 if(D.baseline){const b=D.baseline;right+=`<div class="card"><h3>Frozen baseline panel</h3>${tag("REFUSED · "+(b.verdict||b.status||"INSUFFICIENT"),"no")}<div class="note">${b.joint?`certified ${f(b.joint.certified_bits)} of ${f(b.joint.eval_entropy_bits)} bits on Design-Select`:""}</div></div>`}
 if(D.sealed&&opened){right+=`<h3>Sealed-Final, opened once (${D.sealed.rows} rows)</h3><table><tr><th>arm</th><th>accuracy</th><th>ECE</th><th>bits</th><th>training gate</th></tr>${D.sealed.arms.map(a=>`<tr><td>${a.arm}</td><td class="n">${f(a.accuracy.mean)}</td><td class="n">${f(a.ece)}</td><td class="n">${a.sufficiency?f(a.sufficiency.certified_bits):"n/a"}</td><td>${a.arm=="arm1"?tag("no gate","mid"):a.served?tag(a.gate.regime||"UNLOCKED","ok"):tag(a.gate.code,"no")}</td></tr>`).join("")}</table>
  <div class="note">Merkle root <code>${D.sealed.merkle_root.slice(0,24)}…</code>. Accuracy of a refused arm is what its probe would score; it serves nothing.</div>`;
  for(const a of D.sealed.arms){const g=a.runtime_gate;if(!g||g.status!="evaluated")continue;const r=g.result;
   right+=`<div class="card"><h3>${a.arm}${g.judged_through_panel_of?" answers, judged through "+g.judged_through_panel_of+"'s panel":""}</h3>
   ${g.judged_through_panel_of?tag("guard passed "+r.served+" of "+r.rows+" answers, "+r.served_wrong+" of them wrong",r.served_wrong?"no":"mid"):r.served_wrong==0&&r.served>0?tag("SOLVED + VERIFIED · "+r.served+" served, 0 wrong","ok"):tag("served "+r.served+", wrong "+r.served_wrong,r.served_wrong?"no":"mid")}
   <table><tr><td>Tier 1 formal verifier refused</td><td class="n">${r.refused_by_formal}</td></tr><tr><td>Tier 2 Ward guard refused</td><td class="n">${r.refused_by_ward}</td></tr>
   <tr><td>right answers refused</td><td class="n">${r.refused_although_right}</td></tr><tr><td>wrong labels accepted (all ${r.wrong_label_sweep.pairs} tried)</td><td class="n">${r.wrong_label_sweep.accepted}</td></tr></table>
   <div class="note">Ward thresholds: ${g.guard.slots.map(s=>`<code>${esc(s.name)}</code> τ ${f(s.tau)} (calibration FAR ${f(s.calibration_far)}, FRR ${f(s.calibration_frr)})`).join("; ")}</div></div>`}}
 else right+=`<div class="card">${tag("sealed split not opened at this point","mid")}</div>`;
 if(D.decoy){const d=D.decoy;right+=`<div class="card"><h3>Negative probe: decoy cohort (labels are noise)</h3>${tag("REFUSED · "+(d.verdict||"INSUFFICIENT"),"no")}<div class="note">deficit ${f(d.deficit_bits)} bits; nothing certified against a label that carries no signal.</div></div>`}
 right+=`<h3>Honest limits</h3><div class="note">Every number is from files on disk and can be re-derived with <code>autosense-run verify-fsv</code>. Judges other than Calyx's Ward calibration and kernel code were written by the same author as the system.</div>`;
 $("#right").innerHTML=right}
Object.keys(DATA).forEach(k=>$("#ds").add(new Option(k,k)));
$("#ds").onchange=()=>{cur=DATA[$("#ds").value].events.length-1;render()};$("#pos").oninput=e=>{cur=+e.target.value;render()};
$("#play").onclick=()=>{if(timer){clearInterval(timer);timer=null;$("#play").textContent="Replay";return}cur=0;$("#play").textContent="Stop";const n=DATA[$("#ds").value].events.length;const step=Math.max(1,Math.round(n/240));
 timer=setInterval(()=>{cur=Math.min(n-1,cur+step);render();if(cur>=n-1){clearInterval(timer);timer=null;$("#play").textContent="Replay"}},120)};
$("#ds").onchange();
</script></body></html>"""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bundle", action="append", required=True, help="NAME=store:data:run")
    ap.add_argument("--out", required=True)
    ap.add_argument("--bin-dir", default="target/release")
    args = ap.parse_args()
    data = {}
    for b in args.bundle:
        name, rest = b.split("=", 1)
        store, d, run = rest.split(":")
        data[name] = gather(name, store, d, run, args.bin_dir)
    open(args.out, "w", encoding="utf-8").write(PAGE.replace("__DATA__", json.dumps(data).replace("</", "<\\/")))
    print(json.dumps({"status": "written", "out": args.out, "bundles": list(data), "bytes": os.path.getsize(args.out)}))


if __name__ == "__main__":
    main()
