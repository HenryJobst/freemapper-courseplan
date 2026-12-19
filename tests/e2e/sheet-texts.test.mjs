// SPDX-License-Identifier: AGPL-3.0-or-later

// The texts of the description sheet in a real browser (ADR 0134): the lines of a start, the own text of a control,
// and the standard, language and symbol texts of the event are put in, saved to the project file and still there
// after a reload. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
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
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-startdesc-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});

test("sheet texts of a start and a control, and the descriptions of the event, are saved", { skip, timeout: 300000 }, async () => {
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
  const fileHas = async (text) => {
    for (let i = 0; i < 50; i++) {
      if (fs.readFileSync(project, "utf8").includes(text)) return true;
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
  await select("special:S1", "specials");
  await page.locator("#sheet-apply").waitFor({ timeout: 30000 });
  await page.fill("#sheet-before", "Start in the yard");
  await page.click("#sheet-apply");
  assert.ok(await fileHas("Start in the yard"), "the project file holds the line above the start");

  await select("control:31", "controls");
  await page.locator("#sheet-apply").waitFor({ timeout: 30000 });
  await page.fill("#sheet-text", "Gate|post");
  await page.click("#sheet-apply");
  assert.ok(await fileHas("Gate|post"), "the project file holds the own text of the control");

  await select("event:settings", "event");
  await page.locator("#descriptions-apply").waitFor({ timeout: 30000 });
  await page.selectOption("#descriptions-standard", "2004");
  await page.fill("#descriptions-language", "de");
  await page.click("#descriptions-apply");
  assert.ok(await fileHas('standard = "2004"'), "the project file holds the standard");
  await page.locator("#symbol-text-symbol").fill("6.2");
  await page.fill("#symbol-text-lang", "en");
  await page.fill("#symbol-text-text", "garden flamingo");
  await page.click("#symbol-text-add");
  assert.ok(await fileHas("garden flamingo"), "the project file holds the symbol text");
  await page.locator(".symbol-text-remove").first().click();
  for (let i = 0; i < 50 && fs.readFileSync(project, "utf8").includes("garden flamingo"); i++) {
    await new Promise((r) => setTimeout(r, 200));
  }
  assert.ok(!fs.readFileSync(project, "utf8").includes("garden flamingo"), "removing takes it out of the file");

  await page.reload({ waitUntil: "domcontentloaded" });
  await select("control:31", "controls");
  await page.locator("#sheet-text").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#sheet-text").inputValue(), "Gate|post", "the control text survives a reload");
  assert.deepEqual(errors, [], "no page errors");
});

test("Remove takes away only the shown form of a symbol text", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event-forms");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  for (const extra of [[], ["--plural"]]) {
    const done = spawnSync(BIN, ["--lang", "en", "event", "symbol-text", project, "6.2", "--lang", "en", "--text", extra.length ? "flamingos" : "flamingo", ...extra], { env, encoding: "utf8" });
    assert.equal(done.status, 0, done.stderr);
  }
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  const group = page.locator("[data-key='group:event']");
  const item = page.locator("[data-key='event:settings']");
  if (!(await item.isVisible())) await group.click();
  await item.click();
  await page.locator(".symbol-text-remove").first().waitFor({ timeout: 30000 });
  assert.equal(await page.locator(".symbol-text-remove").count(), 2, "one row per form");
  await page.locator("#symbol-text-list li", { hasText: "flamingos" }).locator(".symbol-text-remove").click();
  for (let i = 0; i < 50 && fs.readFileSync(project, "utf8").includes("flamingos"); i++) await pause(200);
  const file = fs.readFileSync(project, "utf8");
  assert.ok(!file.includes("flamingos"), "the plural form is gone");
  assert.ok(file.includes("flamingo"), "the singular form stays");
});
