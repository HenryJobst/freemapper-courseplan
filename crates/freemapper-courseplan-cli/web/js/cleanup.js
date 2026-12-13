// Remove unused controls and number the controls automatically (ADR 0114). Both open one dialog that first shows a dry
// run (the operation with dry_run: true writes nothing and records no undo step) and then applies it as one operation.
// Everything the server says goes in as textContent.

import { t } from "./texts.js";

const menu = document.querySelector(".menu");
const dialog = document.getElementById("cleanup-dialog");
const intro = document.getElementById("cleanup-intro");
const options = document.getElementById("cleanup-options");
const start = document.getElementById("cleanup-start");
const keep = document.getElementById("cleanup-keep-invertible");
const list = document.getElementById("cleanup-list");
const none = document.getElementById("cleanup-none");
const apply = document.getElementById("cleanup-apply");

let hooks = null;
// "prune" or "renumber" while the dialog is open.
let kind = null;
// The options of the last preview; a change event that leaves them as they were (the field loses focus when the
// button is pressed) asks for no new preview.
let shown = "";
// Counts the previews, so that a late answer for an earlier one is dropped.
let ticket = 0;

export const dialogOpen = () => dialog.open;

const TOOLS = { prune: "remove_unused_controls", renumber: "renumber_controls" };

// A start the server takes: a whole number from 0 up. Anything else falls back to the default.
function startValue() {
  const text = start.value.trim();
  return /^\d{1,9}$/.test(text) ? Number(text) : null;
}

function body(dryRun) {
  const body = { dry_run: dryRun };
  if (kind === "renumber") {
    const first = startValue();
    if (first !== null) body.start = first;
    if (keep.checked) body.keep_invertible = true;
  }
  return body;
}

function lines(answer) {
  if (kind === "prune") return answer.result.removed.map((code) => code);
  return answer.result.changes.map((c) => t("editor-cleanup-change").replace("%FROM%", c.from).replace("%TO%", c.to));
}

async function preview(again = false) {
  const wanted = JSON.stringify(body(true));
  if (again && wanted === shown) return;
  shown = wanted;
  const mine = ++ticket;
  apply.disabled = true;
  const answer = await hooks.runOp(TOOLS[kind], body(true));
  if (mine !== ticket || !dialog.open) return;
  if (!answer) {
    // The banner says why.
    dialog.close();
    return;
  }
  const items = lines(answer);
  list.replaceChildren(...items.map((text) => {
    const li = document.createElement("li");
    li.textContent = text;
    return li;
  }));
  list.hidden = items.length === 0;
  none.hidden = items.length > 0;
  apply.disabled = items.length === 0;
}

function open(which) {
  menu.open = false;
  kind = which;
  intro.textContent = t(`editor-cleanup-${which}-intro`);
  document.getElementById("cleanup-title").textContent = t(`editor-cleanup-${which}-title`);
  none.textContent = t(`editor-cleanup-${which}-none`);
  apply.textContent = t(`editor-cleanup-${which}-apply`);
  options.hidden = which !== "renumber";
  start.value = "31";
  keep.checked = false;
  list.replaceChildren();
  list.hidden = true;
  none.hidden = true;
  dialog.showModal();
  preview();
}

async function run() {
  const which = kind;
  apply.disabled = true;
  ticket += 1;
  const answer = await hooks.runOp(TOOLS[which], body(false));
  dialog.close();
  if (answer) hooks.say(which === "prune" ? "editor-status-pruned" : "editor-status-renumbered");
}

// hooks: runOp(tool, body) -> { result } or null, say(id).
export function bind(h) {
  hooks = h;
  document.getElementById("menu-prune").addEventListener("click", () => open("prune"));
  document.getElementById("menu-renumber").addEventListener("click", () => open("renumber"));
  start.addEventListener("change", () => preview(true));
  keep.addEventListener("change", () => preview(true));
  apply.addEventListener("click", run);
  document.getElementById("cleanup-cancel").addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => {
    // The event comes after the call to close(); a dialog that was opened again in between keeps its state.
    if (dialog.open) return;
    ticket += 1;
    kind = null;
    if (document.querySelector("dialog[open]") === null) menu.querySelector("summary")?.focus();
  });
}
