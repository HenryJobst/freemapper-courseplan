// The texts of the description sheet (ADR 0134): the own text of a control, start or finish, the line above and the
// line below its row, the lines of one visit in a course, and the settings of the event (standard, language and
// custom symbol texts). Bodies are plain objects of the MCP tools; an empty field sends "", which clears the text.

import { t } from "./texts.js";

export const MAX_CHARS = 200;

// The body of set_control_text (`code`) or set_special_text_lines (`id`) from the three fields.
export function ownBody(key, owner, fields) {
  return { [key]: owner, text: fields.text, line_before: fields.before, line_after: fields.after };
}

// The body of set_visit_text: the position counts from 1 as in the overlay's stop numbers.
export function visitBody(course, after, fields) {
  return { name: course, after, line_before: fields.before, line_after: fields.after };
}

// The body of set_description_settings from the two fields; "" removes the value.
export function settingsBody(standard, language) {
  const body = {};
  if (standard === "") body.no_standard = true;
  else body.standard = standard;
  const code = language.trim();
  if (code === "") body.no_language = true;
  else body.language = code;
  return body;
}

// The body of set_symbol_text for a new or replaced text.
export function symbolBody(symbol, entry) {
  const body = { symbol: symbol.trim(), lang: entry.lang.trim(), text: entry.text };
  if (entry.plural) body.plural = true;
  return body;
}

// The body that removes exactly the shown text of a symbol: language, plural, gender and cases name it.
export function removeBody(symbol, entry) {
  return {
    symbol,
    lang: entry.lang,
    plural: !!entry.plural,
    gender: entry.gender ?? "",
    case: entry.case ?? "",
    modified_case: entry.modified_case ?? "",
    remove: true,
  };
}

function lineField(group, id, labelId, value, multiline) {
  const label = document.createElement("label");
  label.htmlFor = id;
  label.textContent = t(labelId);
  const input = document.createElement(multiline ? "textarea" : "input");
  if (multiline) input.rows = 2;
  else input.type = "text";
  input.id = id;
  input.maxLength = MAX_CHARS;
  input.autocomplete = "off";
  input.value = value ?? "";
  group.append(label, input);
  return input;
}

function fieldset(host, id, headingId) {
  const group = document.createElement("fieldset");
  group.className = "sheet-texts";
  group.id = id;
  const legend = document.createElement("legend");
  legend.textContent = t(headingId);
  group.append(legend);
  host.append(group);
  return group;
}

function applyButton(group, id, onClick) {
  const apply = document.createElement("button");
  apply.type = "button";
  apply.id = id;
  apply.textContent = t("editor-prop-text-apply");
  apply.addEventListener("click", onClick);
  group.append(apply);
}

// The texts of a control, a start or a finish: `owner` has `texts` ({ text, line_before, line_after }) or the
// `sheet` of the event JSON ({ text, before, after }). `send(fields)` runs the operation.
export function ownPanel(host, sheet, send) {
  const group = fieldset(host, "sheet-own", "editor-sheet-heading");
  const text = lineField(group, "sheet-text", "editor-sheet-text", sheet?.text, true);
  const before = lineField(group, "sheet-before", "editor-sheet-before", sheet?.before, false);
  const after = lineField(group, "sheet-after", "editor-sheet-after", sheet?.after, false);
  applyButton(group, "sheet-apply", () => send({ text: text.value, before: before.value, after: after.value }));
}

// The two lines of one visit of a control in the drawn course.
export function visitPanel(host, visit, send) {
  const group = fieldset(host, "sheet-visit", "editor-sheet-visit-heading");
  const before = lineField(group, "sheet-visit-before", "editor-sheet-before", visit?.sheet_before, false);
  const after = lineField(group, "sheet-visit-after", "editor-sheet-after", visit?.sheet_after, false);
  applyButton(group, "sheet-visit-apply", () => send({ before: before.value, after: after.value }));
}

// The standard and language of the descriptions and the custom symbol texts of the event.
export function settingsPanel(host, descriptions, actions) {
  const group = fieldset(host, "sheet-settings", "editor-descriptions-heading");
  const label = document.createElement("label");
  label.htmlFor = "descriptions-standard";
  label.textContent = t("editor-descriptions-standard");
  const standard = document.createElement("select");
  standard.id = "descriptions-standard";
  for (const [value, text] of [["", t("editor-descriptions-standard-none")], ["2004", "2004"], ["2018", "2018"]]) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = text;
    standard.append(option);
  }
  standard.value = descriptions?.standard ?? "";
  group.append(label, standard);
  const language = lineField(group, "descriptions-language", "editor-descriptions-language", descriptions?.language, false);
  language.size = 6;
  language.maxLength = 16;
  applyButton(group, "descriptions-apply", () => actions.setDescriptions(settingsBody(standard.value, language.value)));
  symbolTexts(group, descriptions?.symbols ?? [], actions);
}

function symbolTexts(group, symbols, actions) {
  const heading = document.createElement("h4");
  heading.textContent = t("editor-symbol-texts-heading");
  group.append(heading);
  const list = document.createElement("ul");
  list.id = "symbol-text-list";
  for (const symbol of symbols) {
    for (const [i, entry] of symbol.texts.entries()) {
      const item = document.createElement("li");
      item.textContent = `${symbol.symbol} (${entry.lang}${entry.plural ? ", +" : ""}): ${entry.text} `;
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "symbol-text-remove";
      remove.textContent = t("editor-symbol-text-remove");
      remove.addEventListener("click", () => actions.removeSymbolText(symbol.symbol, entry));
      item.append(remove);
      item.dataset.index = String(i);
      list.append(item);
    }
  }
  group.append(list);
  const number = lineField(group, "symbol-text-symbol", "editor-symbol-text-symbol", "", false);
  number.size = 6;
  const lang = lineField(group, "symbol-text-lang", "editor-symbol-text-lang", "", false);
  lang.size = 6;
  const text = lineField(group, "symbol-text-text", "editor-symbol-text-text", "", false);
  const plural = document.createElement("label");
  const box = document.createElement("input");
  box.type = "checkbox";
  box.id = "symbol-text-plural";
  plural.append(box, ` ${t("editor-symbol-text-plural")}`);
  group.append(plural);
  applyButton(group, "symbol-text-add", () => {
    if (number.value.trim() === "" || lang.value.trim() === "" || text.value === "") return;
    actions.setSymbolText(symbolBody(number.value, { lang: lang.value, text: text.value, plural: box.checked }));
  });
}
