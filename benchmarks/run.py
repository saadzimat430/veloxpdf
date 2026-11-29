"""Launch isolated Java workers and measure the entire live process tree."""
import argparse
import hashlib
import json
import os
import platform
import queue
import random
import statistics
import subprocess
import threading
import time
from pathlib import Path

import psutil
from fixtures import ROOT, generate

BENCH = ROOT / "benchmarks"
ENGINES = ["velox", "chromium", "openhtml", "itext"]


def snapshot(root):
    cpu, rss = {}, 0
    for p in [root, *root.children(recursive=True)]:
        try:
            c = p.cpu_times()
            cpu[(p.pid,p.create_time())] = c.user+c.system
            rss += p.memory_info().rss
        except psutil.NoSuchProcess:
            continue
    return cpu, rss / 2**20


class Session:
    def __init__(self, java, engine, workers, logfile):
        cp = str(BENCH/"target/classes") + os.pathsep + (BENCH/"target/classpath.txt").read_text().strip()
        cmd = [java,"-Xms64m","-Xmx768m","--enable-native-access=ALL-UNNAMED",
               f"-Djava.util.logging.config.file={BENCH / 'logging.properties'}",
               "-cp",cp,"bench.Worker",engine,str(workers)]
        self.start = time.perf_counter()
        self.proc = subprocess.Popen(cmd, cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=logfile, text=True, encoding="utf8", errors="replace")
        self.root = psutil.Process(self.proc.pid)
        self.messages = queue.Queue()
        def read():
            for line in self.proc.stdout:
                self.messages.put(line.strip())
            self.messages.put(None)
        threading.Thread(target=read,daemon=True).start()

    def send(self, msg):
        self.proc.stdin.write(msg+"\n")
        self.proc.stdin.flush()

    def recv(self, prefix, timeout=180):
        deadline = time.monotonic()+timeout
        while time.monotonic()<deadline:
            msg = self.messages.get(timeout=max(.01,deadline-time.monotonic()))
            if msg is None:
                raise RuntimeError(f"worker exited ({self.proc.poll()})")
            if msg.startswith(prefix):
                return msg[len(prefix):]
        raise TimeoutError(prefix)

    def batch(self, fixture, pages, repeats, pdf=None):
        self.send(f"{fixture} {pages} {repeats}" + (f" {pdf.as_posix()}" if pdf else ""))
        self.recv("READY")
        before, initial = snapshot(self.root)
        latest, mem = dict(before), [initial]
        self.send("GO")
        deadline = time.monotonic()+180
        while True:
            try:
                end = self.recv("DONE ", .05)
                break
            except (queue.Empty,TimeoutError):
                if time.monotonic() > deadline:
                    raise TimeoutError("render batch exceeded 180 seconds")
                cpu,rss = snapshot(self.root)
                latest.update(cpu)
                mem.append(rss)
        since_launch = time.perf_counter()-self.start
        cpu,rss = snapshot(self.root)
        latest.update(cpu)
        mem.append(rss)
        self.send("CHECK")
        samples = json.loads(self.recv("RESULT "))
        cpu_ms = sum(v-before.get(k,0) for k,v in latest.items())*1000
        return dict(seconds=float(end), process_age_s=since_launch, cpu_ms=cpu_ms,
                    rss_mib=mem, samples=samples)

    def close(self):
        self.proc.stdin.close()
        try:
            self.proc.wait(timeout=20)
        except subprocess.TimeoutExpired:
            for p in reversed(self.root.children(recursive=True)):
                try: p.kill()
                except psutil.NoSuchProcess: pass
            self.proc.kill()
            self.proc.wait()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, default=BENCH/"results")
    parser.add_argument("--engines",nargs="+",choices=ENGINES,default=ENGINES)
    parser.add_argument("--workers",nargs="+",type=int,default=[1,4,8,16])
    parser.add_argument("--forks",type=int,default=3)
    parser.add_argument("--warmup",type=int,default=5)
    parser.add_argument("--samples",type=int,default=12)
    parser.add_argument("--sustain",type=int,default=120,help="seconds of invoice batches per single-worker fork")
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    if (out/"raw.jsonl").exists():
        parser.error("choose a fresh --out directory to preserve earlier runs")
    fixtures = generate()
    java = str(Path(os.environ["JAVA_HOME"])/"bin/java")
    lib = Path(os.environ["VELOXPDF_LIBRARY"])
    host = dict(os=platform.platform(),cpu=platform.processor(),logical=psutil.cpu_count(),
                physical=psutil.cpu_count(logical=False),ram_gib=psutil.virtual_memory().total/2**30,
                java=subprocess.run([java,"-version"],capture_output=True,text=True).stderr.strip(),
                revision=subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip(),
                native_sha256=hashlib.sha256(lib.read_bytes()).hexdigest(),fixtures=fixtures,
                config=vars(args)|{"out":out.name})
    (out/"host.json").write_text(json.dumps(host,indent=2))
    gallery = out/"gallery"
    gallery.mkdir(exist_ok=True)
    logs = BENCH/"target/logs"
    logs.mkdir(parents=True,exist_ok=True)
    with (out/"raw.jsonl").open("x",encoding="utf8") as raw:
        def record(**fields):
            raw.write(json.dumps(fields,separators=(",",":"))+"\n")
            raw.flush()
        for fork in range(args.forks):
            order = list(args.engines)
            random.Random(430+fork).shuffle(order)
            for engine in order:
                for workers in args.workers:
                    base = dict(engine=engine,fork=fork,workers=workers)
                    print(base, flush=True)
                    with (logs/f"{out.name}-{engine}-{fork}-{workers}.log").open("w",encoding="utf8") as log:
                        s = Session(java,engine,workers,log)
                        try:
                            def run(f,phase,n,pdf=None):
                                batch = s.batch(f,fixtures[f]["pages"],n,pdf)
                                record(**base,fixture=f,phase=phase,**batch)
                            run("invoice","cold" if workers==1 else "pool-start",1)
                            names = list(fixtures) if workers==1 else ["invoice"]
                            for f in names:
                                file = gallery/f"{f}-{engine}.pdf" if fork==0 and workers==1 else None
                                run(f,"warmup",args.warmup,file)
                                run(f,"warm",max(1,(args.samples+workers-1)//workers))
                            if workers==1:
                                deadline = time.monotonic()+args.sustain
                                while time.monotonic()<deadline:
                                    run("invoice","sustain",12)
                        except Exception as e:
                            record(**base,phase="aborted",error=repr(e))
                            print("aborted",repr(e),flush=True)
                        finally:
                            s.close()


if __name__=="__main__":
    main()
