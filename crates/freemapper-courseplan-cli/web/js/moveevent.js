// Move, scale and rotate the whole event (ADR 0127). The dialog asks the operation transform_event with dry_run: true
// whenever a field changes (that writes nothing and records no undo step) and applies it as one operation.
// Everything the server says goes in as textContent.

import { t } from "./texts.js";

const menu = document.querySelector(".menu");
const dialog = document.getElementById("transform-dialog");
const fields = {
  dx: document.getElementById("transform-dx"),
  dy: document.getElementById("transform-dy"),
  scale: document.getElementById("transform-scale"),
  rotate: document.getElementById("transform-rotate"),
  px: document.getElementById("transform-pivot-x"),
  py: document.getElementById("transform-pivot-y"),
};
const result = document.getElementById("transform-result");
const apply = document.getElementById("transform-apply");

let hooks = null;
// The body of the last preview; a change event that leaves it as it was asks for no new preview.
let shown = "";
// Counts the previews, so that a late answer for an earlier one is dropped.
let ticket = 0;

export const dialogOpen = () => dialog.open;

// A number the server takes, or null for an empty or unreadable field.
function number(field) {
  const text = field.value.trim().replace(",", ".");
  if (text === "") return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : NaN;
}

// The request body from the fields, or null when a field holds something that is no number.
function body(dryRun) {
  const out = { dry_run: dryRun };
  const read = (key, field) => {
    const value = number(field);
    if (value === null) return true;
    if (Number.isNaN(value)) return false;
    out[key] = value;
    return true;
  };
  if (!read("dx", fields.dx) || !read("dy", fields.dy) || !read("scale", fields.scale) || !read("rotate_deg", fields.rotate)) {
    return null;
  }
  const px = number(fields.px);
  const py = number(fields.py);
  if (Number.isNaN(px) || Number.isNaN(py) || (px === null) !== (py === null)) return null;
  if (px !== null) out.pivot = { x: px, y: py };
  return out;
}

function show(text, ok) {
  result.textContent = text;
  apply.disabled = !ok;
}

const point = (p) => `${p.x}, ${p.y}`;

async function preview(again = false) {
  const request = body(true);
  const wanted = JSON.stringify(request);
  if (again && wanted === shown) return;
  shown = wanted;
  const mine = ++ticket;
  apply.disabled = true;
  if (request === null) return show(t("editor-transform-bad-number"), false);
  const changes = ["dx", "dy", "scale", "rotate_deg"].some((key) => key in request);
  if (!changes) return show(t("editor-transform-nothing"), false);
  const answer = await hooks.runOp("transform_event", request);
  if (mine !== ticket || !dialog.open) return;
  if (!answer) return show(t("editor-transform-refused"), false);
  const r = answer.result;
  show(
    t("editor-transform-preview")
      .replace("%CONTROLS%", r.controls)
      .replace("%SPECIALS%", r.specials)
      .replace("%MIN%", point(r.extent.min))
      .replace("%MAX%", point(r.extent.max)),
    true,
  );
}

function open() {
  menu.open = false;
  for (const field of Object.values(fields)) field.value = "";
  fields.scale.value = "1";
  show("", false);
  shown = "";
  dialog.showModal();
}

async function run() {
  const request = body(false);
  if (request === null) return;
  apply.disabled = true;
  ticket += 1;
  const answer = await hooks.runOp("transform_event", request);
  dialog.close();
  if (answer) hooks.say("editor-status-transformed");
}

// hooks: runOp(tool, body) -> { result } or null, say(id).
export function bind(h) {
  hooks = h;
  document.getElementById("menu-transform").addEventListener("click", open);
  for (const field of Object.values(fields)) field.addEventListener("change", () => preview(true));
  apply.addEventListener("click", run);
  document.getElementById("transform-cancel").addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => {
    if (dialog.open) return;
    ticket += 1;
    if (document.querySelector("dialog[open]") === null) menu.querySelector("summary")?.focus();
  });
}
