// SPDX-License-Identifier: AGPL-3.0-or-later

// Move, rotate and stretch of special objects in a real browser: drag a selected object, click without moving,
// Escape during a drag, drag a start with its leg, rotate and stretch from the properties panel, refuse a drop
// outside the map, and undo each step. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is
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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-transform-"));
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

test("special objects are dragged, rotated and stretched in the editor", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const cli = (...args) => {
    const done = spawnSync(BIN, ["--lang", "en", ...args], { encoding: "utf8", env: { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") } });
    assert.equal(done.status, 0, `${args.join(" ")}: ${done.stderr}`);
  };
  // An area to drag, a line to turn, a line to stretch and a water point.
  cli("special", "add", project, "--kind", "out-of-bounds", "--id", "oob-1", "--point", "-60,-60", "--point", "-40,-60", "--point", "-40,-40", "--point", "-60,-40");
  cli("special", "add", project, "--kind", "boundary", "--id", "boundary-1", "--point", "40,-60", "--point", "60,-60");
  cli("special", "add", project, "--kind", "line", "--id", "line-1", "--point", "-100,60", "--point", "-80,60");
  cli("special", "add", project, "--kind", "water", "--id", "water-1", "--at", "80,40");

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
  const openEvent = async () => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  };
  // The points of one special object as the project file holds them.
  const pointsOf = (id) => {
    const block = file().split("[[specials]]").find((b) => b.includes(`id = "${id}"`));
    assert.ok(block, `${id} in the file`);
    const raw = block.match(/(?:points|polygon|map_mm) = (\[[\s\S]*?\])\s*(?:\n\w|\n\[|$)/);
    assert.ok(raw, `points of ${id}: ${block}`);
    const list = JSON.parse(raw[1].replace(/,\s*\]/g, "]"));
    return typeof list[0] === "number" ? [list] : list;
  };
  const listed = (id) => page.locator(`li[data-key='special:${id}']`);
  const drawn = (id) => page.locator(`[data-kind='special'][data-id='${id}']`).first();
  // The pixel scale of the drawing: pixels per map millimetre, from the matrix of the overlay layer.
  const pixelsPerMm = () => page.evaluate(() => document.getElementById("layer-overlay").getScreenCTM().a);
  const select = async (id) => {
    await listed(id).click();
    await page.locator("#prop-rotate-degrees").waitFor({ timeout: 30000 });
  };
  const dragBy = async (id, dx, dy, { release = true } = {}) => {
    const box = await drawn(id).boundingBox();
    // The middle of the top edge of an area, the middle of a line.
    const from = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(from.x + dx / 2, from.y + dy / 2, { steps: 4 });
    await page.mouse.move(from.x + dx, from.y + dy, { steps: 4 });
    if (release) await page.mouse.up();
    return from;
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await openEvent();

  // Drag the area by 40 pixels to the right: it moves by 40 px divided by the scale.
  await select("oob-1");
  const scale = await pixelsPerMm();
  const before = pointsOf("oob-1");
  await dragBy("oob-1", 40, 0);
  await until(() => pointsOf("oob-1")[0][0] !== before[0][0], "the file holds the moved area");
  const moved = pointsOf("oob-1");
  assert.ok(Math.abs(moved[0][0] - before[0][0] - 40 / scale) < 0.3, `moved by ${moved[0][0] - before[0][0]} mm, expected ${40 / scale}`);
  assert.ok(Math.abs(moved[0][1] - before[0][1]) < 0.5, "no vertical move");
  await page.reload({ waitUntil: "domcontentloaded" });
  await openEvent();
  await select("oob-1");
  assert.deepEqual(pointsOf("oob-1"), moved, "still moved after a reload");

  // Undo takes the drag back in one step.
  await page.click("#undo-btn");
  await until(() => JSON.stringify(pointsOf("oob-1")) === JSON.stringify(before), "undo restores the area");

  // A click without movement changes nothing and writes no undo step.
  const clean = file();
  const area = await drawn("oob-1").boundingBox();
  await page.mouse.click(area.x + area.width / 2, area.y + area.height / 2);
  await pause(600);
  assert.equal(file(), clean, "a click writes nothing");
  assert.ok(await page.locator("#undo-btn").isDisabled(), "a click adds no undo step");
  assert.ok(await page.locator("#redo-btn").isEnabled(), "and does not clear the redo step");
  await page.click("#redo-btn");
  await until(() => JSON.stringify(pointsOf("oob-1")) === JSON.stringify(moved), "redo is still possible after a click");
  await page.click("#undo-btn");
  await until(() => JSON.stringify(pointsOf("oob-1")) === JSON.stringify(before), "undo again");

  // Escape during a drag restores the object and writes nothing.
  const untouched = file();
  await select("oob-1");
  await dragBy("oob-1", 60, 30, { release: false });
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await pause(600);
  assert.equal(file(), untouched, "Escape leaves the file as it was");

  // A drag that ends outside the map is refused and shows the text.
  const edge = await page.locator("#map-svg").boundingBox();
  await select("oob-1");
  await dragBy("oob-1", edge.width * 3, 0);
  await until(async () => /outside the map/i.test(await page.locator("body").innerText()), "the page says the drop is outside the map");
  assert.equal(file(), untouched, "a refused drop writes nothing");

  // A start is dragged like any object, and its course leg follows.
  await select("S1");
  const startBefore = pointsOf("S1")[0];
  await dragBy("S1", 30, 20);
  await until(() => pointsOf("S1")[0][0] !== startBefore[0], "the file holds the moved start");
  assert.ok(file().includes('start = "S1"'), "the course keeps its start");
  await page.click("#undo-btn");
  await until(() => pointsOf("S1")[0][0] === startBefore[0], "undo restores the start");

  // Rotate a boundary by 90 degrees about its centre in the panel.
  await select("boundary-1");
  const line = pointsOf("boundary-1");
  await page.fill("#prop-rotate-degrees", "90");
  await page.click("#prop-rotate-apply");
  await until(() => pointsOf("boundary-1")[0][0] !== line[0][0], "the file holds the rotated boundary");
  await page.reload({ waitUntil: "domcontentloaded" });
  await openEvent();
  const turned = pointsOf("boundary-1");
  assert.ok(Math.abs(turned[0][0] - turned[1][0]) < 0.01, "the boundary is vertical now");
  assert.ok(Math.abs(Math.abs(turned[0][1] - turned[1][1]) - 20) < 0.01, "and 20 mm long");
  await page.click("#undo-btn");
  await until(() => JSON.stringify(pointsOf("boundary-1")) === JSON.stringify(line), "undo restores the boundary");

  // A single point cannot be rotated without a pivot: the button is off and says why.
  await select("water-1");
  assert.ok(await page.locator("#prop-rotate-apply").isDisabled(), "rotate is off for one point");
  assert.ok(await page.locator("#prop-stretch-apply").isDisabled(), "stretch is off for one point");
  assert.match((await page.locator("#prop-rotate-apply").getAttribute("title")) ?? "", /one point/);

  // Stretch a line by 2 with the lock on: twice as long.
  await select("line-1");
  const short = pointsOf("line-1");
  assert.ok(await page.locator("#prop-stretch-lock").isChecked(), "the lock is on");
  await page.fill("#prop-stretch-x", "2");
  await page.click("#prop-stretch-apply");
  await until(() => Math.abs(pointsOf("line-1")[1][0] - pointsOf("line-1")[0][0] - 40) < 0.01, "the file holds the stretched line");
  await page.reload({ waitUntil: "domcontentloaded" });
  await openEvent();
  const long = pointsOf("line-1");
  assert.ok(Math.abs(long[1][0] - long[0][0] - 2 * (short[1][0] - short[0][0])) < 0.01, "twice as large");
  await page.click("#undo-btn");
  await until(() => JSON.stringify(pointsOf("line-1")) === JSON.stringify(short), "undo restores the line");

  assert.deepEqual(errors.filter((e) => !/Failed to load resource.*(422|400)/.test(e)), [], "no page errors");
});
