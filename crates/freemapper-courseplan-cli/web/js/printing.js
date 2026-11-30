// Printing through freemapper-print (ADR 0104). The server runs print and the layout editor; the page shows what
// they report. Everything the server says is put in with textContent, print's own text included.

import { get, post } from "./api.js";
import { t } from "./texts.js";

let hooks = null;
let running = false;
let available = false;

const printButton = document.getElementById("print-btn");
const layoutButton = document.getElementById("layout-btn");
const dialog = document.getElementById("print-dialog");
const statusLine = document.getElementById("print-status");
const errorLine = document.getElementById("print-error");
const pdfList = document.getElementById("print-pdfs");
const warningList = document.getElementById("print-warnings");
const notes = document.getElementById("print-notes");
const layoutNote = document.getElementById("print-layout-note");
const layoutLink = document.getElementById("print-layout-link");
let hints = null;

export const dialogOpen = () => dialog.open;

// hooks: course() -> the selected individual course or null, busy() -> true while the page may not start a job.
export function bind(h) {
  hooks = h;
  hints = [printButton.title, layoutButton.title];
  printButton.addEventListener("click", runPrint);
  layoutButton.addEventListener("click", openLayoutEditor);
  document.getElementById("print-close").addEventListener("click", () => dialog.close());
  refreshStatus();
}

// The buttons stay off, with the reason as their title, while freemapper-print cannot be used.
async function refreshStatus() {
  let answer;
  try {
    answer = await get("api/print/status");
  } catch {
    return;
  }
  available = answer.ok && answer.data?.available === true;
  const reason = typeof answer.data?.reason === "string" ? answer.data.reason : t("editor-print-unavailable");
  [printButton, layoutButton].forEach((button, i) => {
    button.disabled = !available;
    button.title = available ? (hints[i] ?? "") : reason;
  });
}

function reset() {
  errorLine.hidden = true;
  errorLine.textContent = "";
  pdfList.replaceChildren();
  warningList.replaceChildren();
  notes.hidden = true;
  notes.textContent = "";
  layoutNote.hidden = true;
}

function fail(words) {
  errorLine.textContent = words;
  errorLine.hidden = false;
}

function item(words) {
  const li = document.createElement("li");
  li.textContent = words;
  return li;
}

function words(answer, fallback) {
  const data = answer.data;
  return (typeof data === "string" ? data : data?.error) || fallback;
}

export async function runPrint() {
  if (running || !available || document.getElementById("print-btn").inert) return;
  running = true;
  reset();
  statusLine.textContent = t("editor-print-running");
  if (!dialog.open) dialog.showModal();
  let answer;
  try {
    answer = await post("api/print", { course: hooks.course() });
  } catch {
    answer = { ok: false, status: 0, data: t("editor-status-lost") };
  }
  running = false;
  if (!answer.ok) {
    statusLine.textContent = "";
    fail(words(answer, t("editor-print-failed")));
    if (answer.status === 424) refreshStatus();
    return;
  }
  const data = answer.data;
  const pdfs = Array.isArray(data.pdfs) ? data.pdfs : [];
  statusLine.textContent = `${t("editor-print-done")} ${pdfs.length}`;
  for (const pdf of pdfs) pdfList.append(item(String(pdf)));
  for (const warning of Array.isArray(data.warnings) ? data.warnings : []) warningList.append(item(String(warning)));
  for (const skipped of Array.isArray(data.skipped) ? data.skipped : []) {
    warningList.append(item(`${skipped.course}: ${skipped.kind}`));
  }
  if (typeof data.notes === "string" && data.notes !== "") {
    notes.textContent = data.notes;
    notes.hidden = false;
  }
  if (data.exit !== 0) fail(`${t("editor-print-failed")} (${data.exit})`);
}

// Only the address print reports for its own editor is ever opened.
const ADDRESS = /^http:\/\/127\.0\.0\.1:\d{1,5}\/[A-Za-z0-9_-]+\/$/;

export async function openLayoutEditor() {
  if (running || !available || layoutButton.inert) return;
  running = true;
  reset();
  statusLine.textContent = t("editor-print-layout-starting");
  if (!dialog.open) dialog.showModal();
  let answer;
  try {
    answer = await post("api/print/layout-editor");
  } catch {
    answer = { ok: false, status: 0, data: t("editor-status-lost") };
  }
  running = false;
  statusLine.textContent = "";
  if (!answer.ok || typeof answer.data?.url !== "string" || !ADDRESS.test(answer.data.url)) {
    fail(words(answer, t("editor-print-failed")));
    if (answer.status === 424) refreshStatus();
    return;
  }
  const url = answer.data.url;
  statusLine.textContent = t("editor-print-layout-open");
  layoutLink.textContent = url;
  layoutLink.href = url;
  layoutNote.hidden = false;
  window.open(url, "_blank", "noopener");
}
