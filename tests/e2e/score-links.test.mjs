// SPDX-License-Identifier: AGPL-3.0-or-later

// The Score panel: add a mandatory link between two controls, remove it, and take back the rejection of a site from the list. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test, { after, before } from "node:test";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const example = path.join(root, "examples/gleisdreieck");
const BIN = process.env.FREEMAPPER_COURSEPLAN_BIN;
const CHROME = process.env.CHROME;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-score-links-"));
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

test("a score link is added and removed, and a rejected site is taken back", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "event");
  fs.mkdirSync(dir);
  for (const f of ["gleisdreieck.omap", "gleisdreieck-score.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "gleisdreieck-score.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  execFileSync(BIN, ["--lang", "en", "score", "reject", project, "--at", "10,-100"], { env });
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && !m.text().includes("422") && errors.push(m.text()));

  const file = () => fs.readFileSync(project, "utf8");
  const links = () => [...file().matchAll(/\[\[courses\.links\]\]/g)].length;
  const rejected = () => {
    const m = file().match(/^rejected_sites = \[(.*)\]$/m);
    return m ? (m[1].match(/\[/g) ?? []).length : 0;
  };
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
  await page.locator("#score-link-add").waitFor({ timeout: 30000 });
  assert.equal(links(), 0);

  // The same control twice is refused by the tool; its sentence shows in the banner and nothing is written.
  const before = file();
  await page.selectOption("#score-link-a", "44");
  await page.selectOption("#score-link-b", "44");
  await page.click("#score-link-add");
  await page.locator("#banner:not(:empty)").waitFor({ timeout: 30000 });
  assert.equal(file(), before, "a refused link writes nothing");

  // Two different controls give a link, listed with a remove button.
  await page.selectOption("#score-link-a", "44");
  await page.selectOption("#score-link-b", "35");
  await page.click("#score-link-add");
  await until(() => links() === 1, "the file holds the link");
  await page.locator("#score-link-remove-0").waitFor({ timeout: 30000 });
  await page.click("#score-link-remove-0");
  await until(() => links() === 0, "the link is gone");

  // The rejected site is listed; the button takes it back.
  assert.equal(rejected(), 1);
  await page.locator("#score-unreject-0").waitFor({ timeout: 30000 });
  await page.click("#score-unreject-0");
  await until(() => rejected() === 0, "the rejection is gone");
  await page.locator("#score-unreject-0").waitFor({ state: "detached", timeout: 30000 });

  // Undo brings the rejection back.
  await page.click("#undo-btn");
  await until(() => rejected() === 1, "undo restores the rejection");
  assert.deepEqual(errors, [], "no page errors");
});
