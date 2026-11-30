// The start page (ADR 0106): the projects opened lately and a browser for folders, maps and projects. The
// server answers names and kinds only; everything it says is put in with textContent.

import { get, post } from "./api.js";
import { loadTexts, t } from "./texts.js";

const recentList = document.getElementById("start-recent");
const recentNone = document.getElementById("start-recent-none");
const list = document.getElementById("start-list");
const dirLabel = document.getElementById("start-dir");
const up = document.getElementById("start-up");
const empty = document.getElementById("start-empty");
const cut = document.getElementById("start-cut");
const errorLine = document.getElementById("start-error");
const statusLine = document.getElementById("start-status");
let parent = null;
let busy = false;

function fail(words) {
  errorLine.textContent = words;
  errorLine.hidden = false;
}

function clearError() {
  errorLine.hidden = true;
  errorLine.textContent = "";
}

function words(answer) {
  const data = answer.data;
  return (typeof data === "string" ? data : data?.error) || t("editor-start-error-generic");
}

function entry(label, kindText, onClick) {
  const li = document.createElement("li");
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = label;
  button.addEventListener("click", onClick);
  li.append(button);
  if (kindText) {
    const kind = document.createElement("span");
    kind.className = "start-kind";
    kind.textContent = ` ${kindText}`;
    li.append(kind);
  }
  return li;
}

// Opens a map or a project: the server starts the editor and names its address, and this tab goes there.
async function open(path) {
  if (busy) return;
  busy = true;
  clearError();
  statusLine.textContent = t("editor-start-opening");
  let answer;
  try {
    answer = await post("api/start/open", { path });
  } catch {
    answer = { ok: false, data: t("editor-status-lost") };
  }
  busy = false;
  if (!answer.ok || typeof answer.data?.url !== "string") {
    statusLine.textContent = "";
    fail(words(answer));
    return;
  }
  window.location.assign(answer.data.url);
}

async function browse(dir) {
  clearError();
  const query = dir ? `?dir=${encodeURIComponent(dir)}` : "";
  let answer;
  try {
    answer = await get(`api/start/browse${query}`);
  } catch {
    fail(t("editor-status-lost"));
    return;
  }
  if (!answer.ok) {
    fail(words(answer));
    return;
  }
  const listing = answer.data;
  dirLabel.textContent = listing.dir;
  parent = listing.parent;
  up.disabled = parent === null;
  list.replaceChildren();
  for (const item of listing.entries) {
    if (item.kind === "folder") {
      list.append(entry(`${item.name}/`, "", () => browse(item.path)));
    } else {
      const kind = t(item.kind === "map" ? "editor-start-kind-map" : "editor-start-kind-project");
      list.append(entry(item.name, kind, () => open(item.path)));
    }
  }
  empty.hidden = listing.entries.length > 0;
  cut.hidden = listing.cut !== true;
}

async function start() {
  await loadTexts();
  up.addEventListener("click", () => parent && browse(parent));
  document.getElementById("start-quit").addEventListener("click", async () => {
    await post("api/quit").catch(() => {});
    statusLine.textContent = t("editor-start-closed");
  });
  const state = await get("api/start/state");
  const recent = state.ok && Array.isArray(state.data.recent) ? state.data.recent : [];
  for (const item of recent) recentList.append(entry(item.name ?? item.path, item.path, () => open(item.path)));
  recentNone.hidden = recent.length > 0;
  await browse(state.ok ? state.data.home : null);
}

start();
