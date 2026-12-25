// The Forks panel of a course with forks and loops (ADR 0140). The page keeps no rules of its own: each button is one
// operation (`add_fork`, `add_loop`, `set_branch`, `remove_split`) that the server runs and checks, and a refusal shows
// the server's sentence. What lives here are the bodies of those operations and the panel that builds them from text
// fields. Values are put in with textContent or an input's value only.

import { t } from "./texts.js";

// The codes typed as "31, 32" (commas or white space between them); an empty list when nothing is typed.
export function parseCodes(text) {
  return String(text).split(/[,\s]+/).filter(Boolean);
}

// The branches of a fork typed as "32,33; 34": one list of codes per branch.
export function parseBranches(text) {
  return String(text).split(";").map(parseCodes);
}

// Where a fork or loop goes: 0 is directly behind the start, n behind stop n (counted from 1, as the tools do).
const placeOf = (after) => (after === 0 ? { from_start: true } : { after });

export const forkBody = (course, after, text) => ({ name: course, ...placeOf(after), branches: parseBranches(text) });
export const loopBody = (course, after, text) => ({ name: course, ...placeOf(after), body: parseCodes(text) });
export const branchBody = (course, split, branch, text) => ({ name: course, split, branch, controls: parseCodes(text) });
export const removeBody = (course, split) => ({ name: course, split });

// The places a fork or loop can go: behind the start (`code` null) and behind each stop. A forked course counts its
// stops along the first branch of every fork; its first and last node are the start and the finish.
export function places(course) {
  const codes = [];
  if (course.kind === "forked") {
    const seen = new Set();
    let at = 0;
    while (at != null && !seen.has(at) && course.nodes[at]) {
      seen.add(at);
      codes.push(String(course.nodes[at].control));
      at = course.nodes[at].next;
    }
    codes.pop();
    codes.shift();
  } else {
    for (const c of course.controls ?? []) codes.push(String(c.code));
  }
  return [{ after: 0, code: null }, ...codes.map((code, i) => ({ after: i + 1, code }))];
}

// Whether the course visits the control, by its stop list or by its graph.
export function visits(course, code) {
  const wanted = String(code);
  return (course.controls ?? []).some((c) => String(c.code) === wanted)
    || (course.nodes ?? []).some((n) => String(n.control) === wanted);
}

function node(name, attributes = {}, text = null) {
  const n = document.createElement(name);
  for (const [key, value] of Object.entries(attributes)) n.setAttribute(key, value);
  if (text !== null) n.textContent = text;
  return n;
}

function button(id, textId, onClick) {
  const b = node("button", { type: "button", id }, t(textId));
  b.addEventListener("click", onClick);
  return b;
}

// What is typed in the add form survives the page being built again while the project stays as it was: a refusal
// shows its sentence and the person corrects the text. Once the project has changed, the form starts empty.
let draft = { course: null, revision: null, place: "0", text: "" };

// The form that adds a fork or a loop: a place, the typed codes and one button for each. It is the way from an
// individual course to its first fork, so the stop list of an individual course shows it too.
export function addForm(host, course, revision, actions) {
  const group = node("div", { class: "forks-add" });
  const label = node("label", { for: "fork-add-place" }, t("editor-forks-place"));
  const select = node("select", { id: "fork-add-place" });
  for (const place of places(course)) {
    const text = place.code === null ? t("editor-forks-from-start") : `${t("editor-forks-after")} ${place.after} (${place.code})`;
    select.append(node("option", { value: String(place.after) }, text));
  }
  const typed = node("label", { for: "fork-add-text" }, t("editor-forks-codes"));
  const input = node("input", { id: "fork-add-text", type: "text", autocomplete: "off", "aria-describedby": "fork-add-hint" });
  const hint = node("p", { id: "fork-add-hint", class: "hint" }, t("editor-forks-codes-hint"));
  const kept = draft.course === course.name && draft.revision === revision ? draft : null;
  if (kept && [...select.options].some((o) => o.value === kept.place)) select.value = kept.place;
  input.value = kept?.text ?? "";
  const remember = () => {
    draft = { course: course.name, revision, place: select.value, text: input.value };
  };
  select.addEventListener("change", remember);
  input.addEventListener("input", remember);
  const after = () => Number(select.value);
  group.append(
    label, " ", select, node("br"), typed, " ", input, hint,
    button("fork-add", "editor-forks-add-fork", () => actions.forkOp("add_fork", forkBody(course.name, after(), input.value), "fork-add")),
    " ",
    button("loop-add", "editor-forks-add-loop", () => actions.forkOp("add_loop", loopBody(course.name, after(), input.value), "loop-add")),
  );
  host.append(group);
}

// The panel of a forked course: one entry for each fork and loop with the controls of its branches, a field and a
// button to change each branch, a button to remove the fork or loop, and the form that adds more.
// `info` is the course's entry of the page's `courses` list; its `forks` are the numbered forks and loops.
export function panel(host, course, info, revision, actions) {
  const section = node("section", { class: "forks", "aria-labelledby": "forks-heading" });
  section.append(node("h3", { id: "forks-heading" }, t("editor-forks-heading")));
  const forks = info?.forks ?? [];
  if (forks.length === 0) section.append(node("p", { class: "hint" }, t("editor-forks-none")));
  const list = node("ol", { class: "forks-list", "aria-label": t("editor-forks-heading") });
  for (const fork of forks) {
    const item = node("li", { id: `fork-${fork.split}` });
    const loop = fork.kind === "loop";
    item.append(node("strong", {}, `${t(loop ? "editor-forks-loop" : "editor-forks-fork")} ${fork.split}`));
    fork.branches.forEach((codes, i) => {
      const id = `fork-${fork.split}-branch-${i + 1}`;
      const line = node("div", { class: "fork-branch" });
      const name = `${t(loop ? "editor-forks-body" : "editor-forks-branch")}${loop ? "" : ` ${i + 1}`}`;
      const input = node("input", { id, type: "text", autocomplete: "off", "aria-label": `${t(loop ? "editor-forks-loop" : "editor-forks-fork")} ${fork.split}, ${name}` });
      input.value = codes.join(", ");
      line.append(node("span", {}, name), " ", input, " ",
        button(`${id}-set`, "editor-forks-change", () =>
          actions.forkOp("set_branch", branchBody(course.name, fork.split, i + 1, input.value), `${id}-set`)));
      item.append(line);
    });
    const remove = button(`fork-${fork.split}-remove`, "editor-forks-remove", () =>
      actions.forkOp("remove_split", removeBody(course.name, fork.split), "fork-add"));
    remove.setAttribute("aria-label", `${t("editor-forks-remove")} ${t(loop ? "editor-forks-loop" : "editor-forks-fork")} ${fork.split}`);
    item.append(remove);
    list.append(item);
  }
  section.append(list);
  addForm(section, course, revision, actions);
  host.append(section);
}
