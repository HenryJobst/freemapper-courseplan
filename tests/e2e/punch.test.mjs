// SPDX-License-Identifier: AGPL-3.0-or-later

// The punch pattern of a control and the punch card of the event in a real browser (ADR 0135): dots are clicked and
// applied, the card is filled in, both are saved to the project file and still there after a reload, and a removal
// takes the pattern out of the file. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is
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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-punch-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});

after(async () => {
  for (const p of procs) p.kill();
  await browser?.close();
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("a punch pattern and the punch card are saved and survive a reload", { skip, timeout: 300000 }, async () => {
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
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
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
  const dot = (x, y) => page.locator(`.punch-dot[data-x='${x}'][data-y='${y}']`);

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await select("control:31", "controls");
  await page.locator("#punch-apply").waitFor({ timeout: 30000 });
  await page.fill("#punch-size", "3");
  await page.locator("#punch-size").dispatchEvent("change");
  assert.equal(await page.locator(".punch-dot").count(), 9, "a 3 by 3 grid");
  await dot(0, 0).click();
  await dot(1, 1).click();
  await dot(2, 2).click();
  await page.click("#punch-apply");
  assert.ok(await fileHas('"100"'), "the project file holds the rows of the pattern");
  assert.ok(await fileHas('"010"') && (await fileHas('"001"')), "all three rows");

  await select("event:settings", "event");
  await page.locator("#punch-card-apply").waitFor({ timeout: 30000 });
  await page.fill("#punch-card-rows", "5");
  await page.selectOption("#punch-card-ltr", "false");
  await page.click("#punch-card-apply");
  assert.ok(await fileHas("rows = 5"), "the project file holds the rows of the card");
  assert.ok(await fileHas("left_to_right = false"), "and the direction");

  await page.reload({ waitUntil: "domcontentloaded" });
  await select("control:31", "controls");
  await page.locator("#punch-apply").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#punch-size").inputValue(), "3", "the size survives a reload");
  assert.equal(await dot(1, 1).getAttribute("aria-pressed"), "true", "a dot survives a reload");
  assert.equal(await dot(1, 0).getAttribute("aria-pressed"), "false", "an empty place stays empty");
  await page.click("#punch-clear");
  assert.ok(await fileHas('"100"', false), "removing takes the pattern out of the file");
  assert.deepEqual(errors, [], "no page errors");
});
