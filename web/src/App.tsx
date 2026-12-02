import { useEffect, useState } from "react";
import sample from "./sample.json";
import { Compare } from "./components/Compare";
import { ResidencyMap } from "./components/ResidencyMap";
import { StepDetail } from "./components/StepDetail";
import type { Trace } from "./types";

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
  const [runIndex, setRunIndex] = useState(0);
  const [at, setAt] = useState(0);

  useEffect(() => {
    load().then((t) => {
      setTrace(t);
      setRunIndex(t.runs.length - 1);
    });
  }, []);

  if (!trace) return <main className="shell" aria-busy="true" />;
  const run = trace.runs[runIndex]!;
  const step = run.steps[Math.min(at, run.steps.length - 1)]!;
  const w = trace.workload;

  return (
    <main className="shell">
      <header className="top">
        <h1><img className="mark" src="./favicon.svg" alt="" width={22} height={22} />sluice <span>KV residency</span></h1>
        <p className="source" role="status">
          {trace.source === "sample" ? <>Sample data · run <code>sluice compare --out web/public/trace.json</code> for yours</> : "Your trace"}
        </p>
      </header>
      <p className="workload">
        {w.geometry.layers} layers · {w.prompt_tokens}-token prompt, {w.decode_tokens} generated · attention on {w.attention.sink_tokens} sink tokens and the last {w.attention.window}
      </p>

      <section aria-labelledby="cmp">
        <h2 id="cmp">Reactive paging against prefetching ahead</h2>
        <Compare runs={trace.runs} />
      </section>

      <section aria-labelledby="map-h">
        <div className="map-head">
          <h2 id="map-h">Where every slab was</h2>
          <fieldset className="pick">
            <legend className="sr">Run</legend>
            {trace.runs.map((r, i) => (
              <label key={r.name}>
                <input type="radio" name="run" checked={i === runIndex} onChange={() => setRunIndex(i)} />
                {r.name}
              </label>
            ))}
          </fieldset>
        </div>
        <ResidencyMap trace={trace} run={run} at={at} />
        <label className="scrub">
          <span>Step {at + 1} of {run.steps.length}</span>
          <input type="range" min={0} max={run.steps.length - 1} value={at} onChange={(e) => setAt(Number(e.target.value))} />
        </label>
        <StepDetail step={step} budget={run.summary.budget_bytes} />
      </section>
    </main>
  );
}
