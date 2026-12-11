// The reports on the courses: four tabs, one table each (two on the load tab). A tab loads its report when it is opened, so it shows the
// saved state. The numbers are the ones the MCP report tools give; every cell is set with textContent.

import { get, written } from "./api.js";
import { t } from "./texts.js";

const dialog = document.getElementById("reports-dialog");
const tabs = [...dialog.querySelectorAll("[role=tab]")];
const panel = document.getElementById("reports-panel");
const tables = document.getElementById("reports-tables");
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

function table(titles, bodies, caption) {
  const node = document.createElement("table");
  if (caption) node.createCaption().textContent = caption;
  const thead = node.createTHead();
  thead.append(row(titles, "th"));
  for (const cell of thead.rows[0].cells) cell.scope = "col";
  node.append(...bodies);
  return node;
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
  return [table(titles, [body(rows)])];
}

// [0] means that a score course lists the control: it has no order, so there is no number.
const visits = (numbers) => (numbers.length === 1 && numbers[0] === 0 ? "x" : list(numbers));

function crossReference(data) {
  const rows = data.rows.map((r) => row([r.code, ...r.visits.map(visits)]));
  return [table([column("code"), ...data.courses], [body(rows)])];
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
  return [table(titles, groups)];
}

// Controls and legs are named differently, so each has a table of its own.
function load(data) {
  const part = (caption, ids, entries, names) => table(
    [...ids, "courses", "load", "without-load"].map(column),
    [body(entries.map((e) => row([...names(e), list(e.courses), e.load, e.courses_without_load])))],
    t(caption),
  );
  return [
    part("editor-reports-controls", ["code"], data.controls, (e) => [e.code]),
    part("editor-reports-legs", ["from", "to"], data.legs, (e) => [e.from, e.to]),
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
  tables.replaceChildren();
  errorLine.hidden = true;
  let answer;
  try {
    // A field that was edited just before has sent its change; the report is read after it is saved.
    await written();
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
  tables.replaceChildren(...RENDER[tab.dataset.report](answer.data));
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
