import { useEffect, useMemo, useRef, useState } from "react";
import type { Run, Trace } from "../types";
import { kind } from "../types";

const MIN_CELL_W = 3;
const CELL_H = 7;
const LAYER_GAP = 14;

/** Read the colours from CSS tokens so the canvas follows the stylesheet. */
function palette(el: Element) {
  const css = getComputedStyle(el);
  const v = (name: string) => css.getPropertyValue(name).trim();
  return { pinned: v("--pinned"), resident: v("--resident"), fetching: v("--fetching"), stored: v("--stored"), fault: v("--fault"), cursor: v("--text"), accent: v("--accent"), edge: v("--accent-edge") };
}

/**
 * Slabs (rows, grouped by layer) over steps (columns). Each cell is the slab's state after that step:
 * pinned, resident, fetching, or evicted to NVMe. A fault marks the cell it happened in.
 */
export function ResidencyMap({ trace, run, at, onPick, legend = true }: { trace: Trace; run: Run; at: number; onPick: (step: number) => void; legend?: boolean }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const box = useRef<HTMLDivElement>(null);
  // Cells widen to fill the box; below MIN_CELL_W the map scrolls sideways instead.
  const [boxWidth, setBoxWidth] = useState(0);
  const [hover, setHover] = useState<number | null>(null);
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const observer = new ResizeObserver(([entry]) => setBoxWidth(entry!.contentRect.width));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const CELL_W = Math.max(MIN_CELL_W, boxWidth / run.steps.length || MIN_CELL_W);
  const g = trace.workload.geometry;
  const perLayer = Math.ceil(g.tokens / g.tokens_per_slab);
  // Draw only the slabs the workload ever uses; the rest of the arena stays empty.
  const used = Math.ceil((trace.workload.prompt_tokens + trace.workload.decode_tokens) / g.tokens_per_slab);
  const width = Math.round(run.steps.length * CELL_W);
  const height = g.layers * (used * CELL_H + LAYER_GAP) - LAYER_GAP;
  const y = (slab: number) => Math.floor(slab / perLayer) * (used * CELL_H + LAYER_GAP) + (slab % perLayer) * CELL_H;

  // Stored-ness accumulates: once evicted, a slab lives on NVMe whenever it is not resident.
  const stored = useMemo(() => {
    const seen = new Set<number>();
    return run.steps.map((s) => {
      s.evicted.forEach((x) => seen.add(x));
      return new Set(seen);
    });
  }, [run]);

  useEffect(() => {
    const c = canvas.current;
    if (!c) return;
    const dpr = window.devicePixelRatio || 1;
    c.width = width * dpr;
    c.height = height * dpr;
    const ctx = c.getContext("2d")!;
    ctx.scale(dpr, dpr);
    const p = palette(c);
    run.steps.forEach((s, i) => {
      // Fractional cells fill the box; rounding each edge keeps neighbours seamless.
      const x = Math.round(i * CELL_W);
      const w = Math.round((i + 1) * CELL_W) - x;
      const resident = new Set(s.resident);
      const pinned = new Set(s.pinned);
      ctx.fillStyle = p.stored;
      stored[i]!.forEach((slab) => !resident.has(slab) && ctx.fillRect(x, y(slab), w, CELL_H - 1));
      for (const slab of s.resident) {
        ctx.fillStyle = pinned.has(slab) ? p.pinned : p.resident;
        ctx.fillRect(x, y(slab), w, CELL_H - 1);
      }
      ctx.fillStyle = p.fetching;
      s.fetching.forEach((slab) => ctx.fillRect(x, y(slab), w, CELL_H - 1));
      ctx.fillStyle = p.fault;
      s.accesses.forEach(([slab, a]) => kind(a) === "fault" && ctx.fillRect(x, y(slab), w, CELL_H - 1));
    });
    if (hover !== null && hover !== at) {
      ctx.globalAlpha = 0.35;
      ctx.fillStyle = p.cursor;
      ctx.fillRect(Math.round(hover * CELL_W + CELL_W / 2) - 1, 0, 2, height);
      ctx.globalAlpha = 1;
    }
    // The selected step is the accent: a lime rule with a dark edge, so it reads on pale and dark cells alike.
    const cx = Math.round(at * CELL_W + CELL_W / 2);
    ctx.fillStyle = p.edge;
    ctx.fillRect(cx - 2, 0, 5, height);
    ctx.fillStyle = p.accent;
    ctx.fillRect(cx - 1, 0, 3, height);
  }, [run, stored, at, hover, width, height, CELL_W]);

  const s = run.summary;
  return (
    <figure className="map">
      <div className="map-row">
      <div className="layer-labels" aria-hidden="true" style={{ height }}>
        {Array.from({ length: g.layers }, (_, l) => (
          <span key={l} style={{ top: l * (used * CELL_H + LAYER_GAP) }}>L{l}</span>
        ))}
      </div>
      <div className="map-scroll" ref={box} tabIndex={0} aria-label="Residency map, scrolls sideways">
        <canvas
          onMouseMove={(e) => setHover(Math.floor(e.nativeEvent.offsetX / CELL_W))}
          onMouseLeave={() => setHover(null)}
          onClick={(e) => {
            const step = Math.floor(e.nativeEvent.offsetX / CELL_W);
            if (step >= 0 && step < run.steps.length) onPick(step);
          }}
          ref={canvas}
          style={{ width, height }}
          role="img"
          aria-label={`${g.layers} layers of ${used} slabs over ${run.steps.length} steps: ${s.faults} faults, ${s.prefetch_joins} joined prefetches, ${s.evictions} evictions.`}
        />
        {hover !== null && hover !== at && hover < run.steps.length && (
          <span className="step-tag" aria-hidden="true" style={{ left: `calc(var(--space-4) + ${hover * CELL_W + CELL_W / 2}px)` }}>
            step {hover + 1}
          </span>
        )}
      </div>
      </div>
      {legend && (
      <figcaption>
        <span className="key" data-k="pinned">pinned</span>
        <span className="key" data-k="resident">resident</span>
        <span className="key" data-k="fetching">fetching</span>
        <span className="key" data-k="stored">on NVMe</span>
        <span className="key" data-k="fault">fault</span>
        <span className="axis">layers L0 to L{g.layers - 1} top to bottom · steps left to right</span>
      </figcaption>
      )}
    </figure>
  );
}
