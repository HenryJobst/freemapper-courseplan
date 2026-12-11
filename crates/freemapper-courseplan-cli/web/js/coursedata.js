// Course data and partial flagging. Pure helpers, no DOM.
//
// `detailsBody` is the body of `set_course_details` for one field of the course panel, `flagBody` the body of
// `set_leg` for a flagging chosen in the leg panel. A partial flagging names a bend of its leg, counted from 0
// as the overlay's `flag_bend`.

import { legBody } from "./bends.js";
import { distanceAlong, lengthOf, pointAlong } from "./gaps.js";

// A whole number of at most nine digits; null for anything else.
export function parseWhole(text) {
  const s = text.trim();
  return /^\d{1,9}$/.test(s) ? Number(s) : null;
}

// A length in metres; a comma counts as the decimal separator. Null for anything else. The server has the limits.
export function parseLength(text) {
  const s = text.trim().replace(",", ".");
  return /^\d{1,7}(\.\d+)?$/.test(s) ? Number(s) : null;
}

// The switch that takes a value back, for the fields that have one.
const CLEAR = { secondary_title: "no_secondary_title", length_override_m: "no_length_override", load: "no_load" };

// A blank title or a null value takes the value back.
export function detailsBody(course, field, value) {
  const given = typeof value === "string" ? value.trim() : value;
  if (CLEAR[field] && (given === null || given === "")) return { name: course, [CLEAR[field]]: true };
  return { name: course, [field]: given };
}

// `flag` is "none", "all", "beginning", "end" or "middle"; the bends go along, because `set_leg` replaces them.
export function flagBody(course, after, bends, flag, flagBend) {
  const part = flag === "none" || flag === "all" ? null : flag;
  return legBody(course, after, bends, flag === "all", part, flagBend);
}

// The flagged stretch of a leg, `[from, to]` along `points` (the leg's origin, its bends, its end), or null when the
// flagging has no stretch (none, or the middle, which is a point).
function stretchOf(points, flag, flagBend) {
  const cut = lengthOf(points.slice(0, flagBend + 2));
  if (flag === "beginning") return [0, cut];
  if (flag === "end") return [cut, lengthOf(points)];
  return null;
}

// The part of `piece` (a drawn piece of the leg `points`) that is flagged, as a polyline, or null.
export function flaggedPart(points, piece, flag, flagBend) {
  const stretch = stretchOf(points, flag, flagBend);
  // A leg no longer than its two symbols has nothing drawn.
  if (!stretch || piece.length < 2) return null;
  const start = distanceAlong(points, piece[0]);
  const end = start + lengthOf(piece);
  const [from, to] = [Math.max(stretch[0], start), Math.min(stretch[1], end)];
  if (to - from < 1e-6) return null;
  const inside = [];
  for (let i = 1, walked = start; i < piece.length - 1; i++) {
    walked += Math.hypot(piece[i][0] - piece[i - 1][0], piece[i][1] - piece[i - 1][1]);
    if (walked > from + 1e-6 && walked < to - 1e-6) inside.push(piece[i]);
  }
  return [pointAlong(piece, from - start), ...inside, pointAlong(piece, to - start)];
}

// Where the letter of a partial flagging sits: the middle of the flagged stretch, or the bend for the middle.
export function flagAnchor(points, flag, flagBend) {
  const stretch = stretchOf(points, flag, flagBend);
  return stretch ? pointAlong(points, (stretch[0] + stretch[1]) / 2) : points[flagBend + 1];
}
