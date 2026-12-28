import { scaleLinear } from 'd3-scale';
import { area, line } from 'd3-shape';
import type { Pt } from '$lib/transforms/series';

export const W = 520;
export const H = 280;
export const M = { l: 46, r: 10, t: 10, b: 28 } as const;

export function makeScales(nX: number, yMax: number, w: number = W, h: number = H) {
  const x = scaleLinear()
    .domain([0, Math.max(nX - 1, 1)])
    .range([M.l, w - M.r]);
  const y = scaleLinear()
    .domain([0, yMax > 0 ? yMax : 1])
    .range([h - M.b, M.t])
    .nice();
  return { x, y };
}

type Scale = (v: number) => number;

/** Line path over points; null entries break the path. Returns '' when there is nothing to draw. */
export function linePath(pts: (Pt | null)[], x: Scale, y: Scale): string {
  const gen = line<Pt | null>()
    .defined((d): d is Pt => d !== null)
    .x((d) => x(d!.x))
    .y((d) => y(d!.y));
  return gen(pts) ?? '';
}

/** Vertical range lines (one per step where both bounds are known), e.g. an hourly ensemble p10 to p90. */
export function rangePath(lower: (Pt | null)[], upper: (Pt | null)[], x: Scale, y: Scale): string {
  let d = '';
  lower.forEach((lo, i) => {
    const hi = upper[i];
    if (!lo || !hi) return;
    const px = x(lo.x);
    d += `M${px} ${y(hi.y)}V${y(lo.y)}`;
  });
  return d;
}

/**
 * Vertical bars `half` px either side of the step's x, each `value` tall from zero, or from that step's `bases` value
 * (a null base is zero) when stacking. Null, zero and negative values are skipped.
 */
export function barPath(vals: (number | null)[], x: Scale, y: Scale, half: number, bases: (number | null)[] = []): string {
  let d = '';
  vals.forEach((v, i) => {
    if (v === null || !(v > 0)) return;
    const from = bases[i] ?? 0;
    const base = y(from);
    const cx = x(i);
    d += `M${cx - half} ${base}V${y(from + v)}H${cx + half}V${base}Z`;
  });
  return d;
}

/** Filled ribbon between two aligned series; steps where either is null break the ribbon. */
export function ribbonPath(lower: (Pt | null)[], upper: (Pt | null)[], x: Scale, y: Scale): string {
  const idx = lower.map((_, i) => i);
  const gen = area<number>()
    .defined((i) => lower[i] !== null && upper[i] !== null)
    .x((i) => x(lower[i]!.x))
    .y0((i) => y(lower[i]!.y))
    .y1((i) => y(upper[i]!.y));
  return gen(idx) ?? '';
}
