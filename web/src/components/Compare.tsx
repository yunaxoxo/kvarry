import { bytes, dur, int } from "../format";
import type { Run } from "../types";

// The last element, when present, reads the number where lower is better: that run's cell is marked.
const ROWS: [string, (r: Run) => string, string, ((r: Run) => number)?][] = [
  ["Synchronous faults", (r) => int(r.summary.faults), "compute stopped for a full NVMe read", (r) => r.summary.faults],
  ["Joined a prefetch", (r) => int(r.summary.prefetch_joins), "the read was already on its way"],
  ["Stall, total", (r) => dur(r.summary.stall_ns_total), "time compute spent waiting", (r) => r.summary.stall_ns_total],
  ["Stall per step, p50", (r) => dur(r.summary.stall_ns_p50), "", (r) => r.summary.stall_ns_p50],
  ["Stall per step, p99", (r) => dur(r.summary.stall_ns_p99), "", (r) => r.summary.stall_ns_p99],
  ["Evictions", (r) => int(r.summary.evictions), ""],
  ["Prefetches", (r) => int(r.summary.prefetches), ""],
  ["Peak RAM", (r) => `${bytes(r.summary.peak_resident_bytes)} of ${bytes(r.summary.budget_bytes)}`, "never above the budget"],
];

/** Every run side by side, one row per measure. */
export function Compare({ runs }: { runs: Run[] }) {
  return (
    <table className="compare">
      <thead>
        <tr>
          <th scope="col">Measure</th>
          {runs.map((r) => (
            <th scope="col" key={r.name}>{r.name}</th>
          ))}
        </tr>
      </thead>
      <tbody>
        {ROWS.map(([label, value, note, lower]) => {
          const best = lower && new Set(runs.map(lower)).size > 1 ? Math.min(...runs.map(lower)) : null;
          return (
          <tr key={label}>
            <th scope="row">
              {label}
              {note && <span className="note">{note}</span>}
            </th>
            {runs.map((r) => (
              <td key={r.name} className="num" data-best={(best !== null && lower!(r) === best) || undefined}>
                {value(r)}
                {best !== null && lower!(r) === best && <span className="sr"> (lower is better: this run)</span>}
              </td>
            ))}
          </tr>
          );
        })}
      </tbody>
    </table>
  );
}
