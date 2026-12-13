// SPDX-License-Identifier: AGPL-3.0-or-later

// Remove unused controls and number the controls: both open a dialog from the Event menu that lists the dry run, then
// apply it. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-cleanup-"));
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

test("unused controls are listed and removed, controls are renumbered", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  // A control that no course visits.
  execFileSync(BIN, ["--lang", "en", "control", "add", project, "--at", "60,60", "--code", "99"], { env });
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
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
  const codes = () => [...file().matchAll(/^code = "?(\w+)"?/gm)].map((m) => m[1]);
  const openMenu = async (id) => {
    await page.click(".menu summary");
    await page.click(`#${id}`);
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });

  // Cancel writes nothing; the list names the unused control.
  const before = file();
  await openMenu("menu-prune");
  await page.locator("#cleanup-dialog[open]").waitFor({ timeout: 30000 });
  await page.locator("#cleanup-list li").first().waitFor({ timeout: 30000 });
  assert.deepEqual(await page.locator("#cleanup-list li").allTextContents(), ["99"]);
  await page.click("#cleanup-cancel");
  assert.equal(file(), before, "Cancel leaves the file as it was");

  await openMenu("menu-prune");
  await page.locator("#cleanup-list li").first().waitFor({ timeout: 30000 });
  await page.click("#cleanup-apply");
  await until(() => !codes().includes("99"), "the file no longer holds control 99");
  await until(async () => /removed/i.test((await page.textContent("#status-message")) ?? ""), "the status bar says so");

  // Nothing unused is left: the dialog says so and offers no apply.
  await openMenu("menu-prune");
  await page.locator("#cleanup-none:not([hidden])").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#cleanup-apply").isDisabled(), true);
  await page.click("#cleanup-cancel");

  // Renumber from 200: the preview follows the start field, apply writes it.
  const numbered = file();
  await openMenu("menu-renumber");
  // The controls already have the codes from 31, so the first preview has nothing to change.
  await page.locator("#cleanup-none:not([hidden])").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#cleanup-apply").isDisabled(), true);
  await page.fill("#cleanup-start", "200");
  await page.locator("#cleanup-start").evaluate((el) => el.dispatchEvent(new Event("change")));
  await until(async () => (await page.locator("#cleanup-list li").allTextContents()).includes("31 becomes 200"), "the preview follows the start");
  assert.equal(file(), numbered, "the preview writes nothing");
  await page.click("#cleanup-apply");
  await until(() => codes().includes("200") && !codes().includes("31"), "the file holds the new codes");
  assert.deepEqual([...new Set(codes())].sort(), ["200", "201", "202", "203"]);
  assert.deepEqual(errors, [], "no page errors");
});
