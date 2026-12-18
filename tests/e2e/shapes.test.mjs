// SPDX-License-Identifier: AGPL-3.0-or-later

// Rectangle and ellipse special objects in a real browser (ADR 0133): both are drawn with two corner clicks, the
// Look block changes their outline and the corner radius of a rectangle, a double line is two outlines, rotate is
// off for both, and the inside of a shape takes no click. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see
// e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-shapes-"));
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


async function session() {
  const dir = fs.mkdtempSync(path.join(scratch, "event-"));
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const cli = (...args) => {
    const done = spawnSync(BIN, ["--lang", "en", ...args], { encoding: "utf8", env: { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") } });
    assert.equal(done.status, 0, `${args.join(" ")}: ${done.stderr}`);
  };
  return { dir, project, cli };
}

async function open(s) {
  const proc = spawn(BIN, ["--lang", "en", "edit", s.project, "--no-browser"], {
    env: { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(s.dir, "config") },
  });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  const file = () => fs.readFileSync(s.project, "utf8");
  const until = async (check, what) => {
    for (let i = 0; i < 60; i++) {
      if (await check()) return;
      await pause(200);
    }
    assert.fail(`timed out: ${what}`);
  };
  const block = (id) => {
    const found = file().split("[[specials]]").find((b) => b.includes(`id = "${id}"`));
    assert.ok(found, `${id} in the file`);
    return found;
  };
  const at = async (fx, fy) => {
    const box = await page.locator("#map-svg").boundingBox();
    return { x: box.x + box.width * fx, y: box.y + box.height * fy };
  };
  const clickAt = async (fx, fy) => {
    const p = await at(fx, fy);
    await page.mouse.click(p.x, p.y);
  };
  const chooseKind = async (kind) => {
    await page.click("#tool-special");
    await page.selectOption("#special-kind", kind);
  };
  const listed = (id) => page.locator(`li[data-key='special:${id}']`);
  const drawn = (id) => page.locator(`[data-kind='special'][data-id='${id}']`).first();
  const select = async (id) => {
    await listed(id).click();
    await page.locator("#prop-delete").waitFor({ timeout: 30000 });
  };
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  return { page, errors, file, until, block, at, clickAt, chooseKind, listed, drawn, select };
}

test("draws a rectangle and an ellipse with two corner clicks each", { skip, timeout: 300000 }, async () => {
  const e = await open(await session());
  await e.chooseKind("rectangle");
  await e.clickAt(0.30, 0.30);
  await e.clickAt(0.42, 0.38);
  await e.until(() => /kind = "rectangle"/.test(e.file()), "the file holds the rectangle");
  await e.listed("rectangle-1").waitFor({ timeout: 30000 });
  await e.chooseKind("ellipse");
  await e.clickAt(0.50, 0.30);
  await e.clickAt(0.62, 0.38);
  await e.until(() => /kind = "ellipse"/.test(e.file()), "the file holds the ellipse");
  await e.listed("ellipse-1").waitFor({ timeout: 30000 });
  assert.equal(await e.drawn("rectangle-1").locator("rect.shape-line").count(), 1, "one outline rect");
  assert.equal(await e.drawn("ellipse-1").locator("ellipse.shape-line").count(), 1, "one outline ellipse");
  await e.page.click("#undo-btn");
  await e.until(() => !/kind = "ellipse"/.test(e.file()), "undo takes the ellipse back in one step");
  assert.match(e.file(), /kind = "rectangle"/);
  assert.deepEqual(e.errors, [], "no page errors");
});

test("the Look block sets kind, width and corner radius of a rectangle", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "rectangle", "--id", "R1", "--from", "-60,-60", "--to", "-30,-40");
  const e = await open(s);
  await e.select("R1");
  await e.page.selectOption("#prop-line-kind", "dashed");
  await e.page.fill("#prop-line-width", "0.6");
  await e.page.fill("#prop-line-gap", "1.2");
  await e.page.fill("#prop-line-dash", "2.5");
  await e.page.fill("#prop-line-radius", "3");
  await e.page.click("#prop-line-look-apply");
  await e.until(() => /corner_radius_mm = 3/.test(e.file()), "the file holds the radius");
  assert.match(e.file(), /kind = "dashed"/);
  assert.match(e.file(), /gap_mm = 1\.2/);
  assert.match(e.file(), /dash_mm = 2\.5/);
  const rect = e.drawn("R1").locator("rect.shape-line");
  assert.ok(Number(await rect.getAttribute("rx")) > 0, "the corners are rounded");
  assert.ok(await rect.getAttribute("stroke-dasharray"), "the outline is dashed");
  await e.page.click("#undo-btn");
  await e.until(() => !/corner_radius_mm/.test(e.file()), "undo takes the look back");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("an ellipse has no radius field and a double outline has two ellipses", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "ellipse", "--id", "E1", "--from", "-60,-60", "--to", "-30,-40");
  const e = await open(s);
  await e.select("E1");
  assert.equal(await e.page.locator("#prop-line-radius").count(), 0, "no radius field for an ellipse");
  await e.page.selectOption("#prop-line-kind", "double");
  await e.page.fill("#prop-line-width", "0.5");
  await e.page.fill("#prop-line-gap", "0.4");
  await e.page.click("#prop-line-look-apply");
  await e.until(() => /kind = "double"/.test(e.file()), "the file holds the double outline");
  await e.until(async () => (await e.drawn("E1").locator("ellipse.shape-line").count()) === 2, "two outlines are drawn");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("rotate is off for a rectangle and an ellipse, stretch is on", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "rectangle", "--id", "R1", "--from", "-60,-60", "--to", "-30,-40");
  s.cli("special", "add", s.project, "--kind", "ellipse", "--id", "E1", "--from", "-20,-60", "--to", "10,-40");
  const e = await open(s);
  for (const id of ["R1", "E1"]) {
    await e.select(id);
    await e.page.locator("#prop-rotate-degrees").waitFor({ timeout: 30000 });
    assert.ok(await e.page.locator("#prop-rotate-degrees").isDisabled(), `${id}: the rotate field is off`);
    assert.ok(await e.page.locator("#prop-rotate-apply").isDisabled(), `${id}: the rotate button is off`);
  }
  const before = e.block("R1");
  await e.select("R1");
  await e.page.fill("#prop-stretch-x", "2");
  await e.page.click("#prop-stretch-apply");
  await e.until(() => e.block("R1") !== before, "the stretched rectangle is in the file");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("the inside of a rectangle takes no click, its outline does", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "rectangle", "--id", "R1", "--from", "-80,-80", "--to", "80,80");
  const e = await open(s);
  const hit = e.drawn("R1").locator("rect.hit-shape");
  const box = await hit.boundingBox();
  assert.ok(box, "the hit outline is drawn");
  const pointerEvents = await hit.evaluate((n) => getComputedStyle(n).pointerEvents);
  assert.equal(pointerEvents, "stroke", "only the outline takes clicks");
  const line = await e.drawn("R1").locator("rect.shape-line").evaluate((n) => getComputedStyle(n).pointerEvents);
  assert.equal(line, "none");
  assert.deepEqual(e.errors, [], "no page errors");
});
