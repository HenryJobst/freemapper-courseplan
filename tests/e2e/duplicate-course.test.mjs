// SPDX-License-Identifier: AGPL-3.0-or-later

// Duplicate a course: the button in the course panel asks for a name, then copies the course in one operation. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-duplicate-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});
after(async () => {
  await browser?.close();
  for (const p of procs) p.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

const pause = (ms) => new Promise((r) => setTimeout(r, ms));

test("a course is duplicated from the course panel", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));

  const file = () => fs.readFileSync(project, "utf8");
  const names = () => [...file().matchAll(/^\[\[courses\]\]\s*\nname = "([^"]*)"/gm)].map((m) => m[1]);
  const until = async (check, what) => {
    for (let i = 0; i < 60; i++) {
      if (await check()) return;
      await pause(200);
    }
    assert.fail(`timed out: ${what}`);
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:A']").click();
  await page.locator("#prop-duplicate-course").waitFor({ timeout: 30000 });

  // Cancel writes nothing.
  const before = file();
  await page.click("#prop-duplicate-course");
  await page.locator("#name-dialog[open]").waitFor({ timeout: 30000 });
  await page.click("#name-cancel");
  await pause(500);
  assert.equal(file(), before, "Cancel leaves the file as it was");

  // A taken name is refused in the dialog; a free one copies the course and selects the copy.
  await page.click("#prop-duplicate-course");
  await page.locator("#name-dialog[open]").waitFor({ timeout: 30000 });
  await page.fill("#name-input", "A");
  await page.click("#name-ok");
  await page.locator("#name-error:not([hidden])").waitFor({ timeout: 30000 });
  assert.equal(file(), before);
  await page.fill("#name-input", "A copy");
  await page.click("#name-ok");
  await until(() => names().includes("A copy"), "the file holds the copy");
  await until(async () => /duplicated/i.test((await page.textContent("#status-message")) ?? ""), "the status bar says so");
  await page.locator("li[data-key='course:A copy']").waitFor({ timeout: 30000 });
  assert.deepEqual(errors, [], "no page errors");
});
