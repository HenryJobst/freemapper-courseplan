// SPDX-License-Identifier: AGPL-3.0-or-later

// The start page in a real browser (ADR 0106): pick a map in the folder browser, the editor opens in the same
// tab, and the next start lists the project as recent. Needs FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh);
// freemapper-print is not used here.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test, { after, before } from "node:test";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const BIN = process.env.FREEMAPPER_COURSEPLAN_BIN;
const CHROME = process.env.CHROME;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-start-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});
after(async () => {
  await browser?.close();
  for (const p of procs) p.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

/** Starts the start page with a home folder of its own; the browser starts in its Documents folder. */
async function startPage(home) {
  const proc = spawn(BIN, ["--lang", "en", "start", "--no-browser"], {
    env: { ...process.env, HOME: home, XDG_DOCUMENTS_DIR: path.join(home, "Documents"), FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(home, "config") },
  });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1200, height: 800 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.goto(url, { waitUntil: "domcontentloaded" });
  return { proc, page, errors };
}

test("a map is picked in the folder browser, the editor opens, and the next start lists the project", { skip, timeout: 300000 }, async () => {
  const home = path.join(scratch, "home");
  const docs = path.join(home, "Documents");
  fs.mkdirSync(path.join(docs, "Training Hall"), { recursive: true });
  fs.copyFileSync(path.join(root, "tests/fixtures/maps/luebeck.omap"), path.join(docs, "Training Hall", "luebeck.omap"));
  fs.writeFileSync(path.join(docs, "notes.txt"), "not shown");

  const first = await startPage(home);
  await first.page.locator("#start-dir").filter({ hasText: "Documents" }).waitFor({ timeout: 60000 });
  assert.deepEqual(await first.page.locator("#start-list li button").allTextContents(), ["Training Hall/"], "folders and maps only");
  assert.ok(await first.page.locator("#start-recent-none").isVisible(), "no recent project yet");
  await first.page.getByRole("button", { name: "Training Hall/" }).click();
  await first.page.locator("#start-dir").filter({ hasText: "Training Hall" }).waitFor();
  assert.ok(await first.page.locator("#start-up").isEnabled());
  await first.page.getByRole("button", { name: "luebeck.omap" }).click();
  await first.page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  assert.match(first.page.url(), /^http:\/\/127\.0\.0\.1:\d+\/[\w-]+\/$/);
  assert.ok(fs.existsSync(path.join(docs, "Training Hall", "luebeck.courseplan.toml")), "the project file is next to the map");
  assert.deepEqual(first.errors, []);
  first.proc.kill();

  const second = await startPage(home);
  await second.page.locator("#start-recent li").first().waitFor({ timeout: 60000 });
  assert.match(await second.page.locator("#start-recent li").first().textContent(), /luebeck\.courseplan\.toml/);
  await second.page.locator("#start-recent li button").first().click();
  await second.page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  assert.deepEqual(second.errors, []);
  second.proc.kill();
});

test("a path the page cannot use is answered with a sentence and nothing is written", { skip, timeout: 120000 }, async () => {
  const home = path.join(scratch, "home2");
  fs.mkdirSync(path.join(home, "Documents"), { recursive: true });
  const { page, proc } = await startPage(home);
  await page.locator("#start-dir").filter({ hasText: "Documents" }).waitFor({ timeout: 60000 });
  await page.locator("#start-empty").waitFor({ state: "visible" });
  const answer = await page.evaluate(async () => {
    const response = await fetch("api/start/open", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ path: "/no/such/file.omap" }) });
    return { status: response.status, body: await response.text() };
  });
  assert.equal(answer.status, 422);
  assert.match(answer.body, /does not exist/);
  proc.kill();
});
