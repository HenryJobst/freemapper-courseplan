// SPDX-License-Identifier: AGPL-3.0-or-later

// The appearance of the event in a real browser (ADR 0136): values are filled in and applied, they are saved to the
// project file and still there after a reload, a value out of range is refused and changes nothing, and Reset takes
// the appearance out of the project. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is
// not used here.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test, { after, before } from "node:test";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const example = path.join(root, "examples/rummelsburger-bucht");
const BIN = process.env.FREEMAPPER_COURSEPLAN_BIN;
const CHROME = process.env.CHROME;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-appearance-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});

after(async () => {
  for (const p of procs) p.kill();
  await browser?.close();
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("the appearance is saved, refused when out of range, survives a reload and is reset", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], {
    env: { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") },
  });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && !m.text().includes("status of 4") && errors.push(m.text()));
  const fileHas = async (text, wanted = true) => {
    for (let i = 0; i < 50; i++) {
      if (fs.readFileSync(project, "utf8").includes(text) === wanted) return true;
      await new Promise((r) => setTimeout(r, 200));
    }
    return false;
  };
  const select = async (key, group) => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
    const item = page.locator(`[data-key='${key}']`);
    if (group && !(await item.isVisible())) await page.locator(`[data-key='group:${group}']`).click();
    await item.click();
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await select("event:settings", "event");
  await page.locator("#appearance-apply").waitFor({ timeout: 30000 });
  await page.fill("#appearance-circle_size_ratio", "1.5");
  await page.fill("#appearance-auto_leg_gap_mm", "4");
  await page.selectOption("#appearance-number_font", "Arial");
  await page.selectOption("#appearance-number_bold", "true");
  await page.selectOption("#appearance-scale_sizes", "relative_to_map");
  await page.selectOption("#appearance-blend", "layer");
  await page.fill("#appearance-layer", "3");
  for (const [k, v] of [["c", "0.1"], ["m", "0.9"], ["y", "0.2"], ["k", "0"]]) await page.fill(`#appearance-purple_${k}`, v);
  await page.click("#appearance-apply");
  assert.ok(await fileHas("circle_size_ratio = 1.5"), "the project file holds the circle size");
  assert.ok(await fileHas('number_font = "Arial"') && (await fileHas("auto_leg_gap_mm = 4.0")), "the font and the leg gap");
  assert.ok(await fileHas('scale_sizes = "relative_to_map"'), "the scaling");
  assert.ok(await fileHas("map_layer = 3"), "the blend below a map layer");
  assert.ok(await fileHas("purple_cmyk"), "the purple");

  // A value out of range is refused and the file stays as it was.
  const before = fs.readFileSync(project, "utf8");
  await page.fill("#appearance-circle_size_ratio", "50");
  await page.click("#appearance-apply");
  await new Promise((r) => setTimeout(r, 1500));
  assert.equal(fs.readFileSync(project, "utf8"), before, "a refused value changes nothing");

  // An empty click on Apply and a half-filled purple say so in the form and write nothing.
  await page.fill("#appearance-circle_size_ratio", "1.5");
  await page.click("#appearance-apply");
  await page.locator("#appearance-problem").waitFor({ state: "visible", timeout: 5000 });
  await page.fill("#appearance-purple_k", "");
  await page.click("#appearance-apply");
  assert.match(await page.locator("#appearance-problem").innerText(), /purple/i);
  assert.equal(fs.readFileSync(project, "utf8"), before, "a half-filled purple writes nothing");
  await page.fill("#appearance-purple_k", "0");
  // A yes/no field goes back to not set.
  await page.selectOption("#appearance-number_bold", "");
  await page.click("#appearance-apply");
  assert.ok(await fileHas("number_bold", false), "the bold flag is taken back to not set");

  await page.reload({ waitUntil: "domcontentloaded" });
  await select("event:settings", "event");
  await page.locator("#appearance-apply").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#appearance-circle_size_ratio").inputValue(), "1.5", "the value survives a reload");
  assert.equal(await page.locator("#appearance-number_font").inputValue(), "Arial");
  assert.equal(await page.locator("#appearance-scale_sizes").inputValue(), "relative_to_map");
  assert.equal(await page.locator("#appearance-blend").inputValue(), "layer");
  assert.equal(await page.locator("#appearance-layer").inputValue(), "3");

  await page.click("#appearance-reset");
  assert.ok(await fileHas("[appearance]", false), "Reset takes the appearance out of the project file");
  assert.deepEqual(errors, [], "no page errors");
});
