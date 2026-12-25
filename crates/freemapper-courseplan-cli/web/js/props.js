// Properties of the selection. Values are put in with textContent or an input's value only.
// A control's position and code and a course's name are editable; the kind is shown as it is.

import { kindLabel } from "./overlay.js";
import { t } from "./texts.js";
import { legLabel } from "./course.js";
import * as numbers from "./numbers.js";
import * as describe from "./describe.js";
import * as score from "./score.js";
import * as forks from "./forks.js";
import * as transform from "./transform.js";
import * as passage from "./passage.js";
import * as sheet from "./sheet.js";
import * as appearance from "./appearance.js";
import * as punch from "./punch.js";
import * as specialsBody from "./specials.js";
import { idsOf, isMulti } from "./selection.js";
import { canTurn, hasLineLook } from "./specials.js";
import {
  MAX_NAME_CHARS, nameProblem, courseFields, courseDataFields, stopList, courseDuplicateButton, courseRemoveButton, classPanel, eventPanel,
} from "./course.js";

export { nameProblem };

let wantFocus = null;

// The element with this id gets the focus when the properties are built next (a moved stop keeps it).
export function focusAfter(id) {
  wantFocus = id;
}

function mm(p) {
  return `${p[0].toFixed(2)}; ${p[1].toFixed(2)} mm`;
}

function row(list, labelId, value) {
  const term = document.createElement("dt");
  term.textContent = t(labelId);
  const detail = document.createElement("dd");
  detail.textContent = value === null || value === undefined || value === "" ? t("editor-none") : String(value);
  list.append(term, detail);
}

function specialPosition(s) {
  return s.map_mm ?? s.points?.[0] ?? s.polygon?.[0] ?? s.from ?? null;
}

const MAX_CODE_CHARS = 64;

// A text field for the code of a control or the name of a course. A refused text shows `errorId`'s message at
// the field; a good one different from `value` is passed to commit(text). Returns the message element.
function nameField(list, { id, labelId, value, limit, others, errorId, commit }) {
  const term = document.createElement("dt");
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(labelId);
  term.append(label);
  const detail = document.createElement("dd");
  const input = document.createElement("input");
  input.id = id;
  input.type = "text";
  input.autocomplete = "off";
  input.value = value;
  detail.append(input);
  list.append(term, detail);
  const error = document.createElement("p");
  error.id = `${id}-error`;
  error.className = "field-error";
  error.hidden = true;
  error.textContent = t(errorId);
  input.setAttribute("aria-describedby", error.id);
  input.addEventListener("input", () => {
    input.dataset.dirty = "1";
  });
  input.addEventListener("change", () => {
    delete input.dataset.dirty;
    const bad = nameProblem(input.value, limit, others);
    input.setAttribute("aria-invalid", String(bad));
    error.hidden = !bad;
    if (!bad && input.value !== value) commit(input.value);
  });
  return error;
}

function courseRows(host, list, state, name, actions, overlay) {
  const course = state.event.courses.find((c) => c.name === name);
  if (!course) return;
  const info = state.courses.find((c) => c.name === name);
  const error = nameField(list, {
    id: "prop-name",
    labelId: "editor-prop-name",
    value: course.name,
    limit: MAX_NAME_CHARS,
    others: state.event.courses.map((c) => c.name).filter((n) => n !== name),
    errorId: "editor-error-course-name",
    commit: (to) => actions.renameCourse(name, to),
  });
  host.append(list, error);
  row(list, "editor-prop-kind", t("editor-kind-course"));
  row(list, "editor-prop-length", info?.length_m == null ? null : `${Math.round(info.length_m)} m`);
  // With a length override the length above is the one announced.
  if (info?.length_override_m != null && info.measured_length_m != null) {
    row(list, "editor-prop-length-measured", `${Math.round(info.measured_length_m)} m`);
  }
  row(list, "editor-prop-start", course.start);
  row(list, "editor-prop-finish", course.finish);
  if (course.kind === "score") {
    // A score course has no running order: the Score panel takes the place of the stop list and the numbers.
    courseDataFields(host, course, actions);
    score.panel(host, state, course);
    passage.scorePanel(host, overlay, actions);
    courseDuplicateButton(host, course, actions);
    courseRemoveButton(host, course, actions);
    return;
  }
  if (course.kind === "forked") {
    // A forked course has no running order either: the Forks panel takes the place of the stop list and the numbers.
    // Course data and duplicating belong to individual and score courses.
    forks.panel(host, course, info, state.revision, actions);
    courseRemoveButton(host, course, actions);
    return;
  }
  courseFields(list, state, course, actions);
  courseDataFields(host, course, actions);
  stopList(host, course, actions);
  forks.addForm(host, course, state.revision, actions);
  numbers.panel(host, actions);
  courseDuplicateButton(host, course, actions);
  courseRemoveButton(host, course, actions);
}

// A decimal number in millimetres; a comma counts as the decimal separator. Null when it is not a number.
export function parseMm(text) {
  const s = text.trim().replace(",", ".");
  if (!/^[-+]?(\d+(\.\d+)?|\.\d+)$/.test(s)) return null;
  const value = Number(s);
  return Number.isFinite(value) ? value : null;
}

function shown(value) {
  return String(Math.round(value * 1000) / 1000);
}

function field(list, id, labelId, value) {
  const term = document.createElement("dt");
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(labelId);
  term.append(label);
  const detail = document.createElement("dd");
  const input = document.createElement("input");
  input.id = id;
  input.type = "text";
  input.inputMode = "decimal";
  input.autocomplete = "off";
  // defaultValue keeps the text shown for the file's value, to tell an edited field from an untouched one.
  input.defaultValue = shown(value);
  input.value = input.defaultValue;
  detail.append(input);
  list.append(term, detail);
  return input;
}

// The value of a position field: the exact number from the file while the text is the one shown for it (the
// display is rounded, so editing the other axis must not round this one), else the number typed. Null when the
// text is no number.
export function positionOf(input, exact) {
  return input.value === input.defaultValue ? exact : parseMm(input.value);
}

// Editing X or Y moves the control: actions.move(code, x, y). Something that is no number is refused in the
// field, with a message the field points to.
function positionFields(list, control, actions) {
  const [x, y] = control.map_mm;
  const inputs = [field(list, "prop-x", "editor-prop-x", x), field(list, "prop-y", "editor-prop-y", y)];
  const error = document.createElement("p");
  error.id = "prop-error";
  error.className = "field-error";
  error.hidden = true;
  error.textContent = t("editor-error-number");
  for (const input of inputs) {
    input.setAttribute("aria-describedby", "prop-error");
    // Text typed but not yet committed must survive a reload of the page's data.
    input.addEventListener("input", () => {
      input.dataset.dirty = "1";
    });
    input.addEventListener("change", () => {
      delete input.dataset.dirty;
      const nx = positionOf(inputs[0], x);
      const ny = positionOf(inputs[1], y);
      for (const [i, v] of [[0, nx], [1, ny]]) inputs[i].setAttribute("aria-invalid", String(v === null));
      error.hidden = nx !== null && ny !== null;
      if (nx === null || ny === null) return;
      if (nx !== x || ny !== y) actions.move(String(control.code), nx, ny);
    });
  }
  return error;
}

const degrees = (v) => `${Math.round(v * 100) / 100}\u00b0`;
const millimetres = (v) => `${Math.round(v * 100) / 100} mm`;

// The gaps of a circle or a leg: the list, a button that adds one, and for circles the box that sends a gap to the
// other courses of the same scale too. `owner` is the overlay's control (with `index`) or leg.
function gapPanel(host, owner, circle, actions) {
  const group = document.createElement("fieldset");
  group.className = "gaps";
  const legend = document.createElement("legend");
  legend.textContent = t("editor-prop-gaps");
  group.append(legend);
  const list = document.createElement("ul");
  list.id = "gap-list";
  const known = owner.gaps ?? [];
  for (const [a, b] of known) {
    const li = document.createElement("li");
    li.textContent = circle ? `${degrees(a)} \u2013 ${degrees(b)}` : `${millimetres(a)} \u2013 ${millimetres(b)}`;
    list.append(li);
  }
  if (known.length === 0) {
    const li = document.createElement("li");
    li.textContent = t("editor-none");
    list.append(li);
  }
  group.append(list);
  const add = document.createElement("button");
  add.type = "button";
  add.id = "gap-add";
  add.textContent = t("editor-gap-add");
  add.addEventListener("click", () => (circle ? actions.addCircleGap(owner.code) : actions.addLegGap(owner.after)));
  group.append(add);
  if (circle) {
    const label = document.createElement("label");
    const box = document.createElement("input");
    box.type = "checkbox";
    box.id = "gap-same-scale";
    box.checked = actions.sameScale();
    box.addEventListener("change", () => actions.setSameScale(box.checked));
    label.append(box, ` ${t("editor-gap-same-scale")}`);
    group.append(label);
  }
  host.append(group);
}

function controlRows(host, list, state, code, actions, overlay) {
  const control = state.event.controls.find((c) => String(c.code) === String(code));
  if (!control) return;
  const codeError = nameField(list, {
    id: "prop-code",
    labelId: "editor-prop-code",
    value: String(control.code),
    limit: MAX_CODE_CHARS,
    // A code that another control has is allowed: the editor asks whether the two controls swap their codes.
    others: [],
    errorId: "editor-error-code",
    commit: (to) => actions.changeCode(String(control.code), to),
  });
  row(list, "editor-prop-kind", kindLabel(control.kind ?? "control"));
  const error = positionFields(list, control, actions);
  const users = state.event.courses
    .filter((c) => forks.visits(c, code) || String(c.map_issue?.code) === String(code))
    .map((c) => c.name);
  row(list, "editor-prop-used-in", users.join(", "));
  host.append(list, codeError, error);
  const remove = document.createElement("button");
  remove.type = "button";
  remove.id = "prop-delete";
  remove.textContent = t("editor-prop-delete");
  remove.addEventListener("click", () => actions.remove());
  host.append(remove);
  // Gaps belong to a stop of a course: the overlay of the drawn course names it (`index`).
  const drawn = overlay?.controls.find((c) => c.code === String(code) && c.index != null);
  const isControl = (control.kind ?? "control") === "control";
  if (drawn && isControl) gapPanel(host, drawn, true, actions);
  if (isControl) punch.patternPanel(host, String(control.code), control.punch, actions);
  if (isControl || (control.kind ?? "control") === "map_exchange") {
    sheet.ownPanel(host, control.sheet, (fields) => actions.setControlText(String(control.code), fields));
  }
  const course = actions.course?.();
  const visits = state.event.courses.find((c) => c.name === course)?.controls;
  if (course && drawn && isControl && visits && visits[drawn.index]) {
    sheet.visitPanel(host, visits[drawn.index], (fields) => actions.setVisitText(course, drawn.index + 1, fields));
  }
  const lead = overlay?.controls.find((c) => c.code === String(code) && c.lead);
  passage.stopPanel(host, control.kind ?? "control", lead ?? drawn, actions);
  // A crossing point has no control description. The map objects at the control sit right after the D picker.
  const nearElements = () => {
    const heading = document.createElement("h4");
    heading.textContent = t("editor-prop-near-heading");
    const near = document.createElement("ul");
    near.id = "near-list";
    near.className = "near";
    return [heading, near];
  };
  const nearList = (after) => after.after(...nearElements());
  if (isControl) {
    describe.panel(host, control, actions, nearList);
  } else {
    host.append(...nearElements());
  }
}

// Lists the map objects of `answer` (api/map/near) in the properties; null leaves the list empty.
export function showNear(host, answer) {
  const list = host.querySelector("#near-list");
  if (!list) return;
  list.replaceChildren();
  const features = answer?.features ?? [];
  if (features.length === 0) {
    const none = document.createElement("li");
    none.textContent = t("editor-prop-near-none");
    list.append(none);
    return;
  }
  for (const f of features) {
    const li = document.createElement("li");
    li.textContent = `${f.symbol_code} (${t(`editor-geometry-${f.kind}`)}) ${f.distance_mm.toFixed(2)} mm`;
    list.append(li);
  }
  if (answer.total > features.length) {
    const more = document.createElement("li");
    more.textContent = "\u2026";
    list.append(more);
  }
}

const PARTS = ["beginning", "end", "middle"];

// What is taped of the leg: nothing, all of it, or a part that starts, ends or sits at one of its bends. A part
// needs a bend; the picker names it, counted from 1.
function flaggingRows(list, selection, leg, actions) {
  const select = (id, labelId) => {
    const term = document.createElement("dt");
    const label = document.createElement("label");
    label.htmlFor = id;
    label.textContent = t(labelId);
    term.append(label);
    const detail = document.createElement("dd");
    const node = document.createElement("select");
    node.id = id;
    detail.append(node);
    list.append(term, detail);
    return node;
  };
  const kind = select("prop-flagging", "editor-prop-flagging");
  for (const value of ["none", "all", ...PARTS]) {
    const option = new Option(t(`editor-flag-${value}`), value);
    option.disabled = PARTS.includes(value) && leg.bends.length === 0;
    kind.append(option);
  }
  kind.value = leg.taped ? "all" : (leg.flag ?? "none");
  const bend = select("prop-flag-bend", "editor-prop-flag-bend");
  leg.bends.forEach((_, i) => bend.append(new Option(String(i + 1), String(i))));
  bend.disabled = !leg.flag;
  if (leg.flag) bend.value = String(leg.flag_bend);
  // A part chosen anew goes to the selected bend, else to the first one.
  const chosen = () => leg.flag_bend ?? (selection.kind === "bend" ? selection.index : 0);
  kind.addEventListener("change", () => actions.setFlagging(leg.after, kind.value, chosen()));
  bend.addEventListener("change", () => actions.setFlagging(leg.after, leg.flag, Number(bend.value)));
}

// A selected leg or bend: the course and the leg, the number of bends and what is taped of it. The length is the
// leg's own (the overlay carries it), not the course's.
function legRows(host, list, state, selection, overlay, actions) {
  const leg = overlay?.legs.find((l) => l.after === selection.after);
  if (!leg) return;
  row(list, "editor-prop-kind", t("editor-leg-word"));
  row(list, "editor-prop-name", selection.course);
  row(list, "editor-leg-word", legLabel(leg.after));
  row(list, "editor-prop-bends", leg.bends.length);
  if (selection.kind === "bend") row(list, "editor-prop-bend", `${selection.index + 1} / ${leg.bends.length}`);
  row(list, "editor-prop-length", leg.length_m == null ? null : `${Math.round(leg.length_m)} m`);
  flaggingRows(list, selection, leg, actions);
  // The list is in the page when the panel is built, so the gaps follow below it.
  host.append(list);
  gapPanel(host, leg, false, actions);
  passage.legPanel(host, leg, overlay, actions);
}

// The words and the size of a text special object, with "Apply": one set_special_text.
function textPanel(host, special, actions) {
  const group = document.createElement("div");
  group.className = "text-panel";
  const field = (id, labelId, input) => {
    const label = document.createElement("label");
    label.htmlFor = id;
    label.textContent = t(labelId);
    input.id = id;
    group.append(label, input);
  };
  const words = document.createElement("textarea");
  words.rows = 2;
  words.maxLength = 200;
  words.value = special.text ?? "";
  field("prop-text", "editor-prop-text", words);
  const size = document.createElement("input");
  size.type = "text";
  size.inputMode = "decimal";
  size.size = 5;
  size.value = String(special.size_mm ?? "");
  field("prop-text-size", "editor-prop-text-size", size);
  const apply = document.createElement("button");
  apply.type = "button";
  apply.id = "prop-text-apply";
  apply.textContent = t("editor-prop-text-apply");
  apply.addEventListener("click", () => actions.setSpecialText(special.id, words.value, size.value));
  group.append(apply);
  host.append(group);
}

// A labelled field in a fieldset: `input` gets the id and a label.
function lookField(group, id, labelId, input) {
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(labelId);
  input.id = id;
  group.append(label, input);
  return input;
}

function textInput(value, size = 6) {
  const input = document.createElement("input");
  input.type = "text";
  input.autocomplete = "off";
  input.size = size;
  input.value = value ?? "";
  return input;
}

function checkbox(group, id, labelId, checked) {
  const label = document.createElement("label");
  const box = document.createElement("input");
  box.type = "checkbox";
  box.id = id;
  box.checked = !!checked;
  label.append(box, ` ${t(labelId)}`);
  group.append(label);
  return box;
}

function colorSelect(current) {
  const select = document.createElement("select");
  const known = ["black", "purple", "lower_purple"];
  const options = [["", "editor-look-color-keep"], ...known.map((c) => [c, `editor-look-color-${c.replaceAll("_", "-")}`])];
  for (const [value, labelId] of options) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = t(labelId);
    select.append(option);
  }
  select.value = typeof current === "string" && known.includes(current) ? current : "";
  return select;
}

const decimal = (input) => numberOf(input.value);

// The look of a text: font, bold, italic, box width and height, colour. One set_text_style.
function textLookPanel(host, special, actions) {
  const style = special.style ?? {};
  const group = document.createElement("fieldset");
  group.className = "look-panel";
  const legend = document.createElement("legend");
  legend.textContent = t("editor-look-text");
  group.append(legend);
  const font = lookField(group, "prop-text-font", "editor-look-font", textInput(style.font, 14));
  const bold = checkbox(group, "prop-text-bold", "editor-look-bold", style.bold);
  const italic = checkbox(group, "prop-text-italic", "editor-look-italic", style.italic);
  const width = lookField(group, "prop-text-box-width", "editor-look-box-width", textInput(style.box_width_mm));
  const height = lookField(group, "prop-text-box-height", "editor-look-box-height", textInput(style.box_height_mm));
  const noBox = checkbox(group, "prop-text-no-box", "editor-look-no-box", false);
  const color = lookField(group, "prop-text-color", "editor-look-color", colorSelect(style.color));
  const apply = document.createElement("button");
  apply.type = "button";
  apply.id = "prop-text-look-apply";
  apply.textContent = t("editor-prop-text-apply");
  apply.addEventListener("click", () => {
    const w = decimal(width);
    const h = decimal(height);
    // A box has both sizes or none; one alone is a mistake the page shows before it asks.
    if (!noBox.checked && Number.isFinite(w) !== Number.isFinite(h)) {
      (Number.isFinite(w) ? height : width).focus();
      return;
    }
    actions.setTextStyle(specialsBody.textStyleBody(special.id, {
      font: font.value.trim(), bold: bold.checked, italic: italic.checked, boxWidth: w, boxHeight: h, noBox: noBox.checked, color: color.value,
    }));
  });
  group.append(apply);
  host.append(group);
}

// The look of a line: kind, colour, width, gap and dash. One set_line_appearance.
function lineLookPanel(host, special, actions) {
  const look = special.appearance ?? {};
  const group = document.createElement("fieldset");
  group.className = "look-panel";
  const legend = document.createElement("legend");
  legend.textContent = t(special.kind === "line" ? "editor-look-line" : "editor-look-outline");
  group.append(legend);
  const kind = document.createElement("select");
  for (const k of ["single", "double", "dashed"]) {
    const option = document.createElement("option");
    option.value = k;
    option.textContent = t(`editor-look-kind-${k}`);
    kind.append(option);
  }
  kind.value = look.kind ?? "single";
  lookField(group, "prop-line-kind", "editor-look-kind", kind);
  const color = lookField(group, "prop-line-color", "editor-look-color", colorSelect(look.color));
  const width = lookField(group, "prop-line-width", "editor-look-width", textInput(look.width_mm));
  const gap = lookField(group, "prop-line-gap", "editor-look-gap", textInput(look.gap_mm));
  const dash = lookField(group, "prop-line-dash", "editor-look-dash", textInput(look.dash_mm));
  const radius = special.kind === "rectangle"
    ? lookField(group, "prop-line-radius", "editor-look-corner-radius", textInput(special.corner_radius_mm ?? 0))
    : null;
  const apply = document.createElement("button");
  apply.type = "button";
  apply.id = "prop-line-look-apply";
  apply.textContent = t("editor-prop-text-apply");
  apply.addEventListener("click", () => {
    actions.setLineAppearance(specialsBody.lineAppearanceBody(special.id, {
      kind: kind.value, color: color.value, width: decimal(width), gap: decimal(gap), dash: decimal(dash),
      radius: radius ? decimal(radius) : Number.NaN,
    }));
  });
  group.append(apply);
  host.append(group);
}

// The number in a field, with a decimal comma allowed; NaN for anything else.
const numberOf = (value) => (String(value).trim() === "" ? Number.NaN : Number(String(value).replace(",", ".")));

// Rotate and stretch of a special object about the centre of its bounding box: numeric fields with buttons, one
// operation each. An object of one point has no centre; its buttons stay off and say why.
function transformPanel(host, special, actions) {
  const points = special.points ?? special.polygon ?? (special.map_mm ? [special.map_mm] : special.from ? [special.from, special.to] : []);
  // An optional crossing turns and stretches about its own position; a box does not turn, a mark does not stretch.
  const pivot = special.kind === "optional_crossing" ? { x: special.map_mm[0], y: special.map_mm[1] } : undefined;
  const extent = !!pivot || transform.canRotateWithoutPivot(points.map((p) => (Array.isArray(p) ? p : [p.x, p.y])));
  const turns = extent && canTurn(special.kind);
  const stretches = extent && special.kind !== "registration_mark";
  const group = document.createElement("fieldset");
  group.className = "transform-panel";
  const legend = document.createElement("legend");
  legend.textContent = t("editor-prop-transform");
  group.append(legend);
  const field = (id, labelId, value) => {
    const label = document.createElement("label");
    label.htmlFor = id;
    label.textContent = t(labelId);
    const input = document.createElement("input");
    input.type = "text";
    input.inputMode = "decimal";
    input.size = 5;
    input.id = id;
    input.value = value;
    input.autocomplete = "off";
    group.append(label, input);
    return input;
  };
  const button = (id, onClick, enabled) => {
    const b = document.createElement("button");
    b.type = "button";
    b.id = id;
    b.textContent = t("editor-prop-text-apply");
    if (!enabled) {
      b.disabled = true;
      b.title = t(extent ? "editor-prop-transform-refused-kind" : "editor-prop-transform-no-extent");
    }
    b.addEventListener("click", onClick);
    group.append(b);
    return b;
  };
  const degrees = field("prop-rotate-degrees", "editor-prop-rotate", "90");
  button("prop-rotate-apply", () => {
    const value = numberOf(degrees.value);
    if (Number.isFinite(value) && value !== 0) actions.rotateSpecial(special.id, value, pivot);
    else degrees.focus();
  }, turns);
  degrees.disabled = !turns;
  const fx = field("prop-stretch-x", "editor-prop-stretch-x", "1");
  const fy = field("prop-stretch-y", "editor-prop-stretch-y", "1");
  const lockLabel = document.createElement("label");
  const lock = document.createElement("input");
  lock.type = "checkbox";
  lock.id = "prop-stretch-lock";
  lock.checked = true;
  lockLabel.append(lock, ` ${t("editor-prop-stretch-lock")}`);
  group.append(lockLabel);
  // With the lock on, the second field follows the first.
  const follow = () => {
    if (lock.checked) fy.value = fx.value;
    fy.disabled = lock.checked;
  };
  fx.addEventListener("input", follow);
  lock.addEventListener("change", follow);
  follow();
  button("prop-stretch-apply", () => {
    const x = numberOf(fx.value);
    const y = lock.checked ? x : numberOf(fy.value);
    if (Number.isFinite(x) && Number.isFinite(y)) actions.stretchSpecial(special.id, x, y, pivot);
    else (Number.isFinite(x) ? fy : fx).focus();
  }, stretches);
  host.append(group);
}

// "Bring to front" and "send to back" of one special object; with a selection of several they are off and say why.
function orderButtons(host, id, actions, enabled) {
  const group = document.createElement("div");
  group.className = "prop-order";
  for (const [where, text] of [["front", "editor-prop-bring-front"], ["back", "editor-prop-send-back"]]) {
    const button = document.createElement("button");
    button.type = "button";
    button.id = `prop-order-${where}`;
    button.textContent = t(text);
    button.disabled = !enabled;
    button.addEventListener("click", () => actions.orderSpecial(id, where));
    group.append(button);
  }
  if (!enabled) {
    const hint = document.createElement("p");
    hint.className = "hint";
    hint.textContent = t("editor-prop-order-one");
    group.append(hint);
  }
  host.append(group);
}

// Several special objects selected: their number, the order buttons (off) and one delete button.
function selectionRows(host, list, selection, actions) {
  row(list, "editor-prop-selection", idsOf(selection).length);
  host.append(list);
  orderButtons(host, selection.id, actions, false);
  const remove = document.createElement("button");
  remove.type = "button";
  remove.id = "prop-delete";
  remove.textContent = t("editor-prop-delete-selection");
  remove.addEventListener("click", () => actions.remove());
  host.append(remove);
}

// A selected special object: id, kind, position, the courses as check boxes (none ticked: all courses; start and
// finish have no course list), rotate and stretch fields and the delete button. Dragging the selected object on the
// map moves it.
function specialRows(host, list, state, id, actions) {
  const special = state.event.specials.find((s) => s.id === id);
  if (!special) return;
  row(list, "editor-prop-id", special.id);
  row(list, "editor-prop-kind", kindLabel(special.kind));
  const at = specialPosition(special);
  row(list, "editor-prop-position", at ? mm(at) : null);
  const count = (special.points ?? special.polygon ?? []).length;
  if (count > 1) row(list, "editor-prop-points", count);
  host.append(list);
  if (special.kind === "optional_crossing") {
    row(list, "editor-prop-orientation", `${special.orientation_deg ?? 0}°`);
    row(list, "editor-prop-stretch", special.stretch ?? 1);
  }
  if (special.kind === "image") row(list, "editor-prop-image", `${special.format}, ${special.data_bytes ?? 0} B`);
  if (special.kind === "descriptions") row(list, "editor-prop-columns", special.columns);
  if (special.kind === "text") textPanel(host, special, actions);
  if (special.kind === "text") textLookPanel(host, special, actions);
  if (hasLineLook(special.kind)) lineLookPanel(host, special, actions);
  transformPanel(host, special, actions);
  if (special.kind !== "start" && special.kind !== "finish") {
    const ticked = special.courses ?? [];
    const group = document.createElement("fieldset");
    group.className = "courses";
    const legend = document.createElement("legend");
    legend.textContent = t("editor-prop-courses");
    group.append(legend);
    state.event.courses.forEach((course, i) => {
      const label = document.createElement("label");
      const box = document.createElement("input");
      box.type = "checkbox";
      box.id = `prop-course-${i}`;
      box.checked = ticked.includes(course.name);
      box.addEventListener("change", () => {
        const names = state.event.courses.map((c, k) => [c.name, k])
          .filter(([, k]) => host.querySelector(`#prop-course-${k}`)?.checked)
          .map(([name]) => name);
        actions.setSpecialCourses(special.id, names);
      });
      label.append(box, ` ${course.name}`);
      group.append(label);
    });
    const hint = document.createElement("p");
    hint.className = "hint";
    hint.textContent = t(ticked.length === 0 ? "editor-prop-courses-all" : "editor-prop-courses-some");
    group.append(hint);
    host.append(group);
  }
  if (special.kind === "start" || special.kind === "finish") {
    sheet.ownPanel(host, special.sheet, (fields) => actions.setSpecialTextLines(special.id, fields));
    // The description of a start or finish: all six columns and the text for a start, one symbol for a finish.
    describe.panel(
      host,
      { code: special.id, description: special.description, special: true, finish: special.kind === "finish" },
      { describe: actions.describeSpecial },
    );
  }
  if (special.kind !== "start" && special.kind !== "finish") orderButtons(host, special.id, actions, true);
  const remove = document.createElement("button");
  remove.type = "button";
  remove.id = "prop-delete";
  remove.textContent = t("editor-prop-delete-special");
  remove.addEventListener("click", () => actions.remove());
  host.append(remove);
}

// Fills `host` for the selection { kind, id, course? }, or the empty hint without one.
export function show(host, state, selection, overlay, actions) {
  // A field with text typed but not committed keeps it: nothing is rebuilt under the cursor.
  const key = selection ? `${selection.kind}:${selection.id}${selection.ids ? `+${selection.ids.length}` : ""}` : "";
  const active = document.activeElement;
  if (state && selection && host.dataset.key === key && host.contains(active) && active.dataset?.dirty) return;
  host.dataset.key = key;
  // Keep the focus in the field being edited: the page is rebuilt after each change.
  const focused = wantFocus ?? (host.contains(document.activeElement) ? document.activeElement.id : "");
  wantFocus = null;
  host.replaceChildren();
  if (!state || !selection) {
    const hint = document.createElement("p");
    hint.className = "hint";
    hint.textContent = t("editor-props-empty");
    host.append(hint);
    return;
  }
  const list = document.createElement("dl");
  list.className = "props";
  switch (selection.kind) {
    case "course": courseRows(host, list, state, selection.id, actions, overlay); break;
    case "control": controlRows(host, list, state, selection.id, actions, overlay); break;
    case "circle-gap": controlRows(host, list, state, selection.code, actions, overlay); break;
    case "leg":
    case "leg-gap":
    case "bend": legRows(host, list, state, selection, overlay, actions); break;
    case "special":
      if (isMulti(selection)) selectionRows(host, list, selection, actions);
      else specialRows(host, list, state, selection.id, actions);
      break;
    case "class": classPanel(host, list, state, selection.id, actions); break;
    case "event":
      eventPanel(host, list, state, actions);
      sheet.settingsPanel(host, state.event.descriptions, actions);
      punch.cardPanel(host, state.event.punch_card, actions);
      appearance.panel(host, state.event.appearance, actions);
      break;
    case "number": {
      const n = overlay?.numbers.find((x) => String(x.index) === String(selection.id));
      if (n) {
        row(list, "editor-prop-code", n.code);
        row(list, "editor-prop-name", n.text);
        row(list, "editor-prop-source", t(`editor-number-source-${n.source}`));
        host.append(list);
        numbers.panel(host, actions);
      }
      break;
    }
    default: break;
  }
  if (!["control", "circle-gap", "course", "class", "event", "number", "special", "leg", "leg-gap", "bend"].includes(selection.kind)) host.append(list);
  if (focused) host.querySelector(`#${focused}`)?.focus();
  if (selection.kind === "course" && overlay?.numbers.some((n) => n.source === "auto")) {
    const note = document.createElement("p");
    note.className = "hint";
    note.textContent = t("editor-legend-auto-number");
    host.append(note);
  }
}
