// SPDX-License-Identifier: AGPL-3.0-or-later

// Control codes in a real browser: a code that another control has asks "Swap the codes?" (Cancel leaves the file
// alone, Swap exchanges the codes), and a code that breaks a rule of thumb is accepted with a warning in the status
// bar. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-code-"));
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

test("a taken code asks to swap, and an odd code is accepted with a warning", { skip, timeout: 300000 }, async () => {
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

  const file = () => fs.readFileSync(project, "utf8");
  const until = async (check, what) => {
    for (let i = 0; i < 60; i++) {
      if (await check()) return;
      await pause(200);
    }
    assert.fail(`timed out: ${what}`);
  };
  const stops = () => file().match(/code = (\d+)/g).join(",");
  const setCode = async (value) => {
    await page.fill("#prop-code", value);
    await page.press("#prop-code", "Enter");
    await page.locator("#prop-code").evaluate((el) => el.dispatchEvent(new Event("change")));
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:A']").click();
  await page.locator("[data-key='control:31']").click();
  await page.locator("#prop-code").waitFor({ timeout: 30000 });

  // Another control has 32: the dialog opens; Cancel changes nothing.
  const before = file();
  await setCode("32");
  await page.locator("#swap-dialog[open]").waitFor({ timeout: 30000 });
  await page.click("#swap-no");
  await pause(800);
  assert.equal(file(), before, "Cancel leaves the file as it was");
  assert.equal(await page.inputValue("#prop-code"), "31", "the field shows the old code again");

  // Swap exchanges the two codes.
  await setCode("32");
  await page.locator("#swap-dialog[open]").waitFor({ timeout: 30000 });
  await page.click("#swap-yes");
  await until(() => file() !== before, "the file holds the swap");
  await until(async () => /swapped/i.test((await page.textContent("#status-message")) ?? ""), "the status bar says so");
  assert.notEqual(stops(), before.match(/code = (\d+)/g).join(","), "the codes of the stops changed order");

  // An odd code is accepted, and the status bar warns.
  await setCode("007");
  await until(() => file().includes(`code = "007"`), "the code 007 is stored");
  await until(async () => /starts with 0/.test((await page.textContent("#status-message")) ?? ""), "the status bar warns");
  assert.deepEqual(errors, [], "no page errors");
});
