// Mirrors src/report.rs and src/workload.rs (serde names).

export type Access =
  | "hit"
  | "zero_fill"
  | { prefetch_join: { waited_ns: number } }
  | { fault: { waited_ns: number } }
  | { recompute: { cost_ns: number } };

export interface StepRecord {
  token: number;
  layer: number;
  prefill: boolean;
  at_ns: number;
  accesses: [number, Access][];
  evicted: number[];
  prefetched: number[];
  resident: number[];
  fetching: number[];
  pinned: number[];
  resident_bytes: number;
}

export interface Summary {
  steps: number;
  accesses: number;
  hits: number;
  prefetch_joins: number;
  faults: number;
  zero_fills: number;
  recomputes: number;
  evictions: number;
  prefetches: number;
  stall_ns_total: number;
  stall_ns_p50: number;
  stall_ns_p99: number;
  peak_resident_bytes: number;
  budget_bytes: number;
  elapsed_ns: number;
}

export interface Run {
  name: string;
  prefetch_depth: number;
  summary: Summary;
  steps: StepRecord[];
}

export interface Trace {
  source: "live" | "sample";
  workload: {
    geometry: { layers: number; tokens: number; tokens_per_slab: number; bytes_per_token_layer: number };
    attention: { sink_tokens: number; window: number };
    prompt_tokens: number;
    decode_tokens: number;
  };
  slab_bytes: number;
  runs: Run[];
}

export const kind = (a: Access): string => (typeof a === "string" ? a : Object.keys(a)[0]!);
export const waited = (a: Access): number =>
  typeof a === "string" ? 0 : "fault" in a ? a.fault.waited_ns : "prefetch_join" in a ? a.prefetch_join.waited_ns : a.recompute.cost_ns;
