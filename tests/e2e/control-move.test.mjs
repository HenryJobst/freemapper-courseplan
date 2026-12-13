// SPDX-License-Identifier: AGPL-3.0-or-later

// Dragging a control that two courses visit: the editor asks which courses it moves for. Cancel puts the control back,
// "Only in A" splits it into a new control for course A, and "All courses" moves the one control. Needs
// FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-move-"));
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

test("a shared control asks which courses it moves for", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  // A second course that visits 31 and 32 too.
  execFileSync(BIN, ["--lang", "en", "course", "add", project, "B", "--start", "S1", "--finish", "F1"], { env });
  execFileSync(BIN, ["--lang", "en", "course", "controls", project, "B", "31,32"], { env });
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
  const circle = () => page.locator("[data-kind='control'][data-id='31']").first();
  const dragCircle = async (dx, dy) => {
    const box = await circle().boundingBox();
    const from = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(from.x + dx / 2, from.y + dy / 2, { steps: 4 });
    await page.mouse.move(from.x + dx, from.y + dy, { steps: 4 });
    await page.mouse.up();
  };
  const courseCodes = (name) => {
    const block = file().split("[[courses]]").find((b) => b.includes(`name = "${name}"`));
    return [...block.matchAll(/code = "?(\w+)"?/g)].map((m) => m[1]);
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:A']").click();
  await page.locator("[data-key='control:31']").click();
  await page.locator("#prop-code").waitFor({ timeout: 30000 });

  // Cancel: nothing is written.
  const before = file();
  await dragCircle(40, 30);
  await page.locator("#move-dialog[open]").waitFor({ timeout: 30000 });
  await page.click("#move-no");
  await pause(800);
  assert.equal(file(), before, "Cancel leaves the file as it was");

  // Only in A: control 31 stays for B, and A visits a new control.
  await dragCircle(40, 30);
  await page.locator("#move-dialog[open]").waitFor({ timeout: 30000 });
  await page.click("#move-course");
  await until(() => file() !== before, "the file holds the split");
  assert.equal(courseCodes("B")[0], "31", "course B keeps control 31");
  assert.notEqual(courseCodes("A")[0], "31", "course A visits a new control");
  await until(async () => /only/i.test((await page.textContent("#status-message")) ?? ""), "the status bar says so");

  // All courses: select a control that both courses still share (32) and move it; one control moves, no split.
  await page.locator("[data-key='control:32']").click();
  const shared = file();
  const box = await page.locator("[data-kind='control'][data-id='32']").first().boundingBox();
  const from = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + 20, from.y + 20, { steps: 6 });
  await page.mouse.up();
  await page.locator("#move-dialog[open]").waitFor({ timeout: 30000 });
  await page.click("#move-all");
  await until(() => file() !== shared, "the file holds the move");
  assert.equal(courseCodes("A").includes("32") && courseCodes("B").includes("32"), true, "both courses still visit 32");
  assert.deepEqual(errors, [], "no page errors");
});
