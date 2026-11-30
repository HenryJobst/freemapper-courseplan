// Circle gaps and leg gaps. Pure helpers, no DOM.
//
// A circle gap is [start, end] in degrees on the map (y down, clockwise on the screen, 0 towards +x); a leg gap is
// [from, to] in map millimetres along the leg from the centre of its first control. Both lists are the overlay's
// `gaps`; every change sends the whole new list (`set_circle_gaps`, `set_leg_gaps`), and the server brings it into
// normal form. Control and leg numbers count from 1 in the operations, as for bends.

const MIN_ARC = 1;
const MIN_PIECE = 0.1;
const round2 = (v) => Math.round(v * 100) / 100;
const mod360 = (deg) => ((deg % 360) + 360) % 360;

// The body of `set_circle_gaps` for the control at stop `index` (0-based, the overlay's `index`).
export function circleBody(course, index, gaps, sameScale) {
  return {
    name: course,
    control: index + 1,
    gaps: gaps.map(([start, end]) => ({ start, end })),
    same_scale: sameScale,
  };
}

// The body of `set_leg_gaps` for the leg `after` (the overlay's `after`: 0 is the leg from the start).
export function legBody(course, after, gaps) {
  const target = after === 0 ? { from_start: true } : { after };
  return { name: course, ...target, gaps: gaps.map(([from, to]) => ({ from, to })) };
}

// The angle of the pointer seen from `centre`: degrees 0..360, from +x towards +y.
export function angleAt(centre, at) {
  return round2(mod360((Math.atan2(at[1] - centre[1], at[0] - centre[0]) * 180) / Math.PI));
}

// The point of a circle of radius `r` at an angle.
export function pointOnCircle(centre, r, deg) {
  const rad = (deg * Math.PI) / 180;
  return [centre[0] + r * Math.cos(rad), centre[1] + r * Math.sin(rad)];
}

// Moves one end of a circle gap to `angle`. The gap runs clockwise from its start to its end, shorter than a full
// circle; the end that stays keeps its place, and the gap keeps at least a degree.
export function withMovedEnd(gaps, gapIndex, end, angle) {
  return gaps.map(([s, e], i) => {
    if (i !== gapIndex) return [s, e];
    const span = (from, to) => Math.min(360 - MIN_ARC, Math.max(MIN_ARC, mod360(to - from)));
    if (end === "start") {
      const start = round2(mod360(angle));
      return [start, round2(start + span(start, e))];
    }
    return [s, round2(s + span(s, angle))];
  });
}

// The distance of the point of a polyline nearest to `at`, measured from the polyline's first point.
export function distanceAlong(points, at) {
  let best = { d: Infinity, along: 0 };
  let walked = 0;
  for (let i = 1; i < points.length; i++) {
    const [a, b] = [points[i - 1], points[i]];
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    const len = Math.hypot(dx, dy);
    const u = len === 0 ? 0 : Math.max(0, Math.min(1, ((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / (len * len)));
    const d = Math.hypot(at[0] - (a[0] + u * dx), at[1] - (a[1] + u * dy));
    if (d < best.d) best = { d, along: walked + u * len };
    walked += len;
  }
  return best.along;
}

export function lengthOf(points) {
  let total = 0;
  for (let i = 1; i < points.length; i++) total += Math.hypot(points[i][0] - points[i - 1][0], points[i][1] - points[i - 1][1]);
  return total;
}

// The point `distance` mm along a polyline, clamped to its ends.
export function pointAlong(points, distance) {
  let left = Math.max(0, distance);
  for (let i = 1; i < points.length; i++) {
    const [a, b] = [points[i - 1], points[i]];
    const len = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (left <= len) {
      const u = len === 0 ? 0 : left / len;
      return [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
    }
    left -= len;
  }
  return points[points.length - 1];
}

// Moves one end of a leg gap to `distance` (map mm along the leg, `max` = the leg's length): the gap keeps a little
// extent and stays on the leg.
export function withMovedLegEnd(gaps, gapIndex, end, distance, max = Infinity) {
  return gaps.map(([from, to], i) => {
    if (i !== gapIndex) return [from, to];
    const d = Math.min(max, Math.max(0, distance));
    if (end === "start") return [round2(Math.min(d, to - MIN_PIECE)), to];
    return [from, round2(Math.max(d, from + MIN_PIECE))];
  });
}

export const withoutGap = (gaps, index) => gaps.filter((_, i) => i !== index);

// A new circle gap of 40 degrees centred on the direction from `centre` to `towards`.
export function defaultCircleGap(centre, towards) {
  const middle = angleAt(centre, towards);
  const start = round2(mod360(middle - 20));
  return [start, round2(start + 40)];
}

// A new leg gap of 4 mm around the middle of a leg of `length` mm (the whole leg when it is shorter).
export function defaultLegGap(length) {
  if (length <= 4) return [0, round2(length)];
  return [round2(length / 2 - 2), round2(length / 2 + 2)];
}

export const sameGaps = (a, b) => a.length === b.length && a.every((g, i) => g[0] === b[i][0] && g[1] === b[i][1]);

// The handles of a list of gaps: { gap, end, at } with `at` the map point; `place(value)` turns an angle or a
// distance into that point.
export function handlesOf(gaps, place) {
  return gaps.flatMap((g, gap) => [
    { gap, end: "start", at: place(g[0]) },
    { gap, end: "end", at: place(g[1]) },
  ]);
}

// The handle nearest to `at` within `reach` map mm, or null.
export function handleNear(handles, at, reach) {
  let best = null;
  for (const h of handles) {
    const d = Math.hypot(h.at[0] - at[0], h.at[1] - at[1]);
    if (d <= reach && (!best || d < best.d)) best = { ...h, d };
  }
  return best;
}
