// SPDX-License-Identifier: AGPL-3.0-or-later

// The special object kinds boundary, line, white-out and text in a real browser: draw each one, find it in the
// list and in the drawing after a reload, change a text in the properties panel, undo, and cancel a drawing with
// Escape. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-specials-"));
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

test("boundary, line, white-out and text are drawn, listed, edited and undone in the editor", { skip, timeout: 300000 }, async () => {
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
  const openEvent = async () => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  };
  // A point of the drawing at a share of its width and height, kept inside the middle of the map.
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
  const drawn = (id) => page.locator(`[data-kind='special'][data-id='${id}']`);
  const listed = (id) => page.locator(`li[data-key='special:${id}']`);

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await openEvent();

  // Escape during a drawing throws it away and writes nothing.
  const first = file();
  await chooseKind("boundary");
  await clickAt(0.4, 0.4);
  await clickAt(0.5, 0.4);
  await page.keyboard.press("Escape");
  await pause(500);
  assert.equal(file(), first, "Escape leaves the file as it was");

  // A boundary: three clicks and Enter.
  await chooseKind("boundary");
  await clickAt(0.40, 0.40);
  await clickAt(0.50, 0.40);
  await clickAt(0.50, 0.46);
  await page.keyboard.press("Enter");
  await until(() => /kind = "boundary"/.test(file()), "the file holds the boundary");

  // A line: three clicks and Enter.
  await chooseKind("line");
  await clickAt(0.40, 0.50);
  await clickAt(0.48, 0.52);
  await clickAt(0.55, 0.50);
  await page.keyboard.press("Enter");
  await until(() => /kind = "line"/.test(file()), "the file holds the line");

  // A white-out: two clicks and a double click.
  await chooseKind("white_out");
  await clickAt(0.40, 0.58);
  await clickAt(0.48, 0.58);
  const corner = await at(0.48, 0.64);
  await page.mouse.dblclick(corner.x, corner.y);
  await until(() => /kind = "white_out"/.test(file()), "the file holds the white-out");

  // A text: the text field says Wasser, one click puts it.
  await chooseKind("text");
  await page.fill("#special-text", "Wasser");
  await clickAt(0.55, 0.40);
  await until(() => /text = "Wasser"/.test(file()), "the file holds the text");

  const ids = ["boundary-1", "line-1", "white-out-1", "text-1"];
  const everythingIsThere = async () => {
    for (const id of ids) {
      await listed(id).waitFor({ timeout: 30000 });
      await drawn(id).first().waitFor({ state: "attached", timeout: 30000 });
    }
    assert.equal(await page.locator("[data-kind='special'][data-id='text-1'] text.special-text").first().textContent(), "Wasser");
  };
  await everythingIsThere();
  await page.reload({ waitUntil: "domcontentloaded" });
  await openEvent();
  await page.locator("[data-key='course:A']").click();
  await everythingIsThere();

  // Select the text and change it in the panel.
  await listed("text-1").click();
  await page.locator("#prop-text").waitFor({ timeout: 30000 });
  await page.fill("#prop-text", "Quelle");
  await page.click("#prop-text-apply");
  await until(() => /text = "Quelle"/.test(file()), "the file holds the new text");
  await page.reload({ waitUntil: "domcontentloaded" });
  await openEvent();
  await page.locator("[data-key='course:A']").click();
  await until(
    async () => (await page.locator("[data-kind='special'][data-id='text-1'] text.special-text").first().textContent().catch(() => "")) === "Quelle",
    "the drawing shows the new text after a reload",
  );

  // Undo takes the change back.
  await page.click("#undo-btn");
  await until(() => /text = "Wasser"/.test(file()) && !/Quelle/.test(file()), "undo restores the text");

  assert.deepEqual(errors, [], "no page errors");
});
