// SPDX-License-Identifier: AGPL-3.0-or-later

// The reports dialog in a real browser: open it, read the course summary, switch tabs, close it with the button
// and with Escape. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.
// E2E_SHOTS=<folder> keeps screenshots.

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
const SHOTS = process.env.E2E_SHOTS;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-reports-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});
after(async () => {
  await browser?.close();
  for (const p of procs) p.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("the reports dialog shows the course summary of the saved project", { skip, timeout: 300000 }, async () => {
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
  const api = async (what) => (await context.request.get(new URL(what, url).href)).json();
  const cells = (row) => page.locator("#reports-tables tbody tr").nth(row).locator("td").allTextContents();

  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  const first = (await api("api/report/courses")).courses[0];

  await page.click("#reports-btn");
  await page.locator("#reports-tables tbody tr").first().waitFor({ timeout: 30000 });
  assert.deepEqual(await cells(0), [
    first.name,
    "Individual",
    String(first.controls),
    String(first.length_m),
    String(first.climb_m ?? ""),
    String(first.load ?? ""),
    first.classes.join(", "),
  ]);
  if (SHOTS) await page.screenshot({ path: path.join(SHOTS, "reports-courses.png") });

  await page.click("#reports-tab-leg-lengths");
  await page.locator("#reports-tables .reports-summary").first().waitFor({ timeout: 30000 });
  assert.equal(await page.getAttribute("#reports-tab-leg-lengths", "aria-selected"), "true");
  await page.keyboard.press("ArrowRight");
  // Controls and legs have a table each, with the headers that fit them.
  await page.locator("#reports-tables table").nth(1).waitFor({ timeout: 30000 });
  const headers = (n) => page.locator("#reports-tables table").nth(n).locator("thead th").allTextContents();
  assert.deepEqual(await headers(0), ["Code", "Courses", "Load", "Without load"]);
  assert.deepEqual(await headers(1), ["From", "To", "Courses", "Load", "Without load"]);
  if (SHOTS) await page.screenshot({ path: path.join(SHOTS, "reports-load.png") });

  await page.click("#reports-close");
  assert.equal(await page.locator("#reports-dialog").evaluate((d) => d.open), false);
  await page.click("#reports-btn");
  await page.locator("#reports-tables tbody tr").first().waitFor({ timeout: 30000 });
  await page.keyboard.press("Escape");
  assert.equal(await page.locator("#reports-dialog").evaluate((d) => d.open), false);

  // A report opened straight from a field that was just edited shows the new value: the click ends the field's
  // edit, and the report waits for that write. The write is held back so that it cannot win by luck.
  await page.route("**/api/op/**", async (route) => {
    await new Promise((r) => setTimeout(r, 1500));
    await route.continue();
  });
  await page.click("[data-key='course:A']");
  await page.fill("#prop-load", "40");
  await page.click("#reports-btn");
  await page.locator("#reports-tables tbody tr").first().waitFor({ timeout: 30000 });
  assert.equal((await cells(0))[5], "40");
  assert.deepEqual(errors, []);
});
