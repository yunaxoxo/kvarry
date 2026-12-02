import { useEffect, useState } from "react";
import sample from "./sample.json";
import { Compare } from "./components/Compare";
import { ResidencyMap } from "./components/ResidencyMap";
import { StepDetail } from "./components/StepDetail";
import { dur } from "./format";
import { kind, type Trace } from "./types";

/** A trace written by `sluice compare --out web/public/trace.json`, else the bundled sample. */
async function load(): Promise<Trace> {
  try {
    const r = await fetch("trace.json", { cache: "no-store" });
    if (r.ok && (r.headers.get("content-type") ?? "").includes("json")) return (await r.json()) as Trace;
  } catch {
    // no trace next to the page
  }
  return sample as unknown as Trace;
}

export function App() {
  const [trace, setTrace] = useState<Trace | null>(null);
  const [at, setAt] = useState(0);

  useEffect(() => {
    void load().then((t) => {
      setTrace(t);
      // Open on the first step where the reactive run stalled, so both readings show the difference at once.
      const first = t.runs[0]!.steps.findIndex((s) => s.accesses.some(([, a]) => kind(a) === "fault"));
      setAt(Math.max(0, first));
    });
  }, []);

  if (!trace) return <main className="shell" aria-busy="true" />;
  const steps = Math.min(...trace.runs.map((r) => r.steps.length));
  const w = trace.workload;

  return (
    <main className="shell">
      <header className="top">
        <h1><img className="mark" src="./favicon.svg" alt="" width={32} height={32} />sluice <span>KV residency</span></h1>
        <dl className="cells">
          <div><dt>drawing</dt><dd>reactive paging against prefetching ahead</dd></div>
          <div><dt>scale</dt><dd>1 column = 1 step · 1 row = 1 slab</dd></div>
          <div>
            <dt>workload</dt>
            <dd>{w.geometry.layers} layers · {w.prompt_tokens}-token prompt, {w.decode_tokens} generated · {w.attention.sink_tokens} sink + last {w.attention.window} tokens</dd>
          </div>
          <div>
            <dt>source</dt>
            <dd role="status">
              {trace.source === "sample" ? <>Sample data · run <code>sluice compare --out web/public/<wbr />trace.json</code> for yours</> : "Your trace"}
            </dd>
          </div>
        </dl>
      </header>

      <section aria-labelledby="cmp">
        <h2 id="cmp">The two runs, measured</h2>
        <Compare runs={trace.runs} />
      </section>

      <section aria-labelledby="map-h">
        <h2 id="map-h">Where every slab was, step by step</h2>
        <p className="hint-line">Both runs on one time axis. Vermilion is compute stopped to wait. Click a column, or drag the slider, to read that step.</p>
        <label className="scrub">
          <span>Step {at + 1} of {steps}</span>
          <input type="range" min={0} max={steps - 1} value={at} onChange={(e) => setAt(Number(e.target.value))} />
        </label>
        {trace.runs.map((r, i) => (
          <div className="run" key={r.name}>
            <p className="run-head">
              <span className="run-name">{r.name}</span>
              <span className="run-stats num">
                {r.summary.faults.toLocaleString("en-US")} faults · {dur(r.summary.stall_ns_total)} stalled
              </span>
            </p>
            <div className="run-body">
              <ResidencyMap trace={trace} run={r} at={at} onPick={setAt} legend={i === trace.runs.length - 1} />
              <StepDetail step={r.steps[Math.min(at, r.steps.length - 1)]!} budget={r.summary.budget_bytes} />
            </div>
          </div>
        ))}
      </section>
    </main>
  );
}
