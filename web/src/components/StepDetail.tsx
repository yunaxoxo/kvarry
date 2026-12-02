import { bytes, dur } from "../format";
import type { StepRecord } from "../types";
import { kind, waited } from "../types";

const WORDS: Record<string, string> = {
  hit: "resident",
  zero_fill: "zero-filled",
  prefetch_join: "joined a prefetch",
  fault: "faulted",
  recompute: "recomputed",
};

/** One step in words: what it touched, what it waited for, what moved. */
export function StepDetail({ step, budget }: { step: StepRecord; budget: number }) {
  const counts = new Map<string, number>();
  for (const [, a] of step.accesses) counts.set(kind(a), (counts.get(kind(a)) ?? 0) + 1);
  const waits = step.accesses.filter(([, a]) => waited(a) > 0);
  const share = Math.min(1, step.resident_bytes / budget);
  return (
    <div className="detail">
      <p className="lede">
        {step.prefill ? "Prefill" : `Token ${step.token}`}, layer {step.layer}
      </p>
      <p>
        {step.accesses.length} slabs touched:{" "}
        {[...counts].map(([k, n]) => `${n} ${WORDS[k]}`).join(", ")}.
      </p>
      {waits.length > 0 && (
        <ul className="waits">
          {waits.map(([slab, a]) => (
            <li key={slab}>
              slab <span className="num">{slab}</span> {WORDS[kind(a)]}, waited <span className="num">{dur(waited(a))}</span>
            </li>
          ))}
        </ul>
      )}
      <p>
        {step.evicted.length} evicted · {step.prefetched.length} prefetched · {step.fetching.length} in flight
      </p>
      <div className="ram" role="meter" aria-valuemin={0} aria-valuemax={budget} aria-valuenow={step.resident_bytes} aria-label="RAM in use">
        <span style={{ width: `${share * 100}%` }} />
      </div>
      <p className="num small">
        {bytes(step.resident_bytes)} of {bytes(budget)}
      </p>
    </div>
  );
}
