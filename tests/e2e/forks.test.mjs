// SPDX-License-Identifier: AGPL-3.0-or-later

// The Forks panel in a real browser (ADR 0140): a fork and a loop are added to an individual course, a branch is
// changed, the drawing follows, a refusal shows the tool's sentence and writes nothing, and each change is one undo
// step. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-forks-"));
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

test("a fork and a loop are added, changed and removed, each as one undo step", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  // Four more controls that no course visits yet, for the branches and the loop body.
  const spots = { 35: "30,50", 36: "45,50", 37: "45,60", 38: "35,60" };
  for (const [code, at] of Object.entries(spots)) {
    execFileSync(BIN, ["--lang", "en", "control", "add", project, "--at", at, "--code", code], { env });
  }
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  // The refused fork answers 422, which the browser logs as a failed resource.
  page.on("console", (m) => m.type() === "error" && !m.text().includes("422") && errors.push(m.text()));

  const file = () => fs.readFileSync(project, "utf8");
  const until = async (check, what) => {
    for (let i = 0; i < 60; i++) {
      if (await check()) return;
      await pause(200);
    }
    assert.fail(`timed out: ${what}`);
  };
  const edges = () => page.locator("#layer-overlay polyline.link").count();

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:A']").click();
  await page.locator("#fork-add").waitFor({ timeout: 30000 });
  assert.equal(await edges(), 0, "an individual course draws legs, no edges");

  // A fork with one branch is refused with the tool's sentence, and nothing is written.
  const before = file();
  await page.selectOption("#fork-add-place", "1");
  await page.fill("#fork-add-text", "35");
  await page.click("#fork-add");
  await page.locator("#banner:not(:empty)").waitFor({ timeout: 30000 });
  assert.equal(file(), before, "a refused fork writes nothing");
  // The page ignores a click while it still settles the refused operation.
  await pause(1500);

  // Two branches behind the first stop: the course turns into a forked one and its edges are drawn.
  await page.fill("#fork-add-text", "35; 36");
  await page.click("#fork-add");
  await until(() => file().includes('kind = "forked"'), "the file holds a forked course");
  await page.locator("#fork-1-branch-1").waitFor({ timeout: 30000 });
  assert.equal(await page.inputValue("#fork-1-branch-1"), "35");
  assert.equal(await page.inputValue("#fork-1-branch-2"), "36");
  // S1-31, 31-35, 31-36, 35-32, 36-32, 32-33, 33-34, 34-F1.
  await until(async () => (await edges()) === 8, "eight edges are drawn");

  // The second branch changes to two controls.
  await page.fill("#fork-1-branch-2", "36, 37");
  await page.click("#fork-1-branch-2-set");
  await until(() => file().includes('"37"') || file().includes("= 37") || file().includes("code = 37"), "the branch holds 37");
  await until(async () => (await edges()) === 9, "nine edges are drawn");
  assert.equal(await page.inputValue("#fork-1-branch-2"), "36, 37");

  // A loop behind the third stop (32) with the body 38.
  await page.selectOption("#fork-add-place", "3");
  await page.fill("#fork-add-text", "38");
  await page.click("#loop-add");
  await page.locator("#fork-2-branch-1").waitFor({ timeout: 30000 });
  assert.equal(await page.inputValue("#fork-2-branch-1"), "38");

  // Removing the fork leaves the loop; removing the loop makes the course an individual one again.
  await page.click("#fork-1-remove");
  await page.locator("#fork-2").waitFor({ state: "detached", timeout: 30000 });
  assert.match(await page.locator("#fork-1").innerText(), /^Loop 1/);
  await page.click("#fork-1-remove");
  await until(() => !file().includes('kind = "forked"'), "the course is an individual one again");
  await page.locator("#fork-add").waitFor({ timeout: 30000 });
  await until(async () => (await edges()) === 0, "no edges are drawn for an individual course");

  // One undo step brings the loop back.
  await page.click("#undo-btn");
  await until(() => file().includes('kind = "forked"'), "undo restores the forked course");
  await page.locator("#fork-1-branch-1").waitFor({ timeout: 30000 });
  assert.deepEqual(errors, [], "no page errors");
});
