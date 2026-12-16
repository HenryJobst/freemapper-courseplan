// The selection of several special objects (ADR 0130): pure helpers; the gestures live in main.js. A selection
// of several objects is { kind: "special", id (the last one picked), ids: [...] } in the page's state.

// `ids` with `id` added, or taken out when it is there.
export function toggle(ids, id) {
  return ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id];
}

// The selection that stands for `ids`: none, one object as before, or several with `ids`.
export function selectionOf(ids) {
  if (ids.length === 0) return null;
  const id = ids[ids.length - 1];
  return ids.length === 1 ? { kind: "special", id } : { kind: "special", id, ids: [...ids] };
}

// The ids a selection holds: all of them, or the one object.
export function idsOf(selection) {
  if (selection?.kind !== "special") return [];
  return selection.ids ?? [selection.id];
}

export function isMulti(selection) {
  return idsOf(selection).length > 1;
}

// The bodies of the operations move_specials, remove_specials and order_special.
export function moveBody(ids, dx, dy) {
  return { ids, dx, dy };
}

export function removeBody(ids) {
  return { ids };
}

export function orderBody(id, where) {
  return where === "front" ? { id, front: true } : { id, back: true };
}
