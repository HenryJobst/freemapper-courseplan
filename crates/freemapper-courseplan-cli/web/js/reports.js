// The reports on the courses: four tabs, one table each. A tab loads its report when it is opened, so it shows the
// saved state. The numbers are the ones the MCP report tools give; every cell is set with textContent.

import { get } from "./api.js";
import { t } from "./texts.js";

const dialog = document.getElementById("reports-dialog");
const tabs = [...dialog.querySelectorAll("[role=tab]")];
const panel = document.getElementById("reports-panel");
const table = document.getElementById("reports-table");
const errorLine = document.getElementById("reports-error");
// Counts the loads, so that a late answer for an earlier tab is dropped.
let latest = 0;

export const dialogOpen = () => dialog.open;

const text = (value) => (value === null || value === undefined ? "" : String(value));
const list = (value) => value.join(", ");
const column = (id) => t(`editor-reports-col-${id}`);

function row(cells, tag = "td") {
  const tr = document.createElement("tr");
  for (const content of cells) {
    const cell = document.createElement(tag);
    cell.textContent = text(content);
    tr.append(cell);
  }
  return tr;
}

// A row that heads a group of rows, across the whole table.
function heading(title, width) {
  const tr = row([title], "th");
  tr.firstChild.colSpan = width;
  tr.firstChild.scope = "colgroup";
  return tr;
}

function head(titles) {
  const thead = document.createElement("thead");
  const tr = row(titles, "th");
  for (const cell of tr.children) cell.scope = "col";
  thead.append(tr);
  return thead;
}

function body(rows) {
  const tbody = document.createElement("tbody");
  tbody.append(...rows);
  return tbody;
}

function courses(data) {
  const titles = ["name", "kind", "controls", "length", "climb", "load", "classes"].map(column);
  const rows = data.courses.map((c) => row([
    c.name,
    t(c.score ? "editor-reports-kind-score" : "editor-reports-kind-individual"),
    c.controls,
    c.length_m,
    c.climb_m,
    c.load,
    list(c.classes),
  ]));
  return [head(titles), body(rows)];
}

// [0] means that a score course lists the control: it has no order, so there is no number.
const visits = (numbers) => (numbers.length === 1 && numbers[0] === 0 ? "x" : list(numbers));

function crossReference(data) {
  const rows = data.rows.map((r) => row([r.code, ...r.visits.map(visits)]));
  return [head([column("code"), ...data.courses]), body(rows)];
}

function legLengths(data) {
  const titles = ["course", "from", "to", "length"].map(column);
  const groups = data.courses.map((c) => {
    const rows = c.legs.map((leg) => row([c.course, leg.from, leg.to, leg.length_m]));
    for (const [id, value] of [["shortest", c.min_m], ["longest", c.max_m], ["mean", c.mean_m]]) {
      if (value === null) continue;
      const tr = row([c.course, t(`editor-reports-${id}`), value]);
      tr.children[1].colSpan = 2;
      tr.className = "reports-summary";
      rows.push(tr);
    }
    return body(rows);
  });
  return [head(titles), ...groups];
}

function load(data) {
  const titles = ["from", "to", "courses", "load", "without-load"].map(column);
  const entry = (from, to, e) => row([from, to, list(e.courses), e.load, e.courses_without_load]);
  const group = (id, rows) => (rows.length > 0 ? [body([heading(t(id), titles.length), ...rows])] : []);
  return [
    head(titles),
    ...group("editor-reports-controls", data.controls.map((e) => entry(e.code, "", e))),
    ...group("editor-reports-legs", data.legs.map((e) => entry(e.from, e.to, e))),
  ];
}

const RENDER = { courses, "cross-reference": crossReference, "leg-lengths": legLengths, load };

async function show(tab) {
  const mine = ++latest;
  for (const other of tabs) {
    other.setAttribute("aria-selected", String(other === tab));
    other.tabIndex = other === tab ? 0 : -1;
  }
  panel.setAttribute("aria-labelledby", tab.id);
  panel.setAttribute("aria-busy", "true");
  table.replaceChildren();
  errorLine.hidden = true;
  let answer;
  try {
    answer = await get(`api/report/${tab.dataset.report}`);
  } catch {
    answer = { ok: false, data: t("editor-status-lost") };
  }
  if (mine !== latest) return;
  panel.removeAttribute("aria-busy");
  if (!answer.ok) {
    errorLine.textContent = typeof answer.data === "string" && answer.data ? answer.data : t("editor-reports-failed");
    errorLine.hidden = false;
    return;
  }
  table.replaceChildren(...RENDER[tab.dataset.report](answer.data));
}

export function bind() {
  document.getElementById("reports-btn").addEventListener("click", () => {
    dialog.showModal();
    show(tabs[0]);
    tabs[0].focus();
  });
  document.getElementById("reports-close").addEventListener("click", () => dialog.close());
  for (const [index, tab] of tabs.entries()) {
    tab.addEventListener("click", () => show(tab));
    tab.addEventListener("keydown", (evt) => {
      const step = { ArrowLeft: -1, ArrowRight: 1 }[evt.key];
      if (!step) return;
      evt.preventDefault();
      const next = tabs[(index + step + tabs.length) % tabs.length];
      next.focus();
      show(next);
    });
  }
}
