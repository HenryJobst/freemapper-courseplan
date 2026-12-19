// The punch pattern of a control and the punch card of the event (ADR 0135). Bodies are plain objects of the MCP
// tools set_punch_pattern and set_punch_card.

import { t } from "./texts.js";

export const MAX_SIZE = 32;
export const DEFAULT_SIZE = 7;
export const MAX_CARD = 16;

// The dots of a pattern (rows of 0 and 1) as an array of rows of booleans.
export function dotsOf(rows) {
  return (rows ?? []).map((row) => [...row].map((c) => c === "1"));
}

// A grid of `size` rows with the dots of `old` kept where they still fit.
export function resized(old, size) {
  return Array.from({ length: size }, (_, y) => Array.from({ length: size }, (_, x) => !!old[y]?.[x]));
}

// The body of set_punch_pattern from the grid.
export function patternBody(code, grid) {
  return { code, rows: grid.map((row) => row.map((d) => (d ? "1" : "0")).join("")) };
}

// The body of set_punch_card from the form values: "" leaves a value alone, "true" and "false" set a flag.
export function cardBody(fields) {
  const body = {};
  for (const key of ["rows", "columns"]) {
    const n = Number.parseInt(fields[key], 10);
    if (Number.isInteger(n)) body[key] = n;
  }
  for (const key of ["left_to_right", "top_to_bottom"]) {
    if (fields[key] === "true") body[key] = true;
    if (fields[key] === "false") body[key] = false;
  }
  return body;
}

function fieldset(host, id, headingId) {
  const group = document.createElement("fieldset");
  group.className = "punch";
  group.id = id;
  const legend = document.createElement("legend");
  legend.textContent = t(headingId);
  group.append(legend);
  host.append(group);
  return group;
}

function button(group, id, textId, onClick) {
  const b = document.createElement("button");
  b.type = "button";
  b.id = id;
  b.textContent = t(textId);
  b.addEventListener("click", onClick);
  group.append(b);
  return b;
}

function numberField(group, id, labelId, value, max) {
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(labelId);
  const input = document.createElement("input");
  input.type = "number";
  input.id = id;
  input.min = "1";
  input.max = String(max);
  input.value = value ?? "";
  group.append(label, input);
  return input;
}

// The dot grid of a control: `rows` is its pattern (or none), `actions.setPunchPattern(body)` sends a change.
export function patternPanel(host, code, rows, actions) {
  const group = fieldset(host, "punch-pattern", "editor-punch-heading");
  let grid = rows ? dotsOf(rows) : [];
  const size = numberField(group, "punch-size", "editor-punch-size", rows ? rows.length : DEFAULT_SIZE, MAX_SIZE);
  const board = document.createElement("div");
  board.id = "punch-grid";
  group.append(board);
  const draw = () => {
    board.replaceChildren();
    board.style.setProperty("--punch-size", String(grid.length));
    grid.forEach((row, y) =>
      row.forEach((on, x) => {
        const dot = document.createElement("button");
        dot.type = "button";
        dot.className = on ? "punch-dot on" : "punch-dot";
        dot.dataset.x = String(x);
        dot.dataset.y = String(y);
        dot.setAttribute("aria-pressed", String(on));
        dot.addEventListener("click", () => {
          grid[y][x] = !grid[y][x];
          draw();
        });
        board.append(dot);
      }),
    );
  };
  const resize = () => {
    const n = Math.min(MAX_SIZE, Math.max(1, Number.parseInt(size.value, 10) || DEFAULT_SIZE));
    grid = resized(grid, n);
    draw();
  };
  size.addEventListener("change", resize);
  if (grid.length === 0) grid = resized([], DEFAULT_SIZE);
  draw();
  button(group, "punch-apply", "editor-prop-text-apply", () => actions.setPunchPattern(patternBody(code, grid)));
  button(group, "punch-clear", "editor-punch-clear", () => actions.setPunchPattern({ code, clear: true }));
}

function flagSelect(group, id, labelId, value) {
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(labelId);
  const select = document.createElement("select");
  select.id = id;
  for (const [v, text] of [["", t("editor-punch-card-unset")], ["true", t("editor-punch-card-yes")], ["false", t("editor-punch-card-no")]]) {
    const option = document.createElement("option");
    option.value = v;
    option.textContent = text;
    select.append(option);
  }
  select.value = value == null ? "" : String(value);
  group.append(label, select);
  return select;
}

// The form of the punch card in the event settings.
export function cardPanel(host, card, actions) {
  const group = fieldset(host, "punch-card", "editor-punch-card-heading");
  const rows = numberField(group, "punch-card-rows", "editor-punch-card-rows", card?.rows, MAX_CARD);
  const columns = numberField(group, "punch-card-columns", "editor-punch-card-columns", card?.columns, MAX_CARD);
  const ltr = flagSelect(group, "punch-card-ltr", "editor-punch-card-ltr", card?.left_to_right);
  const ttb = flagSelect(group, "punch-card-ttb", "editor-punch-card-ttb", card?.top_to_bottom);
  button(group, "punch-card-apply", "editor-prop-text-apply", () =>
    actions.setPunchCard(
      cardBody({ rows: rows.value, columns: columns.value, left_to_right: ltr.value, top_to_bottom: ttb.value }),
    ),
  );
  button(group, "punch-card-none", "editor-punch-card-none", () => actions.setPunchCard({ none: true }));
}
