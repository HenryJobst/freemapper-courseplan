// SPDX-License-Identifier: AGPL-3.0-or-later

// The signage look (ADR 0132), as the browser computes it: the suite styles arrive, every tree row and severity has
// a pictogram, the map stays light in the dark scheme and there is one primary action. Needs
// FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const CHROME = process.env.CHROME;
const missing = [["FREEMAPPER_COURSEPLAN_BIN", BIN], ["CHROME", CHROME]].filter(([, v]) => !v || !fs.existsSync(v));
const skip = missing.length > 0 ? `needs ${missing.map(([n]) => n).join(", ")}` : false;

let browser;
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-look-"));
const procs = new Set();

before(async () => {
  if (!skip) browser = await chromium.launch({ executablePath: CHROME, headless: true });
});
after(async () => {
  await browser?.close();
  for (const p of procs) p.kill();
  fs.rmSync(scratch, { recursive: true, force: true });
});

for (const scheme of ["light", "dark"]) {
  test(`the editor has the signage look in the ${scheme} scheme`, { skip, timeout: 300000 }, async () => {
    const dir = path.join(scratch, scheme);
    fs.mkdirSync(dir);
    for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
    const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
    const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
    // Two controls 5 m apart and unused: findings to show.
    execFileSync(BIN, ["--lang", "en", "control", "add", project, "--at", "60,60", "--code", "99"], { env });
    const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
    procs.add(proc);
    const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
    const context = await browser.newContext({ viewport: { width: 1400, height: 900 }, colorScheme: scheme });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    page.on("console", (m) => m.type() === "error" && errors.push(m.text()));

    await page.goto(url, { waitUntil: "domcontentloaded" });
    await page.locator("#pane-tree [role=treeitem]").first().waitFor({ timeout: 60000 });
    const css = (selector, property, pseudo = null) =>
      page.locator(selector).first().evaluate((el, [p, q]) => getComputedStyle(el, q).getPropertyValue(p), [property, pseudo]);
    const orange = scheme === "light" ? "rgb(242, 106, 27)" : "rgb(255, 138, 61)";

    assert.equal(await css("#print-btn", "background-color"), orange);
    assert.equal(await page.locator(".toolbar button.primary").count(), 1);
    assert.equal(await css("#tool-select", "background-color"), orange, "the chosen tool is a selection");
    // The suite's grey hover must not take the fill of what is selected.
    await page.hover("#tool-select");
    assert.equal(await css("#tool-select", "background-color"), orange, "hovered chosen tool");
    // The frame: title bar, panes, status line, each the full width and one below the other.
    const boxes = await Promise.all([".menubar", "main", ".status"].map((q) => page.locator(q).first().boundingBox()));
    assert.ok(boxes.every((b) => b.width === 1400), JSON.stringify(boxes));
    assert.equal(boxes[0].y + boxes[0].height, boxes[1].y);
    assert.equal(boxes[1].y + boxes[1].height, boxes[2].y);
    assert.equal(boxes[2].y + boxes[2].height, 900);
    assert.equal(await css("#map-svg", "background-color"), "rgb(255, 255, 255)", "the map stays light");

    // Orange is no text colour: the one link of the page takes the hint colour.
    assert.equal(await css("#print-layout-link", "color"), scheme === "light" ? "rgb(26, 98, 166)" : "rgb(138, 180, 255)");
    assert.equal(await css(".menu button", "border-top-width"), "0px", "menu entries have no outline");

    // Every row of the tree that is no group head has a pictogram.
    const rows = await page.locator("#pane-tree [role=group] .item").evaluateAll((items) =>
      items.map((i) => [i.textContent, getComputedStyle(i, "::before").maskImage]));
    assert.ok(rows.length > 10);
    for (const [name, mask] of rows) assert.match(mask, /\/assets\/icons\/[a-z-]+\.svg/, name);
    for (const [, mask] of rows) {
      const answer = await page.request.get(mask.slice(5, -2));
      assert.equal(answer.status(), 200, mask);
    }

    await page.locator("#count-error .sev-icon").waitFor({ timeout: 30000 });
    for (const [severity, file] of [["error", "error"], ["warning", "warning"], ["hint", "info"]]) {
      assert.match(await css(`#count-${severity} .sev-icon`, "mask-image"), new RegExp(`/suite/icons/${file}\\.svg`));
    }
    await page.click("#status-findings");
    await page.locator("#drawer-body .finding .sev-icon").first().waitFor({ timeout: 30000 });
    assert.match(await css("#drawer-body .finding .sev-icon", "mask-image"), /\/suite\/icons\/(error|warning|info)\.svg/);

    await page.click("#drawer-close");

    // A selected description symbol keeps its fill under the pointer; a checkbox row is not bold.
    await page.locator("#pane-tree [data-key='control:31'] .item").click();
    await page.locator("#props details.pick-column summary").first().click();
    const chosen = page.locator("#props .pick[aria-selected='true']").first();
    await chosen.hover();
    assert.equal(await chosen.evaluate((el) => getComputedStyle(el).backgroundColor), orange, "hovered chosen symbol");
    await page.locator("#pane-tree [data-key='course:Kurz'] .item, #pane-tree [data-key^='course:'] .item").first().click();
    const weights = await page.locator("label:has(input[type=checkbox])").evaluateAll((l) => l.map((e) => getComputedStyle(e).fontWeight));
    assert.ok(weights.length > 0 && weights.every((w) => Number(w) <= 500), String(weights));

    assert.deepEqual(errors, []);
    await context.close();
    proc.kill();
  });
}

test("narrow windows, the tab order and the heading", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "narrow");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree [role=treeitem]").first().waitFor({ timeout: 60000 });
  await page.locator("#status-kind").filter({ hasText: /\S/ }).waitFor();

  for (const width of [1100, 900, 800, 375, 320]) {
    await page.setViewportSize({ width, height: 900 });
    const [clipped, right] = await page.locator("#status").evaluate((el) =>
      [el.scrollWidth - el.clientWidth, Math.max(...[...el.children].map((c) => c.getBoundingClientRect().right))]);
    assert.ok(clipped <= 0 && right <= width, `status line at ${width}: clipped ${clipped}, right ${right}`);
    if (width > 800) continue;
    const [tree, map, svg, props] = await Promise.all(["#pane-tree", "#pane-map", "#map-svg", "#pane-props"].map((q) => page.locator(q).boundingBox()));
    assert.ok(tree.y + tree.height <= map.y + 0.5, `tree over map at ${width}`);
    assert.ok(map.y + map.height <= props.y + 0.5, `properties over map at ${width}: ${JSON.stringify([map, props])}`);
    assert.ok(svg.height >= 300 && svg.y + svg.height <= map.y + map.height + 0.5, `map drawing at ${width}: ${JSON.stringify(svg)}`);
  }
  await page.setViewportSize({ width: 1400, height: 900 });
  assert.equal((await page.locator("#status").boundingBox()).height, 32, "one line where everything fits");

  // The menu is on top of the page, so it comes first in the tab order, and it still opens over the panes.
  assert.ok(await page.evaluate(() => !!(document.querySelector(".menubar").compareDocumentPosition(document.querySelector("main")) & Node.DOCUMENT_POSITION_FOLLOWING)));
  await page.locator(".menubar summary").click();
  await page.locator("#menu-close").click({ trial: true, timeout: 5000 });
  await page.locator("#menu-export-xml").click({ trial: true, timeout: 5000 });

  const h1 = page.getByRole("heading", { level: 1 });
  assert.equal(await h1.count(), 1);
  assert.equal(await h1.textContent(), await page.title());
  await context.close();
  proc.kill();
});

test("targets are 24 px high and the text follows the browser's font size", { skip, timeout: 300000 }, async () => {
  const dir = path.join(scratch, "targets");
  fs.mkdirSync(dir);
  for (const f of ["rummelsburg.omap", "rummelsburg-sprint.courseplan.toml"]) fs.copyFileSync(path.join(example, f), path.join(dir, f));
  const project = path.join(dir, "rummelsburg-sprint.courseplan.toml");
  const env = { ...process.env, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
  const proc = spawn(BIN, ["--lang", "en", "edit", project, "--no-browser"], { env });
  procs.add(proc);
  const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim())));
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.locator("#pane-tree [role=treeitem]").first().waitFor({ timeout: 60000 });
  await page.locator("#count-hint").filter({ hasText: /\d/ }).waitFor({ timeout: 30000 });

  const small = () => page.evaluate(() => [...document.querySelectorAll("button, summary, select, a[href], input:not([type=checkbox], [type=radio], [type=file]), [role=treeitem] > .item")]
    .filter((e) => e.checkVisibility({ visibilityProperty: true }))
    .map((e) => [e.id || e.className || e.tagName, e.textContent.trim().slice(0, 30), e.getBoundingClientRect()])
    .filter(([, , r]) => r.height < 24 || r.width < 24)
    .map(([name, text, r]) => `${name} "${text}" ${r.width.toFixed(0)}x${r.height.toFixed(0)}`));
  assert.deepEqual(await small(), [], "at the start");
  await page.locator("#pane-tree [data-key='control:31'] .item").click();
  await page.locator("#props details.pick-column summary").first().click();
  assert.deepEqual(await small(), [], "with a control");
  await page.locator("#pane-tree [data-key^='course:'] .item").first().click();
  assert.deepEqual(await small(), [], "with a course");
  await page.click("#status-findings");
  await page.locator("#drawer-body .finding").first().waitFor({ timeout: 30000 });
  assert.deepEqual(await small(), [], "with the findings open");

  const size = () => page.evaluate(() => getComputedStyle(document.body).fontSize);
  assert.equal(await size(), "14px");
  const session = await context.newCDPSession(page);
  await session.send("Page.enable");
  await session.send("Page.setFontSizes", { fontSizes: { standard: 24, fixed: 20 } });
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator("#status-kind").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
  assert.equal(await size(), "21px");
  // Larger text needs the one column earlier: 50em is 1200 px at this size.
  await page.setViewportSize({ width: 1100, height: 900 });
  const [map, props] = await Promise.all(["#pane-map", "#pane-props"].map((q) => page.locator(q).boundingBox()));
  assert.ok(map.width === 1100 && map.y + map.height <= props.y + 0.5, JSON.stringify([map, props]));
  await context.close();
  proc.kill();
});

for (const scheme of ["light", "dark"]) {
  test(`the start page has the signage look in the ${scheme} scheme`, { skip, timeout: 300000 }, async () => {
    const dir = path.join(scratch, `start-${scheme}`);
    fs.mkdirSync(dir);
    const env = { ...process.env, HOME: dir, FREEMAPPER_COURSEPLAN_CONFIG_DIR: path.join(dir, "config") };
    // Without a console the bare call prints the help, so the page is asked for by name.
    const proc = spawn(BIN, ["--lang", "en", "start", "--no-browser"], { env });
    procs.add(proc);
    const url = await new Promise((res) => proc.stdout.once("data", (d) => res(String(d).trim().split(/\s+/).find((w) => w.startsWith("http")))));
    const context = await browser.newContext({ viewport: { width: 1200, height: 800 }, colorScheme: scheme });
    const page = await context.newPage();
    await page.goto(url, { waitUntil: "domcontentloaded" });
    await page.locator("#start-up").filter({ hasText: /\S/ }).waitFor({ timeout: 60000 });
    const main = await page.locator("main").boundingBox();
    assert.equal(main.y, 0, "no empty title bar row");
    assert.equal(main.height, 800);
    assert.ok(Math.abs(main.x * 2 + main.width - 1200) <= 1, "centred");
    const bg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    assert.equal(bg, scheme === "light" ? "rgb(242, 245, 248)" : "rgb(16, 23, 30)");
    await context.close();
    proc.kill();
  });
}
