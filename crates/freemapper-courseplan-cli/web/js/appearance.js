// The appearance of the event (ADR 0136). The body is a plain object of the MCP tool set_appearance. Purple Pen
// applies the values; the editor preview does not draw them.

import { t } from "./texts.js";

// The ratios and lengths of the form: [field of the tool, field of the event, label, min, max, step].
export const NUMBERS = [
  ["circle_size_ratio", "editor-appearance-circle-size", 0.1, 10, 0.1],
  ["line_width_ratio", "editor-appearance-line-width", 0.1, 10, 0.1],
  ["center_dot_mm", "editor-appearance-center-dot", 0, 20, 0.1],
  ["number_size_ratio", "editor-appearance-number-size", 0.1, 10, 0.1],
  ["number_outline_mm", "editor-appearance-number-outline", 0, 20, 0.05],
  ["auto_leg_gap_mm", "editor-appearance-leg-gap", 0, 20, 0.5],
];
export const FLAGS = [
  ["number_bold", "editor-appearance-number-bold"],
  ["descriptions_purple", "editor-appearance-descriptions-purple"],
  ["ocad_overprint", "editor-appearance-ocad-overprint"],
];
export const FONTS = ["Roboto", "Arial"];
export const SCALINGS = ["none", "relative_to_map", "relative_to_15000"];
export const BLENDS = ["off", "blend", "layer"];
export const PURPLE = ["c", "m", "y", "k"];

// The body of set_appearance from the form values and the values the event holds now (`fieldsOf` of its
// appearance). A value that differs from the event's is set. An empty field whose value the event holds is listed
// in `unset`, so every field has three states: not set, or a value. A purple of one to three numbers is a mistake
// and sends nothing. Returns { body } or { error } with the id of a text.
export function appearanceBody(fields, current = {}) {
  const body = {};
  const unset = [];
  const same = (key, value) => String(current[key] ?? "") === String(value);
  const take = (key, value) => {
    if (value === undefined || value === "") {
      if (String(current[key] ?? "") !== "") unset.push(key);
    } else if (!same(key, value)) body[key] = value;
  };
  for (const [key] of NUMBERS) {
    const n = Number.parseFloat(fields[key]);
    take(key, Number.isFinite(n) ? n : "");
  }
  for (const [key] of FLAGS) take(key, { true: true, false: false }[fields[key]] ?? "");
  take("number_font", FONTS.includes(fields.number_font) ? fields.number_font : "");
  take("scale_sizes", SCALINGS.includes(fields.scale_sizes) ? fields.scale_sizes : "");
  const layer = Number.parseInt(fields.layer, 10);
  if (BLENDS.includes(fields.blend)) {
    const withLayer = fields.blend === "layer" && Number.isInteger(layer);
    const unchanged = same("blend", fields.blend) && (fields.blend !== "layer" || same("layer", layer));
    if (!unchanged) {
      body.blend = fields.blend;
      if (withLayer) body.layer = layer;
    }
  } else if (String(current.blend ?? "") !== "") unset.push("blend");
  const purple = PURPLE.map((k) => Number.parseFloat(fields[`purple_${k}`]));
  const given = purple.filter(Number.isFinite).length;
  if (given === 4) {
    if (!PURPLE.every((k, i) => same(`purple_${k}`, purple[i]))) body.purple_cmyk = purple;
  } else if (given === 0) {
    if (PURPLE.some((k) => String(current[`purple_${k}`] ?? "") !== "")) unset.push("purple_cmyk");
  } else {
    return { error: "editor-appearance-purple-incomplete" };
  }
  if (unset.length > 0) body.unset = unset;
  if (Object.keys(body).length === 0) return { error: "editor-appearance-nothing" };
  return { body };
}

// The form values of an event's appearance (the shape of the project file: the blend is an object).
export function fieldsOf(appearance) {
  const a = appearance ?? {};
  const fields = {};
  for (const [key] of NUMBERS) fields[key] = a[key] ?? "";
  for (const [key] of FLAGS) fields[key] = a[key] == null ? "" : String(a[key]);
  fields.number_font = a.number_font ?? "";
  fields.scale_sizes = a.scale_sizes ?? "";
  fields.blend = a.blend?.kind ?? "";
  fields.layer = a.blend?.kind === "layer" ? a.blend.map_layer : "";
  PURPLE.forEach((k, i) => {
    fields[`purple_${k}`] = a.purple_cmyk?.[i] ?? "";
  });
  return fields;
}

function label(group, id, textId) {
  const l = document.createElement("label");
  l.htmlFor = id;
  l.textContent = t(textId);
  group.append(l);
}

function numberInput(group, id, textId, value, min, max, step) {
  label(group, id, textId);
  const input = document.createElement("input");
  input.type = "number";
  input.id = id;
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  input.value = value ?? "";
  group.append(input);
  return input;
}

function choice(group, id, textId, options, value) {
  label(group, id, textId);
  const select = document.createElement("select");
  select.id = id;
  for (const [v, text] of [["", t("editor-appearance-unset")], ...options]) {
    const option = document.createElement("option");
    option.value = v;
    option.textContent = text;
    select.append(option);
  }
  select.value = value ?? "";
  group.append(select);
  return select;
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

// The form of the appearance in the event settings; `actions.setAppearance(body)` sends a change.
export function panel(host, appearance, actions) {
  const group = document.createElement("fieldset");
  group.className = "appearance";
  group.id = "appearance";
  const legend = document.createElement("legend");
  legend.textContent = t("editor-appearance-heading");
  group.append(legend);
  const note = document.createElement("p");
  note.className = "hint";
  note.textContent = t("editor-appearance-note");
  group.append(note);
  host.append(group);
  const values = fieldsOf(appearance);
  const inputs = {};
  for (const [key, textId, min, max, step] of NUMBERS) {
    inputs[key] = numberInput(group, `appearance-${key}`, textId, values[key], min, max, step);
  }
  const yesNo = [["true", t("editor-appearance-yes")], ["false", t("editor-appearance-no")]];
  for (const [key, textId] of FLAGS) {
    inputs[key] = choice(group, `appearance-${key}`, textId, yesNo, values[key]);
  }
  inputs.number_font = choice(group, "appearance-number_font", "editor-appearance-number-font", FONTS.map((f) => [f, f]), values.number_font);
  inputs.scale_sizes = choice(
    group,
    "appearance-scale_sizes",
    "editor-appearance-scale-sizes",
    SCALINGS.map((s) => [s, t(`editor-appearance-scale-${s.replaceAll("_", "-")}`)]),
    values.scale_sizes,
  );
  inputs.blend = choice(
    group,
    "appearance-blend",
    "editor-appearance-blend",
    BLENDS.map((b) => [b, t(`editor-appearance-blend-${b}`)]),
    values.blend,
  );
  inputs.layer = numberInput(group, "appearance-layer", "editor-appearance-layer", values.layer, 0, 1000, 1);
  for (const k of PURPLE) {
    inputs[`purple_${k}`] = numberInput(group, `appearance-purple_${k}`, `editor-appearance-purple-${k}`, values[`purple_${k}`], 0, 1, 0.05);
  }
  const read = () => Object.fromEntries(Object.entries(inputs).map(([k, input]) => [k, input.value]));
  const problem = document.createElement("p");
  problem.id = "appearance-problem";
  problem.className = "hint";
  problem.setAttribute("role", "alert");
  problem.hidden = true;
  const apply = () => {
    const { body, error } = appearanceBody(read(), values);
    problem.hidden = !error;
    problem.textContent = error ? t(error) : "";
    if (body) actions.setAppearance(body);
  };
  button(group, "appearance-apply", "editor-prop-text-apply", apply);
  button(group, "appearance-default-purple", "editor-appearance-default-purple", () => actions.setAppearance({ default_purple: true }));
  button(group, "appearance-reset", "editor-appearance-reset", () => actions.setAppearance({ reset: true }));
  group.append(problem);
}
