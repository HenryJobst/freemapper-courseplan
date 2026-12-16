// SPDX-License-Identifier: AGPL-3.0-or-later

// The map issue point in a real browser (ADR 0131): the leg from the start offers it before or after the start, a
// course takes one, and both can be removed again. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh);
// freemapper-print is not used here.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test, { after, before } from "node:test";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const example = path.join(root, "examples/rummelsburger-bucht");
const scoreExample = path.join(root, "examples/gleisdreieck");
const BIN = process.env.FREEMAPPER_COURSEPLAN_BIN;
const CHROME = process.env.CHROME;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-issue-"));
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

test("a map issue point goes before or after the start and is removed again", { skip, timeout: 300000 }, async () => {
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

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:A']").click();
  const firstLeg = async () => {
    await page.locator("[data-key='course:A']").click();
    await pause(1500);
    // The page hit-tests legs by position: click a point a third along the drawn leg.
    const at = await page.locator("#layer-overlay [data-kind='leg'][data-id='A:0']").first().evaluate((line) => {
      const p = line.getPointAtLength(line.getTotalLength() / 3).matrixTransform(line.getScreenCTM());
      return { x: p.x, y: p.y };
    });
    await page.mouse.click(at.x, at.y);
    await page.locator("#prop-add-exchange").waitFor({ timeout: 30000 });
  };

  for (const side of ["before", "after"]) {
    await firstLeg();
    await page.click(`#prop-add-issue-${side}`);
    await until(() => file().includes('code = "ISSUE1"'), `the point ${side} the start is stored`);
    assert.equal(file().includes("map_issue ="), side === "before", file());
    await firstLeg();
    assert.equal(await page.locator("#prop-add-issue-before").count(), 0, "a course takes one point");
    await page.locator("[data-key='control:ISSUE1']").click();
    await page.click("#prop-remove-issue");
    await until(() => !file().includes('code = "ISSUE1"'), `the point ${side} the start is gone`);
  }
  assert.deepEqual(errors, [], "no page errors");
});

test("a score course takes its map issue point before the start", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "score");
  fs.mkdirSync(dir);
  for (const f of ["gleisdreieck.omap", "gleisdreieck-score.courseplan.toml"]) fs.copyFileSync(path.join(scoreExample, f), path.join(dir, f));
  const project = path.join(dir, "gleisdreieck-score.courseplan.toml");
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

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  await page.locator("[data-key='course:Score 32']").click();
  await page.click("#prop-add-issue-before");
  await until(() => file().includes("map_issue ="), "the point before the start is stored");
  await page.locator("[data-key='control:ISSUE1']").click();
  await page.click("#prop-remove-issue");
  await until(() => !file().includes('code = "ISSUE1"'), "the point is gone");
  assert.deepEqual(errors, [], "no page errors");
});
