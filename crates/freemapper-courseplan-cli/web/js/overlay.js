// Draws the course overlay. Everything comes from api/overlay in map millimetres: the page puts the layer
// under one transform, so this module does no geometry beyond placing a symbol's own glyph at a point.
// Each drawn element carries data-kind and data-id. A selection is marked by a dashed halo as well as a colour.

import { t } from "./texts.js";
import { CUES, middle } from "./specials.js";
import { handlesOf, pointAlong, pointOnCircle } from "./gaps.js";
import { flagAnchor, flaggedPart } from "./coursedata.js";

const NS = "http://www.w3.org/2000/svg";
// The renderer's font metrics (core, Arimo): the baseline lies ASCENT times the size below the top of a line,
// and each further line LINE_SPACING times the size lower.
const ASCENT = 1854 / 2048;
const LINE_SPACING = (1854 + 434 + 67) / 2048;

let layer = null;

export function attach(group) {
  layer = group;
}

function el(name, attributes = {}, parent = null) {
  const node = document.createElementNS(NS, name);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
  if (parent) parent.append(node);
  return node;
}

function pointList(points) {
  return points.map((p) => `${p[0]},${p[1]}`).join(" ");
}

export function kindLabel(kind) {
  return t(`editor-kind-${kind.replaceAll("_", "-")}`);
}

function isSelected(selection, kind, id) {
  if (selection?.ids && kind === "special") return selection.ids.includes(String(id));
  return selection != null && selection.kind === kind && String(selection.id) === String(id);
}

// Marks a drawn element and, when it is selected, adds the halo.
function tag(node, kind, id, selection, halos, haloOf) {
  node.dataset.kind = kind;
  node.dataset.id = String(id);
  if (isSelected(selection, kind, id)) {
    node.classList.add("selected");
    halos.append(haloOf());
  }
  return node;
}

// The path of the arcs that stay drawn of a circle: each `[start, end]` in degrees on the map (y down, clockwise on
// the screen), as the overlay's `arcs` give them.
export function arcPath(cx, cy, r, arcs) {
  const at = (deg) => {
    const rad = (deg * Math.PI) / 180;
    return `${cx + r * Math.cos(rad)},${cy + r * Math.sin(rad)}`;
  };
  return arcs.map(([a, b]) => `M${at(a)}A${r},${r} 0 ${b - a > 180 ? 1 : 0} 1 ${at(b)}`).join("");
}

// A circle, or only its kept arcs when the overlay gives some; an invisible disc keeps the whole symbol clickable.
function circleOrArcs(cx, cy, r, arcs, width, parent) {
  if (!arcs) return el("circle", { cx, cy, r, "stroke-width": width, fill: "none" }, parent);
  el("circle", { cx, cy, r, class: "hit" }, parent);
  return el("path", { d: arcPath(cx, cy, r, arcs), "stroke-width": width, fill: "none", class: "arcs" }, parent);
}

// A map exchange: two triangles tip to tip, as a bow tie; a flip adds a ring around them.
function exchangeSymbol(at, r, width, flip, parent) {
  const [x, y] = at;
  const h = r * 0.6;
  el("path", {
    d: `M${x - h},${y - h}L${x},${y}L${x - h},${y + h}ZM${x + h},${y - h}L${x},${y}L${x + h},${y + h}Z`,
    "stroke-width": width,
    fill: "none",
  }, parent);
  if (flip) el("circle", { cx: x, cy: y, r: r * 1.1, "stroke-width": width, fill: "none" }, parent);
}

function drawControl(c, o, selection, parent, halos) {
  const r = o.sizes.circle_r;
  const group = el("g", { class: "sym" }, parent);
  if (c.kind === "map_exchange") {
    exchangeSymbol(c.at, r, o.sizes.line, c.flip === true, group);
    el("circle", { cx: c.at[0], cy: c.at[1], r, class: "hit" }, group);
  } else if (c.kind === "map_issue") {
    // A map issue point: a diamond.
    const [x, y] = c.at;
    el("path", { d: `M${x},${y - r}L${x + r},${y}L${x},${y + r}L${x - r},${y}Z`, "stroke-width": o.sizes.line, fill: "none" }, group);
    el("circle", { cx: x, cy: y, r, class: "hit" }, group);
  } else if (c.kind === "crossing_point") {
    // As the print draws it (ISSprOM 710.1): two lines curving outwards on either side of the way through,
    // which runs along the course (angle_deg, 0 east, counter-clockwise on the paper). Without a course there
    // is no way through, so the symbol lies along east.
    const l = o.sizes.crossing;
    const [x, y1, y2] = [l / 2, (l * 950) / 3000, (l * 675) / 3000];
    const arc = (side) => `M${-x},${side * y1} C${-x / 3},${side * y2} ${x / 3},${side * y2} ${x},${side * y1}`;
    el("path", {
      d: `${arc(1)} ${arc(-1)}`,
      transform: `translate(${c.at[0]} ${c.at[1]}) rotate(${-(c.angle_deg ?? 0)})`,
      "stroke-width": o.sizes.line,
      fill: "none",
    }, group);
    el("circle", { cx: c.at[0], cy: c.at[1], r, class: "hit" }, group);
  } else {
    circleOrArcs(c.at[0], c.at[1], r, c.arcs, o.sizes.line, group);
    // A normal control that is a map exchange too: the bow tie sits beside the circle.
    if (c.exchange) exchangeSymbol([c.at[0] + r * 1.9, c.at[1] - r * 1.9], r * 0.8, o.sizes.line, c.flip === true, group);
  }
  return tag(group, "control", c.code, selection, halos, () =>
    el("circle", { cx: c.at[0], cy: c.at[1], r: r * 1.5, class: "halo", "stroke-width": o.sizes.line * 1.5 }));
}

function drawStart(s, o, selection, parent, halos) {
  const r = o.sizes.start_r;
  const group = el("g", { class: "sym" }, parent);
  // A triangle pointing east, turned counter-clockwise on the paper by angle_deg.
  el("polygon", {
    points: `${r},0 ${-r / 2},${r * 0.866} ${-r / 2},${-r * 0.866}`,
    transform: `translate(${s.at[0]} ${s.at[1]}) rotate(${-s.angle_deg})`,
    "stroke-width": o.sizes.line,
    fill: "none",
  }, group);
  return tag(group, "special", s.id, selection, halos, () =>
    el("circle", { cx: s.at[0], cy: s.at[1], r: r * 1.5, class: "halo", "stroke-width": o.sizes.line * 1.5 }));
}

function drawFinish(f, o, selection, parent, halos) {
  const r = o.sizes.finish_outer_r;
  const group = el("g", { class: "sym" }, parent);
  circleOrArcs(f.at[0], f.at[1], r, f.arcs, o.sizes.line, group);
  circleOrArcs(f.at[0], f.at[1], o.sizes.finish_inner_r, f.arcs, o.sizes.line, group);
  return tag(group, "special", f.id, selection, halos, () =>
    el("circle", { cx: f.at[0], cy: f.at[1], r: r * 1.5, class: "halo", "stroke-width": o.sizes.line * 1.5 }));
}

function drawNumber(n, o, course, selection, parent, halos) {
  const [cx, cy] = n.centre;
  const group = el("g", { class: `sym number source-${n.source}` }, parent);
  el("rect", {
    x: cx - n.w / 2,
    y: cy - n.h / 2,
    width: n.w,
    height: n.h,
    "stroke-width": o.sizes.line * 0.5,
    class: n.source === "auto" ? "auto" : "",
  }, group);
  const text = el("text", {
    x: cx,
    y: cy,
    "font-size": o.sizes.number_h,
    "text-anchor": "middle",
    "dominant-baseline": "central",
  }, group);
  text.textContent = n.text;
  group.dataset.course = course ?? "";
  return tag(group, "number", n.index, selection, halos, () =>
    el("rect", {
      x: cx - n.w / 2 - o.sizes.line * 2,
      y: cy - n.h / 2 - o.sizes.line * 2,
      width: n.w + o.sizes.line * 4,
      height: n.h + o.sizes.line * 4,
      class: "halo",
      "stroke-width": o.sizes.line * 1.5,
    }));
}

// A forbidden route of one point is a cross; first aid is a plus sign in a square, water a circle.
function cross(at, r, width, parent) {
  return el("path", {
    d: `M${at[0] - r},${at[1] - r}L${at[0] + r},${at[1] + r}M${at[0] - r},${at[1] + r}L${at[0] + r},${at[1] - r}`,
    "stroke-width": width,
    fill: "none",
  }, parent);
}

// The outline of the box between two corners.
function box(points, width, parent) {
  const [a, b] = points;
  return el("rect", {
    x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), width: Math.abs(b[0] - a[0]), height: Math.abs(b[1] - a[1]),
    "stroke-width": width, fill: "none",
  }, parent);
}

// A colour of a text or a line as the project stores it: null is the course colour of the page.
function colourOf(c) {
  if (c == null || c === "purple") return null;
  if (c === "black") return "#000";
  if (c === "lower_purple") return "color-mix(in srgb, var(--course) 55%, transparent)";
  if (Array.isArray(c.cmyk)) {
    const [cy, m, ye, k] = c.cmyk.map((v) => Math.min(1, Math.max(0, Number(v) || 0)));
    const rgb = [cy, m, ye].map((v) => Math.round(255 * (1 - v) * (1 - k)));
    return `rgb(${rgb.join(",")})`;
  }
  return null;
}

// The polyline `distance` to the left of `points` (the normals of the two segments at a corner are averaged).
function offsetLine(points, distance) {
  return points.map((p, i) => {
    const a = points[Math.max(0, i - 1)];
    const b = points[Math.min(points.length - 1, i + 1)];
    const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [p[0] - ((b[1] - a[1]) / len) * distance, p[1] + ((b[0] - a[0]) / len) * distance];
  });
}

let patternCount = 0;

// The hatched fill of a temporary construction: a pattern of slanted lines, in map millimetres.
function hatch(parent, width) {
  const id = `construction-hatch-${patternCount++}`;
  const gap = width * 5;
  const pattern = el("pattern", {
    id, width: gap, height: gap, patternUnits: "userSpaceOnUse", patternTransform: "rotate(45)",
  }, parent);
  el("line", { x1: 0, y1: 0, x2: 0, y2: gap, "stroke-width": width * 0.6 }, pattern);
  return `url(#${id})`;
}

// A crossing point: two arcs facing each other, turned by the orientation.
function crossingSymbol(at, r, width, degrees, parent) {
  const [x, y] = at;
  const group = el("g", { transform: `rotate(${degrees ?? 0} ${x} ${y})` }, parent);
  const a = r * 0.45;
  el("path", { d: `M${x - a},${y - r}A${r * 1.4},${r * 1.4} 0 0 1 ${x - a},${y + r}`, "stroke-width": width, fill: "none" }, group);
  el("path", { d: `M${x + a},${y - r}A${r * 1.4},${r * 1.4} 0 0 0 ${x + a},${y + r}`, "stroke-width": width, fill: "none" }, group);
  return group;
}

// The look of a line: kind, colour, width, gap and dash, lengths in print millimetres. `unit` is the page's
// millimetre on the map (the overlay's line width is 0.35 mm of print times it).
function drawLine(s, w, r, group) {
  const look = s.appearance ?? {};
  const unit = w / 0.35;
  const width = look.width_mm != null ? look.width_mm * unit : w;
  const colour = colourOf(look.color);
  const paint = (points, extra = {}) => {
    const node = el("polyline", { points: pointList(points), fill: "none", "stroke-width": width, ...extra }, group);
    if (colour) node.style.stroke = colour;
    return node;
  };
  // The wide transparent copy makes a thin line easy to hit.
  el("polyline", { points: pointList(s.points), class: "hit-line", "stroke-width": Math.max(w * 4, r) }, group);
  const gap = (look.gap_mm ?? 0.5) * unit;
  if (look.kind === "double") {
    paint(offsetLine(s.points, (gap + width) / 2));
    paint(offsetLine(s.points, -(gap + width) / 2));
  } else if (look.kind === "dashed") {
    paint(s.points, { "stroke-dasharray": `${(look.dash_mm ?? 1) * unit} ${gap}` });
  } else {
    paint(s.points);
  }
}

// A rectangle or an ellipse: the outline in the look of a line, in the box between the two corners. A double line
// is two outlines `(gap + width) / 2` outside and inside; the radius and the lengths are print millimetres times
// `unit`, like the lines'. The wide transparent copy takes the clicks, so the inside stays free for what lies below.
function drawShape(s, w, r, group) {
  const look = s.appearance ?? {};
  const unit = w / 0.35;
  const width = look.width_mm != null ? look.width_mm * unit : w;
  const colour = colourOf(look.color);
  const [a, b] = s.points;
  const [x, y] = [Math.min(a[0], b[0]), Math.min(a[1], b[1])];
  const [bw, bh] = [Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])];
  const radius = (s.corner_radius_mm ?? 0) * unit;
  const outline = (grow, extra) => {
    if (s.kind === "ellipse") {
      return el("ellipse", {
        cx: x + bw / 2, cy: y + bh / 2, rx: Math.max(bw / 2 + grow, 0), ry: Math.max(bh / 2 + grow, 0), fill: "none", ...extra,
      }, group);
    }
    const rx = radius > 0 ? Math.max(radius + grow, 0) : 0;
    return el("rect", {
      x: x - grow, y: y - grow, width: Math.max(bw + 2 * grow, 0), height: Math.max(bh + 2 * grow, 0), rx, ry: rx, fill: "none", ...extra,
    }, group);
  };
  outline(0, { class: "hit-shape", "stroke-width": Math.max(w * 4, r) });
  const paint = (grow, extra = {}) => {
    const node = outline(grow, { class: "shape-line", "stroke-width": width, ...extra });
    if (colour) node.style.stroke = colour;
  };
  const gap = (look.gap_mm ?? 0.5) * unit;
  if (look.kind === "double") {
    paint((gap + width) / 2);
    paint(-(gap + width) / 2);
  } else if (look.kind === "dashed") {
    paint(0, { "stroke-dasharray": `${(look.dash_mm ?? 1) * unit} ${gap}` });
  } else {
    paint(0);
  }
}

function drawSpecial(s, o, selection, parent, halos) {
  const group = el("g", { class: `sym special ${s.kind}` }, parent);
  const w = o.sizes.line * 1.5;
  const r = o.sizes.circle_r;
  const first = s.points[0];
  const line = (extra) => {
    // The wide transparent copy makes a thin line easy to hit.
    el("polyline", { points: pointList(s.points), class: "hit-line", "stroke-width": Math.max(w * 4, r) }, group);
    return el("polyline", { points: pointList(s.points), fill: "none", ...extra }, group);
  };
  const shape = {
    marked_route: () => line({ "stroke-width": w * 2 }),
    forbidden_route: () => {
      if (s.points.length === 1) cross(first, r, w * 2, group);
      else line({ "stroke-width": w, "stroke-dasharray": `${w * 4} ${w * 3}` });
    },
    out_of_bounds_area: () => el("polygon", { points: pointList(s.points), "stroke-width": w }, group),
    dangerous_area: () => el("polygon", {
      points: pointList(s.points), "stroke-width": w, "stroke-dasharray": `${w * 3} ${w * 2}`,
    }, group),
    first_aid: () => {
      el("rect", { x: first[0] - r, y: first[1] - r, width: r * 2, height: r * 2, "stroke-width": w, fill: "none" }, group);
      el("path", {
        d: `M${first[0] - r * 0.6},${first[1]}H${first[0] + r * 0.6}M${first[0]},${first[1] - r * 0.6}V${first[1] + r * 0.6}`,
        "stroke-width": w * 2,
      }, group);
    },
    water: () => el("circle", { cx: first[0], cy: first[1], r: r * 0.6, "stroke-width": w, fill: "none" }, group),
    // Solid lines of 0.35 mm on the map, the print's own width; the overlay's line width is that times the factor.
    boundary: () => line({ "stroke-width": w }),
    line: () => drawLine(s, w, r, group),
    rectangle: () => drawShape(s, w, r, group),
    ellipse: () => drawShape(s, w, r, group),
    // The S3b kinds: a circle with a cross, the crossing symbol turned, a hatched area, the picture itself and a
    // dashed box with a D.
    registration_mark: () => {
      el("circle", { cx: first[0], cy: first[1], r: r * 0.6, "stroke-width": w, fill: "none" }, group);
      cross(first, r, w, group);
    },
    optional_crossing: () => crossingSymbol(first, r * 0.8, w, s.orientation_deg, group),
    temporary_construction: () => {
      const area = el("polygon", { points: pointList(s.points), "stroke-width": w, "stroke-dasharray": `${w * 3} ${w * 2}` }, group);
      // Inline, so that it beats the sheet's pale fill.
      area.style.fill = hatch(group, w);
      area.style.fillOpacity = "1";
    },
    image: () => {
      const [a, b] = s.points;
      const frame = box(s.points, w, group);
      frame.setAttribute("class", "image-frame");
      // The bytes come from api/image/<id>, once per picture: the hash in the address keeps a changed picture fresh.
      el("image", {
        href: `api/image/${encodeURIComponent(s.id)}?h=${s.data_hash ?? ""}`,
        x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]),
        width: Math.abs(b[0] - a[0]), height: Math.abs(b[1] - a[1]),
        preserveAspectRatio: "none",
        opacity: isSelected(selection, "special", s.id) ? 0.6 : 1,
        class: "special-image",
      }, group);
    },
    descriptions: () => {
      const [a, b] = s.points;
      const frame = box(s.points, w, group);
      frame.setAttribute("stroke-dasharray", `${w * 3} ${w * 2}`);
      const mark = el("text", {
        x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2, "font-size": o.sizes.number_h * 1.5,
        "text-anchor": "middle", "dominant-baseline": "central", class: "cue",
      }, group);
      mark.textContent = "D";
    },
    // A white fill that hides the map below at 85 percent; only the outline takes clicks (css), so the fill does
    // not hide other objects from the pointer.
    white_out: () => el("polygon", { points: pointList(s.points), "stroke-width": w * 0.5 }, group),
    text: () => {
      // The renderer puts the first line's baseline one ascent below the corner; a line break starts a new line.
      const size = s.size_mm ?? o.sizes.number_h;
      const node = el("text", {
        x: first[0],
        y: first[1],
        "font-size": size,
        class: "special-text",
      }, group);
      // The look of the text: font, bold, italic and colour; inline, so it beats the sheet's defaults.
      const look = s.style ?? {};
      if (look.font) node.style.fontFamily = `"${String(look.font).replaceAll('"', "")}", Arimo, Arial, system-ui, sans-serif`;
      if (look.bold) node.style.fontWeight = "700";
      if (look.italic) node.style.fontStyle = "italic";
      const colour = colourOf(look.color);
      if (colour) node.style.fill = colour;
      String(s.text ?? "").split("\n").forEach((part, i) => {
        const row = el("tspan", { x: first[0], y: first[1] + (ASCENT + i * LINE_SPACING) * size }, node);
        row.textContent = part;
      });
    },
  }[s.kind];
  if (shape) shape();
  // The cue letter sits beside the middle of the object, so the kind is also told by text.
  const [mx, my] = middle(s.points);
  const point = s.points.length === 1;
  const cue = el("text", {
    x: point ? mx + r * 1.4 : mx,
    y: point ? my - r * 1.1 : my,
    "font-size": o.sizes.number_h * 0.9,
    "text-anchor": point ? "start" : "middle",
    "dominant-baseline": "central",
    class: "cue",
  }, group);
  cue.textContent = CUES[s.kind] ?? "";
  el("title", {}, group).textContent = `${kindLabel(s.kind)} ${s.id}`;
  return tag(group, "special", s.id, selection, halos, () =>
    el("circle", { cx: mx, cy: my, r: Math.max(r * 1.8, o.sizes.line * 6), class: "halo", "stroke-width": w }));
}

// The drawing in progress: the points clicked so far, joined, and a band to the pointer. A point kind needs no
// preview. The preview is dashed and marked by dots, so it differs from a finished object without colour.
function drawDraft(draft, o, parent) {
  const group = el("g", { class: "draft" }, parent);
  const line = [...draft.points, ...(draft.cursor ? [draft.cursor] : [])];
  const w = o.sizes.line * 1.5;
  if (line.length > 1) {
    el("polyline", { points: pointList(line), fill: "none", "stroke-width": w, "stroke-dasharray": `${w * 2} ${w * 2}` }, group);
  }
  if (draft.shape === "area" && draft.points.length > 2) {
    el("polygon", { points: pointList(draft.points), class: "draft-fill", "stroke-width": 0 }, group);
  }
  for (const p of draft.points) {
    el("circle", { cx: p[0], cy: p[1], r: o.sizes.circle_r * 0.25, "stroke-width": o.sizes.line }, group);
  }
}

// The handles of the bends of the selected leg, and a halo along the leg.
function drawBends(leg, o, selection, parent, halos) {
  el("polyline", {
    points: pointList(leg.drawn),
    class: "halo",
    "stroke-width": o.sizes.line * 3,
  }, halos);
  leg.bends.forEach((b, i) => {
    const chosen = selection.kind === "bend" && selection.index === i;
    const handle = el("circle", {
      cx: b.x,
      cy: b.y,
      r: o.sizes.circle_r * 0.3,
      class: chosen ? "bend selected" : "bend",
      "stroke-width": o.sizes.line,
    }, parent);
    handle.dataset.kind = "bend";
    handle.dataset.id = `${leg.after}:${i}`;
    if (chosen) el("circle", { cx: b.x, cy: b.y, r: o.sizes.circle_r * 0.6, class: "halo", "stroke-width": o.sizes.line }, halos);
  });
}

// The handles at the ends of the gaps of the selected control (circle gaps) or leg (leg gaps). Each is a small
// circle with data-kind "gap-handle" or "leg-gap-handle" and the id `<code or after>:<gap>:<start|end>`; the page
// finds them by position, not by the element.
function drawGapHandles(o, selection, parent, halos) {
  if (!selection) return;
  const r = o.sizes.circle_r;
  const add = (kind, owner, h, chosen) => {
    const node = el("circle", {
      cx: h.at[0],
      cy: h.at[1],
      r: r * 0.3,
      class: chosen ? "gap-handle selected" : "gap-handle",
      "stroke-width": o.sizes.line,
    }, parent);
    node.dataset.kind = kind;
    node.dataset.id = `${owner}:${h.gap}:${h.end}`;
    if (chosen) el("circle", { cx: h.at[0], cy: h.at[1], r: r * 0.6, class: "halo", "stroke-width": o.sizes.line }, halos);
  };
  const chosenGap = (kind, h) => selection.kind === kind && selection.gap === h.gap && selection.end === h.end;
  if (selection.kind === "control" || selection.kind === "circle-gap") {
    const code = String(selection.kind === "control" ? selection.id : selection.code);
    const c = o.controls.find((x) => x.code === code && x.index != null);
    for (const h of handlesOf(c?.gaps ?? [], (deg) => pointOnCircle(c.at, r, deg))) {
      add("gap-handle", c.code, h, chosenGap("circle-gap", h));
    }
  } else if (selection.kind === "leg" || selection.kind === "bend" || selection.kind === "leg-gap") {
    const leg = o.legs.find((l) => l.after === selection.after);
    for (const h of handlesOf(leg?.gaps ?? [], (d) => pointAlong(leg.points, d))) {
      add("leg-gap-handle", leg.after, h, chosenGap("leg-gap", h));
    }
  }
}

const FLAG_LETTERS = { beginning: "B", end: "E", middle: "M" };

// A partial flagging over the plain leg: a wider, lighter band in the marked-route dash along the flagged part, or a
// diamond at the bend for the middle, and the letter B, E or M, so colour and weight are not the only cues.
function drawFlag(leg, o, parent) {
  if (!leg.points[leg.flag_bend + 1]) return;
  for (const piece of leg.pieces ?? [leg.drawn]) {
    const part = flaggedPart(leg.points, piece, leg.flag, leg.flag_bend);
    if (!part) continue;
    el("polyline", {
      points: pointList(part),
      fill: "none",
      class: "flag-part",
      "stroke-width": o.sizes.line * 3,
      "stroke-dasharray": `${o.sizes.dash} ${o.sizes.dash_gap}`,
    }, parent);
  }
  const at = flagAnchor(leg.points, leg.flag, leg.flag_bend);
  const r = o.sizes.circle_r;
  if (leg.flag === "middle") {
    const d = r * 0.5;
    el("path", {
      d: `M${at[0]},${at[1] - d}L${at[0] + d},${at[1]}L${at[0]},${at[1] + d}L${at[0] - d},${at[1]}Z`,
      class: "flag-marker",
      "stroke-width": o.sizes.line,
    }, parent);
  }
  const letter = el("text", {
    x: at[0] + r * 0.6,
    y: at[1] - r * 0.6,
    "font-size": o.sizes.number_h * 0.9,
    class: "flag-letter",
  }, parent);
  letter.textContent = FLAG_LETTERS[leg.flag];
}

// Draws `overlay` (the answer of api/overlay) into the attached layer. `course` names the course drawn, or null.
// `extras` (course mode): { pool: controls not in the course, drawn faint and clickable; pending: the leg
// (its `after`) chosen for an insertion, drawn thick }.
export function draw(overlay, selection, course = null, extras = {}) {
  layer.replaceChildren();
  if (!overlay) return;
  const halos = el("g", { class: "halos" }, layer);
  const pool = el("g", { class: "pool" }, layer);
  for (const c of extras.pool ?? []) {
    drawControl(c, overlay, selection, pool, halos);
    const r = overlay.sizes.circle_r;
    const label = el("text", { x: c.at[0] + r * 1.4, y: c.at[1] - r * 1.1, "font-size": overlay.sizes.number_h * 0.9, class: "code" }, pool);
    label.textContent = c.code;
  }
  const body = el("g", { class: "course" }, layer);
  for (const s of overlay.specials) drawSpecial(s, overlay, selection, body, halos);
  for (const leg of overlay.legs) {
    // The line, or the pieces left when the leg has gaps. Each piece carries the leg's marks; a press on a gap
    // still reaches the leg, because the page hit-tests the whole drawn part (`drawn`), not the pieces.
    const chosen = selection && ["leg", "bend", "leg-gap"].includes(selection.kind) && selection.after === leg.after;
    for (const piece of leg.pieces ?? [leg.drawn]) {
      const line = el("polyline", {
        points: pointList(piece),
        fill: "none",
        class: `${leg.taped ? "leg taped" : "leg"}${leg.after === extras.pending ? " pending" : ""}`,
        "stroke-width": overlay.sizes.line,
      }, body);
      if (leg.taped) line.setAttribute("stroke-dasharray", `${overlay.sizes.dash} ${overlay.sizes.dash_gap}`);
      line.dataset.kind = "leg";
      line.dataset.id = `${course ?? ""}:${leg.after}`;
      if (chosen) line.classList.add("selected");
    }
    if (leg.flag) drawFlag(leg, overlay, body);
    if (chosen) drawBends(leg, overlay, selection, body, halos);
  }
  // The marked leg from the map issue point to the start; it is no leg of the course, so it cannot be selected.
  for (const piece of overlay.issue?.pieces ?? []) {
    const line = el("polyline", { points: pointList(piece), fill: "none", class: "leg taped", "stroke-width": overlay.sizes.line }, body);
    line.setAttribute("stroke-dasharray", `${overlay.sizes.dash} ${overlay.sizes.dash_gap}`);
  }
  // The mandatory links of a score course are drawn like a marked leg, the edges of a forked course (`plain`) like an
  // ordinary leg. Neither can be selected: they are no legs of a running order.
  for (const link of overlay.links ?? []) {
    const line = el("polyline", {
      points: pointList(link.drawn),
      fill: "none",
      class: link.plain ? "leg link" : "leg taped link",
      "stroke-width": overlay.sizes.line,
    }, body);
    if (!link.plain) line.setAttribute("stroke-dasharray", `${overlay.sizes.dash} ${overlay.sizes.dash_gap}`);
    el("title", {}, line).textContent = `${link.a} \u2013 ${link.b}`;
  }
  for (const s of overlay.starts) drawStart(s, overlay, selection, body, halos);
  for (const f of overlay.finishes) drawFinish(f, overlay, selection, body, halos);
  for (const c of overlay.controls) drawControl(c, overlay, selection, body, halos);
  for (const n of overlay.numbers) drawNumber(n, overlay, course, selection, body, halos);
  if (course) drawGapHandles(overlay, selection, body, halos);
  if (extras.draft) drawDraft(extras.draft, overlay, layer);
  if (overlay.numbers.length === 0) {
    // The "all controls" view has no numbers: each circle gets its code beside it.
    const r = overlay.sizes.circle_r;
    for (const c of overlay.controls) {
      const label = el("text", {
        x: c.at[0] + r * 1.4,
        y: c.at[1] - r * 1.1,
        "font-size": overlay.sizes.number_h * 0.9,
        class: "code",
      }, body);
      label.textContent = c.code;
    }
  }
}

// --- Findings on the map ---------------------------------------------------------------------------------------------
// A ring around each control with a finding, a thick dashed line along each leg, and a small sign for the
// severity at the place. The signs differ in shape (cross in a circle, triangle, letter i in a circle), so the
// colour is not the only thing that tells them apart. A gap outside the rule range puts its sign at the
// number box. The layer takes no pointer events: the map below stays clickable.

const GAP_RULE = "wkb2026.number.gap";

function sign(severity, at, size, width, parent) {
  const group = el("g", { class: `finding-sign sev-${severity}`, "stroke-width": width, fill: "none" }, parent);
  const [x, y] = at;
  if (severity === "error") {
    el("circle", { cx: x, cy: y, r: size }, group);
    const d = size * 0.5;
    el("path", { d: `M${x - d},${y - d}L${x + d},${y + d}M${x - d},${y + d}L${x + d},${y - d}` }, group);
  } else if (severity === "warning") {
    const h = size * 1.2;
    el("path", { d: `M${x},${y - h}L${x + h},${y + h * 0.8}L${x - h},${y + h * 0.8}Z` }, group);
    el("path", { d: `M${x},${y - h * 0.3}V${y + h * 0.25}M${x},${y + h * 0.5}V${y + h * 0.55}` }, group);
  } else {
    el("circle", { cx: x, cy: y, r: size }, group);
    el("path", { d: `M${x},${y - size * 0.15}V${y + size * 0.5}M${x},${y - size * 0.5}V${y - size * 0.45}` }, group);
  }
  return group;
}

function middleOf(points) {
  return points[Math.floor((points.length - 1) / 2)];
}

// Draws `findings` (the open ones of api/check) into `layer` over `overlay` (api/overlay of the drawn course, or
// of all controls). `course` names the course drawn, or null.
export function drawFindings(layer, overlay, findings, course) {
  layer.replaceChildren();
  if (!overlay || !findings?.length) return;
  const r = overlay.sizes.circle_r;
  const w = overlay.sizes.line * 1.2;
  const crowd = new Map();
  const next = (key) => {
    const n = crowd.get(key) ?? 0;
    crowd.set(key, n + 1);
    return n;
  };
  const place = (code) =>
    [...overlay.controls, ...overlay.starts, ...overlay.finishes].find((c) => String(c.code ?? c.id) === String(code));
  const ring = (code, severity) => {
    const c = place(code);
    if (!c) return;
    const n = next(`c:${code}`);
    el("circle", { cx: c.at[0], cy: c.at[1], r: r * (1.7 + 0.3 * n), class: `finding-ring sev-${severity}`, "stroke-width": w, fill: "none" }, layer);
    sign(severity, [c.at[0] + r * (1.9 + 0.3 * n), c.at[1] - r * (1.9 + 0.3 * n)], r * 0.75, w * 0.9, layer);
  };
  const onNumber = (box, severity) => {
    const n = next(`n:${box.index}`);
    el("rect", {
      x: box.centre[0] - box.w / 2 - w, y: box.centre[1] - box.h / 2 - w, width: box.w + 2 * w, height: box.h + 2 * w,
      class: `finding-ring sev-${severity}`, "stroke-width": w, fill: "none",
    }, layer);
    sign(severity, [box.centre[0] + box.w / 2 + r * (0.7 + 0.9 * n), box.centre[1] - box.h / 2 - r * 0.3], r * 0.75, w * 0.9, layer);
  };
  const leg = (after, severity) => {
    const l = overlay.legs.find((x) => x.after === after);
    if (!l) return;
    const n = next(`l:${after}`);
    // A leg shorter than the two circles has nothing left to draw: the marker then follows the whole leg.
    const line = l.drawn.length > 1 ? l.drawn : l.points;
    el("polyline", {
      points: pointList(line), fill: "none", class: `finding-leg sev-${severity}`,
      "stroke-width": overlay.sizes.line * 3, "stroke-dasharray": `${overlay.sizes.line * 5} ${overlay.sizes.line * 3}`,
    }, layer);
    const m = middleOf(line);
    sign(severity, [m[0] + r * 0.9 * n, m[1] - r * 1.2], r * 0.75, w * 0.9, layer);
  };
  for (const f of findings) {
    const loc = f.location;
    const gap = f.rule === GAP_RULE;
    if (loc.kind === "control" || loc.kind === "controls") {
      for (const code of loc.kind === "control" ? [loc.code] : loc.codes) {
        const box = gap ? overlay.numbers.find((n) => n.code === String(code)) : null;
        if (box) onNumber(box, f.severity);
        else ring(code, f.severity);
      }
    } else if ((loc.kind === "leg" || loc.kind === "legs") && loc.course === course) {
      for (const after of loc.kind === "leg" ? [loc.after] : loc.afters) {
        // The gap of an own number is reported at the leg that arrives at the control: its box has index after + 1.
        const box = gap ? overlay.numbers.find((n) => n.index === after + 1) : null;
        if (box) onNumber(box, f.severity);
        else leg(after, f.severity);
      }
    }
  }
}
