// SPDX-License-Identifier: AGPL-3.0-or-later

// Selection and layer order of special objects in a real browser: shift-click selects several, dragging one moves
// all in one undo step, Delete removes them in one step, and "bring to front" and "send to back" change the order. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is
// not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-selection-"));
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

test("several special objects are selected, moved, deleted and ordered in the editor", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  const cli = (...args) => {
    const done = spawnSync(BIN, ["--lang", "en", ...args], { encoding: "utf8", env });
    assert.equal(done.status, 0, `${args.join(" ")}: ${done.stderr}`);
  };
  cli("special", "add", project, "--kind", "boundary", "--id", "b1", "--point", "-60,-60", "--point", "-40,-60");
  cli("special", "add", project, "--kind", "boundary", "--id", "b2", "--point", "-20,-60", "--point", "0,-60");
  cli("special", "add", project, "--kind", "boundary", "--id", "b3", "--point", "20,-60", "--point", "40,-60");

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
  // The ids of the boundaries in the order the file lists them (the layer order).
  const order = () => [...file().matchAll(/id = "(b\d)"/g)].map((m) => m[1]);
  const drawn = (id) => page.locator(`[data-kind='special'][data-id='${id}']`).first();
  const centre = async (id) => {
    const box = await drawn(id).boundingBox();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  assert.deepEqual(order(), ["b1", "b2", "b3"]);

  // One object: bring to front, then send to back, each one undo step.
  await page.locator("li[data-key='special:b1']").click();
  await page.click("#prop-order-front");
  await until(() => order().join() === "b2,b3,b1", "b1 is in front");
  await page.click("#undo-btn");
  await until(() => order().join() === "b1,b2,b3", "undo restores the order");
  await page.locator("li[data-key='special:b3']").click();
  await page.click("#prop-order-back");
  await until(() => order().join() === "b3,b1,b2", "b3 is at the back");
  await page.click("#undo-btn");
  await until(() => order().join() === "b1,b2,b3", "undo again");

  // Shift-click selects two; the order buttons are off, the panel says so.
  const a = await centre("b1");
  await page.mouse.click(a.x, a.y);
  const b = await centre("b2");
  await page.keyboard.down("Shift");
  await page.mouse.click(b.x, b.y);
  await page.keyboard.up("Shift");
  await page.locator("#prop-order-front").waitFor();
  assert.ok(await page.locator("#prop-order-front").isDisabled(), "order is off for a selection");

  // Dragging one of them moves both, as one undo step.
  const before = file();
  const from = await centre("b1");
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + 20, from.y + 10, { steps: 6 });
  await page.mouse.up();
  await until(() => file() !== before, "the file holds the moved selection");
  const moved = file();
  assert.ok(moved.includes('id = "b3"'), "the third object is still there");
  await page.click("#undo-btn");
  await until(() => file() === before, "one undo takes back both moves");

  // Delete removes both in one step.
  await page.locator("#map-svg").focus();
  await page.keyboard.press("Delete");
  await until(() => order().join() === "b3", "both selected objects are gone");
  await page.click("#undo-btn");
  await until(() => file() === before, "one undo brings both back");
  assert.deepEqual(errors, []);
});
