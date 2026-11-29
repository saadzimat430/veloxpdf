"""Regenerate the public report and graphics exclusively from captured observations."""
import argparse
import csv
from html import escape
import json
import math
from pathlib import Path
from statistics import mean, median

from fixtures import ROOT, FIX, generate
from quality import LABEL, build


def percentile(values,p):
    return sorted(values)[math.ceil(p*len(values))-1] if values else None


def aggregate(rows):
    samples = [s for r in rows for s in r["samples"]]
    good = [s for s in samples if not s.get("error")]
    ms = [s["ms"] for s in good]
    memory = [m for r in rows for m in r["rss_mib"]]
    fork_medians = [m for r in rows if (
        m := percentile([s["ms"] for s in r["samples"] if not s.get("error")], .5)
    ) is not None]
    return dict(forks=len(rows),attempts=len(samples),fail=len(samples)-len(good),
                fail_pct=100*(len(samples)-len(good))/len(samples),
                mean_ms=mean(ms) if ms else None,p50=percentile(ms,.5),p95=percentile(ms,.95),p99=percentile(ms,.99),
                min_fork_p50=min(fork_medians,default=None),max_fork_p50=max(fork_medians,default=None),
                pdf_s=len(good)/sum(r["seconds"] for r in rows),peak_mib=max(memory),
                steady_mib=median([median(r["rss_mib"][len(r["rss_mib"])//2:]) for r in rows]),
                cpu_ms_attempt=sum(r["cpu_ms"] for r in rows)/len(samples),
                pdf_bytes=median(s["bytes"] for s in good) if good else None)


def fmt(v):
    return "—" if v is None else f"{v:,.2f}"


def table(headers, rows):
    return "\n".join(["| "+" | ".join(headers)+" |","|"+"---|"*len(headers),
                      *["| "+" | ".join(map(str,r))+" |" for r in rows]])


def put_csv(path,data):
    if data:
        with path.open("w",newline="",encoding="utf8") as f:
            w = csv.DictWriter(f,fieldnames=data[0])
            w.writeheader()
            w.writerows(data)


def graphic(path, title, note, panels, common_scale=False):
    """Accessible SVG small multiples. Each panel has its own linear zero-based scale."""
    w,h = 900,110+len(panels)*175
    svg = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img"><title>{escape(title)}</title><desc>{escape(note)}</desc>',
           f'<rect width="900" height="{h}" rx="12" fill="#191c19"/>']
    def label(x,y,value,size=16,color="#ecede3",bold=False):
        svg.append(f'<text x="{x}" y="{y}" fill="{color}" font-family="system-ui,sans-serif" font-size="{size}" font-weight="{700 if bold else 450}">{escape(str(value))}</text>')
    label(32,47,title,32,bold=True)
    label(32,76,note,16,"#c6caba")
    for j,(heading,unit,points) in enumerate(panels):
        y=110+j*175
        label(32,y+14,heading,17,"#fca57e",True)
        groups = [p for _,_,p in panels] if common_scale else [points]
        largest=max([v for group in groups for _,v in group if v is not None]+[.0001])
        for k,(name,v) in enumerate(points):
            yy=y+28+30*k
            label(32,yy+14,name)
            svg.append(f'<rect x="220" y="{yy}" width="510" height="15" rx="2" fill="#32372e"/>')
            if v is not None:
                color="#ff8151" if name=="VeloxPDF" else "#acbbaa"
                svg.append(f'<rect x="220" y="{yy}" width="{max(0,510*v/largest):.2f}" height="15" rx="2" fill="{color}"/>')
            label(748,yy+14,fmt(v)+" "+unit,16)
    path.write_text("".join(svg)+"</svg>",encoding="utf8")


def html_table(headers,rows):
    return '<div class="scroll"><table><thead><tr>'+''.join('<th>'+escape(x)+'</th>' for x in headers)+'</tr></thead><tbody>'+''.join('<tr>'+''.join('<td>'+escape(str(x))+'</td>' for x in row)+'</tr>' for row in rows)+'</tbody></table></div>'


def publish(out,site):
    host=json.loads((out/"host.json").read_text())
    if generate()!=host["fixtures"]:
        raise ValueError("current fixtures differ from the run; use the recorded source revision and dependency versions")
    raw=[json.loads(line) for line in (out/"raw.jsonl").read_text().splitlines()]
    site.mkdir(parents=True,exist_ok=True)
    checks=build(out,site,host,raw)
    metrics=[]; ratios=[]; cold=[]; sustain=[]
    for e in LABEL:
        rows=[r for r in raw if r["engine"]==e]
        starts=[r for r in rows if r["phase"]=="cold"]
        valid=[r["process_age_s"]*1000 for r in starts if not r["samples"][0].get("error")]
        cold.append(dict(engine=e,attempts=len(starts),success=len(valid),median_ms=median(valid) if valid else None))
        for name in host["fixtures"]:
            for workers in host["config"]["workers"]:
                group=[r for r in rows if r["phase"]=="warm" and r["fixture"]==name and r["workers"]==workers]
                if group: metrics.append(dict(engine=e,fixture=name,workers=workers,**aggregate(group)))
        for fork in range(host["config"]["forks"]):
            batches=[r for r in rows if r["phase"]=="sustain" and r["fork"]==fork]
            if len(batches)<2: continue
            n=max(1,len(batches)//4)
            a,b=aggregate(batches[:n]),aggregate(batches[-n:])
            sustain.append(dict(engine=e,fork=fork,batches=len(batches),attempts=sum(len(r["samples"]) for r in batches),
                                elapsed_s=batches[-1]["process_age_s"]-batches[0]["process_age_s"],
                                first_mib=a["steady_mib"],last_mib=b["steady_mib"],growth_mib=b["steady_mib"]-a["steady_mib"],
                                first_p50=a["p50"],last_p50=b["p50"],fail=sum(bool(s.get("error")) for r in batches for s in r["samples"])))
    index={(r["engine"],r["fixture"],r["workers"]):r for r in metrics}
    for r in metrics:
        e,f,w=r["engine"],r["fixture"],r["workers"]
        v=index.get(("velox",f,w))
        if e=="velox" or not v: continue
        eligible=not (r["fail"] or v["fail"] or checks[f,e]["issues"] or checks[f,"velox"]["issues"]
                      or min(r["forks"],v["forks"])<host["config"]["forks"])
        ratios.append(dict(competitor=e,fixture=f,workers=w,eligible=eligible,
                           p50_speedup=r["p50"]/v["p50"] if eligible else None,
                           peak_reduction_pct=100*(1-v["peak_mib"]/r["peak_mib"]) if eligible else None,
                           throughput_gain_pct=100*(v["pdf_s"]/r["pdf_s"]-1) if eligible else None))
    quality=[dict(fixture=f,engine=e,**q) for (f,e),q in checks.items()]
    aborted=[r for r in raw if r["phase"]=="aborted"]
    gaps = []
    for e in host["config"]["engines"]:
        for w in host["config"]["workers"]:
            for f in host["fixtures"] if w==1 else ["invoice"]:
                observed = index.get((e,f,w),{}).get("forks",0)
                expected = host["config"]["forks"]
                if observed < expected:
                    gaps.append(f"{LABEL[e]} · {f} · {w} workers · {observed}/{expected} warm forks")
    for name,data in [("metrics",metrics),("comparisons",ratios),("cold",cold),("sustain",sustain),("quality",quality)]:
        put_csv(out/(name+".csv"),data)
    (out/"summary.json").write_text(json.dumps(dict(metrics=metrics,comparisons=ratios,cold=cold,sustain=sustain,quality=quality,aborted=aborted,gaps=gaps),indent=2),encoding="utf8")
    def points(key,w=1):
        return [(label,index.get((e,"invoice",w),{}).get(key)) for e,label in LABEL.items()]
    graphic(site/"invoice.svg","One invoice, four renderers",
            f'Java 25  /  {host["config"]["forks"]} independent JVMs per engine  /  one worker  /  in-memory PDF',
            [("Median warm conversion","ms",points("p50")),("Validated throughput","PDF/s",points("pdf_s")),
             ("Peak sampled process-tree working set","MiB",points("peak_mib"))])
    graphic(site/"scaling.svg","Concurrent invoice rendering","Validated PDFs per second  /  fixed platform workers  /  common scale",
            [(f"{w} worker"+("s" if w>1 else ""),"PDF/s",points("pdf_s",w)) for w in host["config"]["workers"]],
            common_scale=True)
    tables=[]
    tables.append(("Single-worker warm results",["Fixture","Engine","Mean ms","P50","P95","P99","PDF/s","Peak MiB","Steady MiB","CPU ms/attempt","Bytes","Failed / tried"],
                   [[r["fixture"],LABEL[r["engine"]],*[fmt(r[k]) for k in ("mean_ms","p50","p95","p99","pdf_s","peak_mib","steady_mib","cpu_ms_attempt","pdf_bytes")],f'{r["fail"]}/{r["attempts"]}'] for r in metrics if r["workers"]==1]))
    tables.append(("Cold invoice",["Engine","Median launch → first PDF (ms)","Validated / launched"],
                   [[LABEL[r["engine"]],fmt(r["median_ms"]),f'{r["success"]}/{r["attempts"]}'] for r in cold]))
    tables.append(("Concurrency",["Engine","Workers","PDF/s","P95 ms","Peak MiB","Failed / tried"],
                   [[LABEL[r["engine"]],r["workers"],fmt(r["pdf_s"]),fmt(r["p95"]),fmt(r["peak_mib"]),f'{r["fail"]}/{r["attempts"]}'] for r in metrics if r["fixture"]=="invoice"]))
    tables.append(("Quality-qualified VeloxPDF comparisons",["Fixture","Workers","Competitor","P50 speedup ×","Peak RAM reduction %","Throughput gain %"],
                   [[r["fixture"],r["workers"],LABEL[r["competitor"]],*[fmt(r[k]) for k in ("p50_speedup","peak_reduction_pct","throughput_gain_pct")]] for r in ratios]))
    tables.append(("Rendering compatibility",["Fixture",*LABEL.values()],[[f,*[", ".join(checks[f,e]["issues"]) or "Pass" for e in LABEL]] for f in host["fixtures"]]))
    tables.append(("Sustained invoice workload",["Engine","Fork","Attempts","Sec between batch ends","First → last working set (MiB)","Growth MiB","First → last P50 (ms)","Failed"],
                   [[LABEL[r["engine"]],r["fork"]+1,r["attempts"],fmt(r["elapsed_s"]),fmt(r["first_mib"])+" → "+fmt(r["last_mib"]),fmt(r["growth_mib"]),fmt(r["first_p50"])+" → "+fmt(r["last_p50"]),r["fail"]] for r in sustain]))
    jmh_file = out/"jmh.json"
    if jmh_file.exists():
        jmh = json.loads(jmh_file.read_text(encoding="utf8"))
        jmh_rows = []
        for row in jmh:
            metric = row["primaryMetric"]
            percentiles = metric["scorePercentiles"]
            jmh_rows.append([LABEL[row["params"]["engine"]], fmt(metric["score"]),
                             *[fmt(percentiles[str(float(p))]) for p in (50,95,99)]])
        tables.append(("JMH single-worker invoice cross-check",["Engine","Mean ms","P50","P95","P99"],jmh_rows))
    note="Latency includes only PDFs passing per-conversion validation. Pairwise ratios also require both engines to pass fixture geometry, font, pagination and content checks across all configured forks. A dash marks unavailable or ineligible data. Positive reductions and gains favor VeloxPDF."
    missing="\n".join([*(f'Aborted {LABEL[r["engine"]]} group with {r["workers"]} workers in fork {r["fork"]+1} · {r["error"]}' for r in aborted),
                       *gaps]) or "All configured warm groups completed."
    md="# Java renderer comparison\n\n"+note+"\n\n"+missing+"\n\n"+"\n\n".join("## "+title+"\n\n"+table(headers,rows) for title,headers,rows in tables)+"\n"
    (out/"REPORT.md").write_text(md,encoding="utf8")
    html='<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Benchmark results · VeloxPDF</title><link rel="stylesheet" href="report.css"><main><a href="../index.html">← VeloxPDF</a><h1>Renderer benchmarks</h1><p>'+escape(note)+'</p><a href="gallery.html">Compare rendered pages →</a><img src="invoice.svg" alt="One-worker median latency, throughput and peak memory; data in tables below"><img src="scaling.svg" alt="Concurrency scaling; data in table below"><p>'+escape(missing)+'</p>'+''.join("<section><h2>"+title+"</h2>"+html_table(headers,rows)+"</section>" for title,headers,rows in tables)+'</main></html>'
    (site/"index.html").write_text(html,encoding="utf8")
    (site/"report.css").write_text("""*{box-sizing:border-box}body{margin:0;background:#f6f4ed;color:#19251f;font:16px/1.55 system-ui,sans-serif}main{max-width:1360px;margin:auto;padding:4vw}h1{font-size:clamp(2.5rem,7vw,5.5rem);line-height:1;letter-spacing:-.065em;margin:48px 0 22px}h2{margin:48px 0 12px;letter-spacing:-.035em}a{color:#285d47}p{max-width:80ch}main>img{width:min(900px,100%);display:block;margin:24px 0}.scroll{overflow:auto}table{border-collapse:collapse;font-variant-numeric:tabular-nums;white-space:nowrap;width:100%}td,th{padding:9px 12px;border-bottom:1px solid #cbd1c4;text-align:right}th{background:#e1e6d9}td:first-child,th:first-child{text-align:left}.cards{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:14px}.cards img{width:100%;border:1px solid #d0d4c9}.cards p{font-size:.9rem}.cards a{font-size:.85rem}@media(max-width:760px){.cards{grid-template-columns:repeat(2,minmax(0,1fr))}}""",encoding="utf8")


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--out",type=Path,default=ROOT/"benchmarks/results")
    p.add_argument("--site",type=Path,default=ROOT/"website/dist/benchmarks")
    a=p.parse_args()
    publish(a.out,a.site)
