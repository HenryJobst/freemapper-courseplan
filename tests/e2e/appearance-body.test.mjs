// SPDX-License-Identifier: AGPL-3.0-or-later

// The body of set_appearance that the form of the appearance builds (ADR 0136). Pure functions, no browser and no
// server: the form's three states (not set, a value), the unset list, the half-filled purple and the empty click.

import assert from "node:assert/strict";
import test from "node:test";
import { appearanceBody, fieldsOf } from "../../crates/freemapper-courseplan-cli/web/js/appearance.js";

const blank = fieldsOf(null);

test("an empty form on an event without appearance has nothing to change", () => {
  assert.deepEqual(appearanceBody(blank, fieldsOf(null)), { error: "editor-appearance-nothing" });
});

test("a form left as it was has nothing to change", () => {
  const held = { number_bold: true, circle_size_ratio: 1.5, blend: { kind: "layer", map_layer: 3 }, purple_cmyk: [0.1, 0.9, 0.2, 0] };
  const current = fieldsOf(held);
  assert.deepEqual(appearanceBody({ ...current }, current), { error: "editor-appearance-nothing" });
});

test("a yes/no field goes back to not set through unset", () => {
  const current = fieldsOf({ number_bold: true, ocad_overprint: false });
  const fields = { ...current, number_bold: "", ocad_overprint: "" };
  assert.deepEqual(appearanceBody(fields, current), { body: { unset: ["number_bold", "ocad_overprint"] } });
});

test("a yes/no field is set and changed", () => {
  assert.deepEqual(appearanceBody({ ...blank, number_bold: "false" }, fieldsOf(null)), { body: { number_bold: false } });
  const current = fieldsOf({ number_bold: false });
  assert.deepEqual(appearanceBody({ ...current, number_bold: "true" }, current), { body: { number_bold: true } });
});

test("numbers, choices and the blend are set and unset", () => {
  const current = fieldsOf({ circle_size_ratio: 1.5, number_font: "Arial", blend: { kind: "layer", map_layer: 3 } });
  const fields = { ...current, circle_size_ratio: "2", number_font: "", blend: "", layer: "" };
  assert.deepEqual(appearanceBody(fields, current), { body: { circle_size_ratio: 2, unset: ["number_font", "blend"] } });
  assert.deepEqual(appearanceBody({ ...blank, blend: "layer", layer: "7" }, fieldsOf(null)), { body: { blend: "layer", layer: 7 } });
});

test("a purple of one to three numbers is an error and sends nothing", () => {
  for (const given of [["0.1"], ["0.1", "0.2"], ["0.1", "0.2", "0.3"]]) {
    const fields = { ...blank };
    given.forEach((v, i) => {
      fields[`purple_${"cmyk"[i]}`] = v;
    });
    assert.deepEqual(appearanceBody(fields, fieldsOf(null)), { error: "editor-appearance-purple-incomplete" });
  }
});

test("a whole purple is set, and emptied it is unset", () => {
  const fields = { ...blank, purple_c: "0.1", purple_m: "0.9", purple_y: "0.2", purple_k: "0" };
  assert.deepEqual(appearanceBody(fields, fieldsOf(null)), { body: { purple_cmyk: [0.1, 0.9, 0.2, 0] } });
  const current = fieldsOf({ purple_cmyk: [0.1, 0.9, 0.2, 0] });
  assert.deepEqual(appearanceBody({ ...current, purple_c: "", purple_m: "", purple_y: "", purple_k: "" }, current), {
    body: { unset: ["purple_cmyk"] },
  });
});
