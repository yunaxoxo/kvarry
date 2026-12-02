import { useEffect, useMemo, useRef, useState } from "react";
import type { Run, Trace } from "../types";
import { kind } from "../types";

const MIN_CELL_W = 3;
const CELL_H = 9;
const LAYER_GAP = 14;

/** Read the colours from CSS tokens so the canvas follows the stylesheet. */
function palette(el: Element) {
  const css = getComputedStyle(el);
  const v = (name: string) => css.getPropertyValue(name).trim();
  return { pinned: v("--pinned"), resident: v("--resident"), fetching: v("--fetching"), stored: v("--stored"), fault: v("--fault"), cursor: v("--ink") };
}

/**
 * Slabs (rows, grouped by layer) over steps (columns). Each cell is the slab's state after that step:
 * pinned, resident, fetching, or evicted to NVMe. A fault marks the cell it happened in.
 */
export function ResidencyMap({ trace, run, at }: { trace: Trace; run: Run; at: number }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const box = useRef<HTMLDivElement>(null);
  // Cells widen to fill the box; below MIN_CELL_W the map scrolls sideways instead.
  const [boxWidth, setBoxWidth] = useState(0);
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const observer = new ResizeObserver(([entry]) => setBoxWidth(entry!.contentRect.width));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const CELL_W = Math.max(MIN_CELL_W, Math.floor(boxWidth / run.steps.length) || MIN_CELL_W);
  const g = trace.workload.geometry;
  const perLayer = Math.ceil(g.tokens / g.tokens_per_slab);
  // Draw only the slabs the workload ever uses; the rest of the arena stays empty.
  const used = Math.ceil((trace.workload.prompt_tokens + trace.workload.decode_tokens) / g.tokens_per_slab);
  const width = run.steps.length * CELL_W;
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
      const x = i * CELL_W;
      const resident = new Set(s.resident);
      const pinned = new Set(s.pinned);
      ctx.fillStyle = p.stored;
      stored[i]!.forEach((slab) => !resident.has(slab) && ctx.fillRect(x, y(slab), CELL_W, CELL_H - 1));
      for (const slab of s.resident) {
        ctx.fillStyle = pinned.has(slab) ? p.pinned : p.resident;
        ctx.fillRect(x, y(slab), CELL_W, CELL_H - 1);
      }
      ctx.fillStyle = p.fetching;
      s.fetching.forEach((slab) => ctx.fillRect(x, y(slab), CELL_W, CELL_H - 1));
      ctx.fillStyle = p.fault;
      s.accesses.forEach(([slab, a]) => kind(a) === "fault" && ctx.fillRect(x, y(slab), CELL_W, CELL_H - 1));
    });
    ctx.fillStyle = p.cursor;
    ctx.fillRect(at * CELL_W + CELL_W / 2 - 0.5, 0, 1, height);
  }, [run, stored, at, width, height, CELL_W]);

  const s = run.summary;
  return (
    <figure className="map">
      <div className="map-scroll" ref={box} tabIndex={0} aria-label="Residency map, scrolls sideways">
        <canvas
          ref={canvas}
          style={{ width, height }}
          role="img"
          aria-label={`${g.layers} layers of ${used} slabs over ${run.steps.length} steps: ${s.faults} faults, ${s.prefetch_joins} joined prefetches, ${s.evictions} evictions.`}
        />
      </div>
      <figcaption>
        <span className="key" data-k="pinned">pinned</span>
        <span className="key" data-k="resident">resident</span>
        <span className="key" data-k="fetching">fetching</span>
        <span className="key" data-k="stored">on NVMe</span>
        <span className="key" data-k="fault">fault</span>
        <span className="axis">layers top to bottom · steps left to right</span>
      </figcaption>
    </figure>
  );
}
