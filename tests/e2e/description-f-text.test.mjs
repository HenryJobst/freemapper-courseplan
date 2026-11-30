// SPDX-License-Identifier: AGPL-3.0-or-later

// The text input of description column F in a real browser: type a text with a pipe, leave the field, reload the
// page, and the text is still there; the file on disk holds it. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see
// e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-ftext-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});
after(async () => {
  await browser?.close();
  for (const p of procs) p.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("the text of column F is typed, saved and still there after a reload", { skip, timeout: 300000 }, async () => {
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

  const selectControl = async () => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
    await page.locator("[data-key='control:31']").click();
    await page.locator("#desc-f-text").waitFor({ timeout: 30000 });
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await selectControl();
  assert.equal(await page.locator("#desc-f-text").inputValue(), "", "no text yet");
  await page.fill("#desc-f-text", "5x5|3 Gebäude");
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => document.getElementById("desc-f-text")?.value === "5x5|3 Gebäude");
  const saved = async () => {
    for (let i = 0; i < 50; i++) {
      if (fs.readFileSync(project, "utf8").includes('f_text = "5x5|3 Gebäude"')) return true;
      await new Promise((r) => setTimeout(r, 200));
    }
    return false;
  };
  assert.ok(await saved(), "the project file holds the text");

  await page.reload({ waitUntil: "domcontentloaded" });
  await selectControl();
  assert.equal(await page.locator("#desc-f-text").inputValue(), "5x5|3 Gebäude", "the text survives a reload");
  assert.deepEqual(errors, [], "no page errors");
});
