// Move, rotate and stretch of special objects. Pure helpers, no DOM (like bends.js and gaps.js).
//
// The bodies are those of the MCP tools move_special, rotate_special and stretch_special (ADR 0109). Angles are
// degrees clockwise on the paper, lengths map millimetres rounded to 0.001.

const round3 = (v) => Math.round(v * 1000) / 1000;

export const moveBody = (id, dx, dy) => ({ id, dx: round3(dx), dy: round3(dy) });

const pivotOf = (pivot) => (pivot ? { x: round3(pivot.x), y: round3(pivot.y) } : undefined);

export function rotateBody(id, degrees, pivot) {
  const body = { id, degrees };
  if (pivot) body.pivot = pivotOf(pivot);
  return body;
}

// One factor when both axes agree, else one per axis.
export function stretchBody(id, fx, fy, pivot) {
  const body = fx === fy ? { id, factor: fx } : { id, factor_x: fx, factor_y: fy };
  if (pivot) body.pivot = pivotOf(pivot);
  return body;
}

// Map millimetres for a pointer that moved from `startPx` to `nowPx` ([x, y] in pixels) at `scale` pixels per
// map millimetre.
export function dragDelta(startPx, nowPx, scale) {
  return [(nowPx[0] - startPx[0]) / scale, (nowPx[1] - startPx[1]) / scale];
}

// A press becomes a drag only after this many pixels, so a click moves nothing.
export const DRAG_PIXELS = 4;

export function exceedsThreshold(startPx, nowPx, limit = DRAG_PIXELS) {
  return Math.hypot(nowPx[0] - startPx[0], nowPx[1] - startPx[1]) >= limit;
}

// Whether rotating or stretching `points` ([x, y] pairs) needs no pivot: they have an extent. One point, or
// points that are all the same, have none.
export function canRotateWithoutPivot(points) {
  return points.length > 1 && points.some((p) => p[0] !== points[0][0] || p[1] !== points[0][1]);
}

// The centre of the bounding box, the pivot the operations use by default.
export function objectCentre(points) {
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  return [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2];
}

// The same list shifted, for the preview of a drag.
export const shifted = (points, dx, dy) => points.map((p) => [p[0] + dx, p[1] + dy]);

function distanceToSegment(p, a, b) {
  const dx = b[0] - a[0];
  const dy = b[1] - a[1];
  const len2 = dx * dx + dy * dy;
  const u = len2 === 0 ? 0 : Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2));
  return Math.hypot(p[0] - (a[0] + u * dx), p[1] - (a[1] + u * dy));
}

function inside(p, polygon) {
  let in_ = false;
  for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i++) {
    const [xi, yi] = polygon[i];
    const [xj, yj] = polygon[j];
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) in_ = !in_;
  }
  return in_;
}

// Whether a press at `at` is on the object: within `tol` of a point or a line, or inside or near the edge of an
// area. `shape` is "point", "line" or "area".
export function hits(points, shape, at, tol) {
  if (points.length === 0) return false;
  if (points.length === 1) return Math.hypot(at[0] - points[0][0], at[1] - points[0][1]) <= tol;
  const edges = shape === "area" ? [...points, points[0]] : points;
  for (let i = 1; i < edges.length; i++) {
    if (distanceToSegment(at, edges[i - 1], edges[i]) <= tol) return true;
  }
  return shape === "area" && inside(at, points);
}
