// SPDX-License-Identifier: AGPL-3.0-or-later

// Course data and partial flagging in the editor. The pure helpers of the page (coursedata.js, bends.js) are tested
// without any program; the rest runs in a real browser: set the course data, see a refusal keep the old value, flag a
// part of a leg, drag, insert and remove bends and see the flag follow its bend. Needs FREEMAPPER_COURSEPLAN_BIN and
// CHROME for the browser part (see e2e.sh); freemapper-print is not used here. E2E_SHOTS=<folder> keeps screenshots.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test, { after, before } from "node:test";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const example = path.join(root, "examples/rummelsburger-bucht");
const web = path.join(root, "crates/freemapper-courseplan-cli/web/js");
const BIN = process.env.FREEMAPPER_COURSEPLAN_BIN;
const CHROME = process.env.CHROME;
const SHOTS = process.env.E2E_SHOTS;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-data-"));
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

test("a flag follows its bend when another bend is inserted or removed", async () => {
  const { flagAfterBendInserted, flagAfterBendRemoved, legBody } = await import(path.join(web, "bends.js"));
  assert.deepEqual(flagAfterBendRemoved("end", 2, 0), { flag: "end", flagBend: 1, dropped: false });
  assert.deepEqual(flagAfterBendRemoved("end", 1, 2), { flag: "end", flagBend: 1, dropped: false });
  assert.deepEqual(flagAfterBendRemoved("end", 1, 1), { flag: null, flagBend: null, dropped: true });
  assert.deepEqual(flagAfterBendRemoved(null, null, 0), { flag: null, flagBend: null, dropped: false });
  assert.deepEqual(flagAfterBendInserted("middle", 1, 0), { flag: "middle", flagBend: 2 });
  assert.deepEqual(flagAfterBendInserted("middle", 1, 1), { flag: "middle", flagBend: 2 });
  assert.deepEqual(flagAfterBendInserted("middle", 1, 2), { flag: "middle", flagBend: 1 });
  assert.deepEqual(flagAfterBendInserted(null, null, 0), { flag: null, flagBend: null });
  // A partial flag goes out counted from 1 and without `taped`; without one, `taped` says all or nothing.
  const bends = [{ x: 1, y: 2 }];
  assert.deepEqual(legBody("A", 2, bends, false, "end", 0), { name: "A", after: 2, bends, flag: "end", flag_bend: 1 });
  assert.deepEqual(legBody("A", 0, bends, true), { name: "A", from_start: true, bends, taped: true });
});

test("the bodies of the course data panel and the flagging choice", async () => {
  const { detailsBody, flagBody, parseWhole, parseLength, flaggedPart, flagAnchor } = await import(path.join(web, "coursedata.js"));
  assert.deepEqual(detailsBody("A", "secondary_title", "  "), { name: "A", no_secondary_title: true });
  assert.deepEqual(detailsBody("A", "secondary_title", " Long "), { name: "A", secondary_title: "Long" });
  assert.deepEqual(detailsBody("A", "length_override_m", null), { name: "A", no_length_override: true });
  assert.deepEqual(detailsBody("A", "length_override_m", 4100), { name: "A", length_override_m: 4100 });
  assert.deepEqual(detailsBody("A", "load", null), { name: "A", no_load: true });
  assert.deepEqual(detailsBody("A", "load", 0), { name: "A", load: 0 });
  assert.deepEqual(detailsBody("A", "hide_from_reports", false), { name: "A", hide_from_reports: false });
  assert.deepEqual(detailsBody("A", "first_control_number", 5), { name: "A", first_control_number: 5 });

  assert.equal(parseWhole(" 12 "), 12);
  assert.equal(parseWhole("0"), 0);
  for (const bad of ["1.5", "-1", "", "x", "1e3"]) assert.equal(parseWhole(bad), null, bad);
  assert.equal(parseLength("4100,5"), 4100.5);
  assert.equal(parseLength("0"), 0);
  for (const bad of ["", "4 km", "1e12"]) assert.equal(parseLength(bad), null, bad);

  const bends = [{ x: 10, y: 0 }];
  assert.deepEqual(flagBody("A", 1, bends, "none", 0), { name: "A", after: 1, bends, taped: false });
  assert.deepEqual(flagBody("A", 1, bends, "all", 0), { name: "A", after: 1, bends, taped: true });
  assert.deepEqual(flagBody("A", 1, bends, "middle", 0), { name: "A", after: 1, bends, flag: "middle", flag_bend: 1 });

  // The flagged part of a drawn piece: the polyline is cut at the bend, also when gaps cut the piece apart.
  const points = [[0, 0], [10, 0], [10, 10]];
  assert.deepEqual(flaggedPart(points, [[2, 0], [10, 0], [10, 8]], "beginning", 0), [[2, 0], [10, 0]]);
  assert.deepEqual(flaggedPart(points, [[2, 0], [10, 0], [10, 8]], "end", 0), [[10, 0], [10, 8]]);
  assert.deepEqual(flaggedPart(points, [[2, 0], [6, 0]], "beginning", 0), [[2, 0], [6, 0]]);
  assert.equal(flaggedPart(points, [[2, 0], [6, 0]], "end", 0), null);
  assert.deepEqual(flaggedPart(points, [[10, 3], [10, 8]], "end", 0), [[10, 3], [10, 8]]);
  assert.equal(flaggedPart(points, [[2, 0], [10, 0]], "middle", 0), null);
  // A leg no longer than its two symbols has nothing drawn; the middle marker still sits at the bend.
  for (const flag of ["beginning", "end", "middle"]) {
    assert.equal(flaggedPart(points, [], flag, 0), null, flag);
    assert.equal(flaggedPart(points, [[2, 0]], flag, 0), null, flag);
  }
  assert.deepEqual(flagAnchor(points, "middle", 0), [10, 0]);
});

test("course data and partial flagging in the editor", { skip, timeout: 300000 }, async () => {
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
  // The refused first number is a 422, which the browser logs by itself.
  page.on("console", (m) => m.type() === "error" && !/status of 422/.test(m.text()) && errors.push(m.text()));

  const api = async (what) => (await context.request.get(new URL(what, url).href)).json();
  const courseA = async () => (await api("api/state")).courses.find((c) => c.name === "A");
  const legOne = async () => (await api("api/overlay?course=A")).legs.find((l) => l.after === 1);
  const until = async (check, what) => {
    for (let i = 0; i < 60; i++) {
      if (await check()) return;
      await pause(200);
    }
    assert.fail(`timed out: ${what}`);
  };
  const shot = async (name) => {
    if (SHOTS) await page.screenshot({ path: path.join(SHOTS, `${name}.png`) });
  };
  const openCourse = async () => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
    await page.locator("[data-key='course:A']").click();
    await page.locator("#prop-first-number").waitFor({ timeout: 30000 });
  };
  // Does one thing that writes and waits until the page has loaded the project again and rebuilt the panels.
  const settled = async (action) => {
    const reloaded = page.waitForResponse((r) => r.url().includes("api/overlay"), { timeout: 30000 });
    await action();
    await reloaded;
    await pause(150);
  };
  const commit = (id, text) => settled(async () => {
    await page.fill(id, text);
    await page.press(id, "Enter");
  });
  const choose = (value) => settled(() => page.selectOption("#prop-flagging", value));
  const firstNumbers = async () =>
    (await page.locator("#layer-overlay .number text").allTextContents()).slice(0, 2);
  const undo = () => settled(() => page.click("#undo-btn"));

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await openCourse();

  // First control number: the overlay counts from it; 0 is refused in the server's words and the old value stays.
  await commit("#prop-first-number", "5");
  await until(async () => (await firstNumbers()).join() === "5,6", "the numbers count from 5");
  await commit("#prop-first-number", "0");
  await page.locator("#banner").filter({ hasText: "first control number" }).waitFor({ timeout: 30000 });
  await until(async () => (await page.inputValue("#prop-first-number")) === "5", "the old value is back");
  assert.equal((await courseA()).first_control_number, 5);
  await undo();
  await until(async () => (await firstNumbers()).join() === "1,2", "undo restores the numbers");

  // Length override: the list shows the reported and the measured length.
  const measured = Math.round((await courseA()).measured_length_m);
  await commit("#prop-length-override", "4100");
  await page.locator("#props dd").filter({ hasText: /^4100 m$/ }).waitFor({ timeout: 30000 });
  await page.locator("#props dd").filter({ hasText: new RegExp(`^${measured} m$`) }).waitFor({ timeout: 30000 });

  // Title, load and the hide box survive a reload; one undo step per change.
  await commit("#prop-secondary-title", "Long course");
  await until(async () => (await courseA()).secondary_title === "Long course", "the title is stored");
  await commit("#prop-load", "40");
  await until(async () => (await courseA()).load === 40, "the load is stored");
  await settled(() => page.check("#prop-hide-from-reports"));
  await until(async () => (await courseA()).hide_from_reports === true, "the box is stored");
  await shot("course-data");
  await page.reload({ waitUntil: "domcontentloaded" });
  await openCourse();
  assert.equal(await page.inputValue("#prop-load"), "40");
  assert.equal(await page.inputValue("#prop-secondary-title"), "Long course");
  assert.equal(await page.inputValue("#prop-length-override"), "4100");
  assert.ok(await page.isChecked("#prop-hide-from-reports"));
  await undo();
  await until(async () => (await courseA()).hide_from_reports === false, "undo unchecks the box");
  assert.equal((await courseA()).load, 40, "undo takes one step");

  // A leg without bends cannot be flagged in part.
  const lines = page.locator("polyline.leg[data-id='A:1']");
  await lines.first().waitFor({ state: "attached", timeout: 30000 });
  // The screen point at `fraction` of the drawn leg.
  const along = (fraction) => lines.first().evaluate((el, f) => {
    const p = el.getPointAtLength(el.getTotalLength() * f);
    const m = el.getScreenCTM();
    return { x: p.x * m.a + p.y * m.c + m.e, y: p.x * m.b + p.y * m.d + m.f };
  }, fraction);
  const middle = await along(0.5);
  await page.mouse.click(middle.x, middle.y);
  await page.locator("#prop-flagging").waitFor({ timeout: 30000 });
  for (const value of ["beginning", "end", "middle"]) {
    assert.ok(await page.locator(`#prop-flagging option[value='${value}']`).isDisabled(), `${value} needs a bend`);
  }
  assert.ok(await page.locator("#prop-flag-bend").isDisabled());

  const drag = async (from, dx, dy, finish = true) => {
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(from.x + dx, from.y + dy, { steps: 6 });
    if (finish) await page.mouse.up();
  };
  const centreOf = async (selector) => {
    const box = await page.locator(selector).boundingBox();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };
  const flagged = page.locator("#layer-overlay polyline.flag-part");
  const letter = page.locator("#layer-overlay text.flag-letter");
  const bendAt = (i) => `[data-kind='bend'][data-id='1:${i}']`;

  // Drag a bend into the leg, then flag its beginning.
  await settled(() => drag(middle, 30, 25));
  await until(async () => (await legOne()).bends.length === 1, "the bend is stored");
  await choose("beginning");
  await until(async () => (await legOne()).flag === "beginning", "the part is stored");
  await flagged.first().waitFor({ state: "attached", timeout: 30000 });
  assert.equal(await letter.textContent(), "B");
  await shot("flag-beginning");

  // Dragging the flagged bend keeps the flag.
  const moved = (await legOne()).bends[0];
  const held = await centreOf(bendAt(0));
  await settled(() => drag(held, 10, 12));
  await until(async () => (await legOne()).bends[0].x !== moved.x, "the bend moved");
  assert.deepEqual([(await legOne()).flag, (await legOne()).flag_bend], ["beginning", 0]);

  // A new bend before it: the flag stays on its bend. Escape during such a drag changes nothing.
  const drawn = await flagged.first().getAttribute("points");
  const storedText = fs.readFileSync(project, "utf8");
  await drag(await along(0.2), 12, -18, false);
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await pause(800);
  assert.equal(fs.readFileSync(project, "utf8"), storedText, "Escape writes nothing");
  // The page draws the leg centre to centre until its next load, so only the flagged bend's end is compared.
  const endOf = (points) => points.split(" ").at(-1).split(",").map((v) => Number(v).toFixed(2)).join();
  assert.equal(endOf(await flagged.first().getAttribute("points")), endOf(drawn), "Escape puts the flag back");
  const split = await along(0.2);
  await settled(() => drag(split, 12, -18));
  await until(async () => (await legOne()).bends.length === 2, "the second bend is stored");
  assert.deepEqual([(await legOne()).flag, (await legOne()).flag_bend], ["beginning", 1]);

  // Removing the other bend: the flag follows its own.
  const first = await centreOf(bendAt(0));
  await page.mouse.click(first.x, first.y);
  await settled(() => page.keyboard.press("Delete"));
  await until(async () => (await legOne()).bends.length === 1, "the first bend is gone");
  assert.deepEqual([(await legOne()).flag, (await legOne()).flag_bend], ["beginning", 0]);

  // The other kinds draw too: the end of the leg, and a marker in the middle.
  await choose("end");
  await until(async () => (await letter.textContent()) === "E", "the letter is E");
  await choose("middle");
  await until(async () => (await letter.textContent()) === "M", "the letter is M");
  await page.locator("#layer-overlay path.flag-marker").waitFor({ state: "attached", timeout: 30000 });
  assert.equal(await flagged.count(), 0, "the middle has no flagged line");
  await shot("flag-middle");

  // Removing the flagged bend clears the flag and says so; undo brings both back.
  const last = await centreOf(bendAt(0));
  await page.mouse.click(last.x, last.y);
  await settled(() => page.keyboard.press("Delete"));
  await until(async () => (await legOne()).bends.length === 0, "the flagged bend is gone");
  assert.equal((await legOne()).flag, null);
  await page.locator("#status-message").filter({ hasText: "partial flagging" }).waitFor({ timeout: 30000 });
  assert.equal(await letter.count(), 0);
  await undo();
  await until(async () => (await legOne()).flag === "middle", "undo restores bend and flag");

  // The whole leg, and none.
  const again = await along(0.3);
  await page.mouse.click(again.x, again.y);
  await page.locator("#prop-flagging").waitFor({ timeout: 30000 });
  await choose("all");
  await until(async () => (await legOne()).taped === true && (await legOne()).flag === null, "all of the leg");
  await choose("none");
  await until(async () => (await legOne()).taped === false, "nothing of the leg");
  assert.deepEqual(errors, [], "no page errors");
});
