// SPDX-License-Identifier: AGPL-3.0-or-later

// The description panel of a start and a finish in a real browser: pick a symbol and type a text at the start, pick
// the finish symbol, reload the page, and both are still there; the file on disk holds them. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see
// e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-startdesc-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});
after(async () => {
  await browser?.close();
  for (const p of procs) p.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("a start and a finish are described, saved and still there after a reload", { skip, timeout: 300000 }, async () => {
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

  const select = async (id) => {
    await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
    const item = page.locator(`[data-key='special:${id}']`);
    if (!(await item.isVisible())) await page.locator("[data-key='group:specials']").click();
    await item.click();
  };
  const fileHas = async (text) => {
    for (let i = 0; i < 50; i++) {
      if (fs.readFileSync(project, "utf8").includes(text)) return true;
      await new Promise((r) => setTimeout(r, 200));
    }
    return false;
  };

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await select("S1");
  await page.locator("#desc-f-text").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#desc-f-text").inputValue(), "", "no text yet");
  await page.fill("#desc-f-text", "5x5|3 Gebäude");
  await page.keyboard.press("Enter");
  assert.ok(await fileHas('f_text = "5x5|3 Gebäude"'), "the project file holds the start text");
  // A symbol in column D.
  await page.locator("#desc-sum-d").click();
  const first = page.locator("#pick-list-d button[data-symbol]:not([data-symbol=''])").first();
  await first.waitFor({ timeout: 30000 });
  const symbol = await first.getAttribute("data-symbol");
  await first.click();
  assert.ok(await fileHas(`d = "${symbol}"`), "the project file holds the start symbol");

  // A finish has column C only, and no text.
  await select("F1");
  await page.locator("#desc-c").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#desc-d").count(), 0, "a finish has no column D");
  assert.equal(await page.locator("#desc-f-text").count(), 0, "a finish has no text");
  await page.locator("#desc-sum-c").click();
  const options = page.locator("#pick-list-c button[data-symbol]:not([data-symbol=''])");
  await options.first().waitFor({ timeout: 30000 });
  assert.equal(await options.count(), 3, "three finish symbols");
  const finish = await options.nth(1).getAttribute("data-symbol");
  await options.nth(1).click();
  assert.ok(await fileHas(`c = "${finish}"`), "the project file holds the finish symbol");

  await page.reload({ waitUntil: "domcontentloaded" });
  await select("S1");
  await page.locator("#desc-f-text").waitFor({ timeout: 30000 });
  assert.equal(await page.locator("#desc-f-text").inputValue(), "5x5|3 Gebäude", "the start text survives a reload");
  assert.match(await page.locator("#desc-sum-d").innerText(), new RegExp(symbol.replace(".", "\\.")), "the start symbol survives");
  await select("F1");
  await page.locator("#desc-c").waitFor({ timeout: 30000 });
  assert.match(await page.locator("#desc-sum-c").innerText(), new RegExp(finish.replace(".", "\\.")), "the finish symbol survives");
  assert.deepEqual(errors, [], "no page errors");
});
