// Map exchange and map issue points (ADR 0129). The panels only collect a choice; every gesture is one operation
// (`set_map_exchange`, `set_map_issue`) through the actions of the page.

import { t } from "./texts.js";

// The point half way along a polyline of [x, y] points, as { x, y }: a new exchange or issue point goes there.
export function middleOf(points) {
  const lengths = points.slice(1).map((p, i) => Math.hypot(p[0] - points[i][0], p[1] - points[i][1]));
  let rest = lengths.reduce((a, b) => a + b, 0) / 2;
  for (let i = 0; i < lengths.length; i++) {
    if (rest <= lengths[i] || i === lengths.length - 1) {
      const u = lengths[i] === 0 ? 0 : rest / lengths[i];
      const [a, b] = [points[i], points[i + 1]];
      return { x: a[0] + (b[0] - a[0]) * u, y: a[1] + (b[1] - a[1]) * u };
    }
    rest -= lengths[i];
  }
  return { x: points[0][0], y: points[0][1] };
}

// The body of the operation that adds a point on the leg `after` (0 is the leg from the start): `after` counts the
// stops of the course from 1, like `set_leg`.
export function addBody(course, after, at, flip = false) {
  const place = after === 0 ? { from_start: true } : { after };
  return { name: course, ...place, at, ...(flip ? { flip: true } : {}) };
}

// The body that marks, unmarks or removes the stop with the 0-based `index` the overlay gives.
export function stopBody(course, index, change) {
  return { name: course, after: index + 1, ...change };
}

function button(id, labelId, onClick) {
  const node = document.createElement("button");
  node.type = "button";
  node.id = id;
  node.textContent = t(labelId);
  node.addEventListener("click", onClick);
  return node;
}

function checkbox(id, labelId, checked, onChange) {
  const label = document.createElement("label");
  const box = document.createElement("input");
  box.type = "checkbox";
  box.id = id;
  box.checked = checked;
  box.addEventListener("change", () => onChange(box.checked));
  label.append(box, ` ${t(labelId)}`);
  return { label, box };
}

// The buttons of a selected leg: a map exchange or a map issue point in the middle of it.
export function legPanel(host, leg, actions) {
  const group = document.createElement("div");
  group.className = "passage-panel";
  group.append(
    button("prop-add-exchange", "editor-prop-exchange-add", () => actions.addPassage("exchange", leg.after)),
    button("prop-add-issue", "editor-prop-issue-add", () => actions.addPassage("issue", leg.after)),
  );
  host.append(group);
}

// A stop of the drawn course: `drawn` is its overlay control (`index`, `exchange`, `flip`), `kind` its control kind.
export function stopPanel(host, kind, drawn, actions) {
  if (drawn?.index == null) return;
  const group = document.createElement("div");
  group.className = "passage-panel";
  if (kind === "map_issue") {
    group.append(button("prop-remove-issue", "editor-prop-issue-remove", () => actions.removeIssue(drawn.index)));
  } else if (kind === "map_exchange") {
    const flip = checkbox("prop-exchange-flip", "editor-prop-exchange-flip", drawn.flip === true, (on) =>
      actions.setExchange(drawn.index, { flip: on }));
    group.append(flip.label, button("prop-remove-exchange", "editor-prop-exchange-remove", () => actions.setExchange(drawn.index, { remove: true })));
  } else if (kind === "control" || kind == null) {
    const flip = checkbox("prop-exchange-flip", "editor-prop-exchange-flip", drawn.flip === true, (on) =>
      actions.setExchange(drawn.index, { flip: on }));
    flip.box.disabled = drawn.exchange !== true;
    const mark = checkbox("prop-exchange-mark", "editor-prop-exchange-mark", drawn.exchange === true, (on) =>
      actions.setExchange(drawn.index, on ? { flip: false } : { unmark: true }));
    group.append(mark.label, flip.label);
  } else {
    return;
  }
  host.append(group);
}
