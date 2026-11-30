// SPDX-License-Identifier: AGPL-3.0-or-later

// Circle gaps and leg gaps in a real browser: add a gap to a control circle and see the open arc, reload and find it
// again, drag an end handle, press Escape during a drag, delete a gap with the Delete key, and cut a leg. Needs
// FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-gaps-"));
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

test("circle gaps and leg gaps are added, dragged, cancelled and removed in the editor", { skip, timeout: 300000 }, async () => {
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
  // The circle of control 31 in the drawing: its arcs path exists only while the control has a gap.
  const arcs = () => page.locator("[data-kind='control'][data-id='31'] path.arcs");
  const handle = (id) => page.locator(`[data-kind='gap-handle'][data-id='${id}']`);
  const centreOf = async (locator) => {
    const box = await locator.boundingBox();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };
  const openCourse = async () => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
    await page.locator("[data-key='course:A']").click();
    await page.locator("[data-key='control:31']").click();
    await page.locator("#gap-add").waitFor({ timeout: 30000 });
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await openCourse();
  assert.equal(await arcs().count(), 0, "no gap yet");

  // Add a gap: the circle opens, the file holds it, and it is still there after a reload.
  await page.click("#gap-add");
  await arcs().waitFor({ timeout: 30000 });
  await until(() => /circle_gaps = \[\[/.test(file()), "the project file holds the circle gap");
  const stored = file().match(/circle_gaps = (\[\[.*?\]\])/)[1];
  await page.reload({ waitUntil: "domcontentloaded" });
  await openCourse();
  await arcs().waitFor({ timeout: 30000 });
  const arcBefore = await arcs().getAttribute("d");

  // Drag the end handle: the arc changes and the file follows.
  const end = handle("31:0:end");
  await end.waitFor({ timeout: 30000 });
  const from = await centreOf(end);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + 12, from.y + 12, { steps: 6 });
  await page.mouse.up();
  await until(() => /circle_gaps = \[\[/.test(file()) && file().match(/circle_gaps = (\[\[.*?\]\])/)[1] !== stored, "the dragged gap is stored");
  await until(async () => (await arcs().getAttribute("d")) !== arcBefore, "the arc changes");

  // Escape during a drag puts the handle back and writes nothing.
  const storedMoved = file();
  const again = await centreOf(handle("31:0:end"));
  await page.mouse.move(again.x, again.y);
  await page.mouse.down();
  await page.mouse.move(again.x + 20, again.y - 10, { steps: 6 });
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await pause(800);
  assert.equal(file(), storedMoved, "Escape leaves the file as it was");
  const back = await centreOf(handle("31:0:end"));
  assert.ok(Math.hypot(back.x - again.x, back.y - again.y) < 1.5, "the handle is back where it was");

  // Delete on a chosen handle removes its gap.
  const chosen = await centreOf(handle("31:0:start"));
  await page.mouse.click(chosen.x, chosen.y);
  await page.keyboard.press("Delete");
  await until(() => !/circle_gaps/.test(file()), "the gap is gone from the file");
  await until(async () => (await arcs().count()) === 0, "the circle is whole again");

  // A leg: click it, add a gap, and the line breaks into two pieces.
  const leg = page.locator("polyline.leg[data-id='A:1']");
  await leg.first().waitFor({ state: "attached", timeout: 30000 });
  const middle = await leg.first().evaluate((el) => {
    const p = el.getPointAtLength(el.getTotalLength() / 2);
    const m = el.getScreenCTM();
    return { x: p.x * m.a + p.y * m.c + m.e, y: p.x * m.b + p.y * m.d + m.f };
  });
  assert.equal(await leg.count(), 1, "one piece before the gap");
  await page.mouse.click(middle.x, middle.y);
  await page.locator("#gap-add").waitFor({ timeout: 30000 });
  await page.click("#gap-add");
  await until(async () => (await page.locator("polyline.leg[data-id='A:1']").count()) === 2, "the leg has a break");
  await until(() => /leg_gaps = \[\[/.test(file()), "the project file holds the leg gap");
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:A']").click();
  await until(async () => (await page.locator("polyline.leg[data-id='A:1']").count()) === 2, "the break survives a reload");
  assert.deepEqual(errors, [], "no page errors");
});
