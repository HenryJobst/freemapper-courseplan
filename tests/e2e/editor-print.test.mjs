// SPDX-License-Identifier: AGPL-3.0-or-later

// The print buttons of the editor in a real browser, against a real freemapper-print (ADR 0105).
// Run with scripts/e2e.sh, which names the three programs this needs:
//   FREEMAPPER_COURSEPLAN_BIN  the freemapper-courseplan binary
//   FREEMAPPER_PRINT           the freemapper-print binary (0.15.0 or newer)
//   CHROME                     Chrome, Chromium or Edge (playwright-core brings no browser)

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test, { after, before } from "node:test";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const example = path.join(root, "examples/rummelsburger-bucht");
const BIN = process.env.FREEMAPPER_COURSEPLAN_BIN;
const PRINT = process.env.FREEMAPPER_PRINT;
const CHROME = process.env.CHROME;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["FREEMAPPER_PRINT", PRINT], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : process.platform === "win32" ? "the process checks are Unix only" : false;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const SLOW = 120000; // the first print of a map takes a while on a busy machine
let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-"));
const editors = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});

after(async () => {
  await browser?.close();
  for (const ed of editors) ed.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

/** Starts `edit` on a fresh copy of the example and opens it in a tab. `print` is FREEMAPPER_PRINT for it. */
async function open(name, print) {
  const dir = path.join(scratch, name);
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const proc = spawn(BIN, ["--lang", "en", "edit", path.join(dir, "rummelsburg-sprint.courseplan.toml"), "--no-browser"], {
    env: { ...process.env, FREEMAPPER_PRINT: print, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") },
  });
  editors.add(proc);
  const exited = new Promise((r) => proc.once("exit", (code, signal) => r({ code, signal })));
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  return { dir, proc, page, context, exited, errors };
}

/** The page asks api/print/status once at the start; until it answers, the buttons are off. */
const statusArrived = (page) =>
  page.waitForFunction(() => {
    const button = document.getElementById("print-btn");
    return !button.disabled || /no-such-print/.test(button.title);
  }, undefined, { timeout: 60000 });

const shiftP = (page) => page.keyboard.press("Shift+P");
const donePrinting = (page) => page.locator("#print-status").filter({ hasText: "PDFs written" }).waitFor({ timeout: 200000 });
/** The direct children of a process: the layout editor is one of them. */
const children = (pid) => {
  try {
    return execFileSync("pgrep", ["-P", String(pid)]).toString().split("\n").filter(Boolean).map(Number);
  } catch {
    return [];
  }
};
const alive = (pid) => {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
};

test("print, Shift+P, preview and layout editor with the real freemapper-print", { skip, timeout: 600000 }, async () => {
  const { dir, page, context, proc, errors } = await open("real", PRINT);
  try {
    await statusArrived(page);
    await assert.doesNotReject(page.locator("#print-btn:enabled").waitFor({ timeout: 5000 }));
    assert.ok(await page.locator("#layout-btn").isEnabled(), "both buttons are enabled");
    assert.match(await page.locator("#print-btn").getAttribute("title"), /preview/i, "the tooltip says the preview does not know the layout");
    assert.match(await page.locator("#layout-btn").getAttribute("title"), /layout/i);
    const printDir = path.join(dir, "rummelsburg-sprint.print");
    assert.ok(!fs.existsSync(printDir), "no print folder before the first print");

    await page.click("#print-btn");
    await donePrinting(page);
    const pdfs = await page.locator("#print-pdfs li").allTextContents();
    assert.equal(pdfs.length, 1);
    assert.ok(fs.statSync(pdfs[0]).size > 10000, "the PDF is on disk and not empty");
    assert.ok(await page.locator("#print-error").isHidden(), "no error is shown");
    assert.match(await page.locator("#print-notes").textContent(), /Wrote/, "print's own text is shown");
    assert.ok(fs.existsSync(path.join(printDir, "event.ppen")) && fs.existsSync(path.join(printDir, "freemapper-print.toml")));
    await page.click("#print-close");

    await shiftP(page);
    await donePrinting(page);
    await page.click("#print-close");

    // Preview on: both buttons are inert and Shift+P does nothing.
    await page.locator("#pane-tree li, #pane-tree [role=treeitem]").filter({ hasText: /^\s*A\b/ }).first().click();
    await page.locator("#preview-btn:enabled").waitFor();
    await page.click("#preview-btn");
    await page.waitForFunction(() => document.getElementById("print-btn").inert && document.getElementById("layout-btn").inert);
    await shiftP(page);
    await sleep(800);
    assert.ok(!(await page.locator("#print-dialog").evaluate((d) => d.open)), "Shift+P does nothing in the preview");
    await page.click("#preview-btn");
    await page.waitForFunction(() => !document.getElementById("print-btn").inert);

    // The layout editor of freemapper-print opens in a new tab.
    const [tab] = await Promise.all([context.waitForEvent("page", { timeout: 60000 }), page.click("#layout-btn")]);
    await page.locator("#print-layout-note").waitFor({ state: "visible", timeout: SLOW });
    const href = await page.locator("#print-layout-link").getAttribute("href");
    assert.match(href, /^http:\/\/127\.0\.0\.1:\d+\/[\w-]+\/$/);
    assert.equal(await page.locator("#print-error").textContent(), "");
    const response = await tab.goto(href, { waitUntil: "domcontentloaded" });
    assert.equal(response.status(), 200, "freemapper-print's layout editor serves its page");
    assert.deepEqual(errors, [], "no page errors");
  } finally {
    proc.kill();
  }
});

test("both buttons are off, with the reason as tooltip, when freemapper-print is missing", { skip, timeout: 300000 }, async () => {
  const gone = path.join(scratch, "no-such-print");
  const { page, proc, errors } = await open("missing", gone);
  try {
    await statusArrived(page);
    assert.ok(await page.locator("#print-btn").isDisabled() && (await page.locator("#layout-btn").isDisabled()));
    assert.ok((await page.locator("#print-btn").getAttribute("title")).includes("no-such-print"));
    assert.deepEqual(errors, []);
  } finally {
    proc.kill();
  }
});

for (const how of ["menu-close", "SIGINT", "SIGTERM"]) {
  test(`the layout editor ends with the editor (${how})`, { skip, timeout: 300000 }, async () => {
    const { page, proc, exited } = await open(`end-${how}`, PRINT);
    await page.locator("#layout-btn:enabled").waitFor({ timeout: 60000 });
    await page.click("#layout-btn");
    await page.locator("#print-layout-note").waitFor({ state: "visible", timeout: SLOW });
    const kids = children(proc.pid);
    assert.ok(kids.length > 0, "freemapper-print edit runs as a child of the editor");
    if (how === "menu-close") await page.evaluate(() => document.getElementById("menu-close").click());
    else proc.kill(how);
    const end = await Promise.race([exited, sleep(15000).then(() => null)]);
    assert.ok(end !== null, "the editor ended");
    await sleep(1500);
    assert.ok(kids.every((pid) => !alive(pid)), "the layout editor is gone");
  });
}
