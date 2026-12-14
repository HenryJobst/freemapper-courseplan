// SPDX-License-Identifier: AGPL-3.0-or-later

// The S3b special kinds and looks in a real browser: a registration mark is placed and dragged, a temporary
// construction is drawn, an image is picked from a file and placed, the Look blocks of a text and a line change
// their style, rotate is off for an image and a descriptions box, and Escape cancels a drag. Needs
// FREEMAPPER_COURSEPLAN_BIN and CHROME (see e2e.sh); freemapper-print is not used here.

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
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "courseplan-e2e-s3b-"));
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


// A 1x1 PNG, so that the browser has a real image to read.
const PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");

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

const pointOf = (block) => {
  const m = block.match(/map_mm = \[\s*([-\d.]+),\s*([-\d.]+)/);
  assert.ok(m, block);
  return [Number(m[1]), Number(m[2])];
};

test("adds a registration mark and drags it", { skip, timeout: 300000 }, async () => {
  const e = await open(await session());
  await e.chooseKind("registration_mark");
  await e.clickAt(0.45, 0.45);
  await e.until(() => /kind = "registration_mark"/.test(e.file()), "the file holds the registration mark");
  await e.listed("registration-mark-1").waitFor({ timeout: 30000 });
  await e.page.click("#tool-select");
  await e.select("registration-mark-1");
  const before = pointOf(e.block("registration-mark-1"));
  const box = await e.drawn("registration-mark-1").locator("circle").first().boundingBox();
  const from = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  await e.page.mouse.move(from.x, from.y);
  await e.page.mouse.down();
  await e.page.mouse.move(from.x + 20, from.y + 10, { steps: 4 });
  await e.page.mouse.move(from.x + 40, from.y + 20, { steps: 4 });
  await e.page.mouse.up();
  await e.until(() => pointOf(e.block("registration-mark-1"))[0] !== before[0], "the file holds the moved mark");
  await e.page.click("#undo-btn");
  await e.until(() => pointOf(e.block("registration-mark-1"))[0] === before[0], "undo is one step");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("Esc cancels a drag", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "registration-mark", "--id", "RM1", "--at", "-60,-60");
  const e = await open(s);
  await e.select("RM1");
  const untouched = e.file();
  const box = await e.drawn("RM1").locator("circle").first().boundingBox();
  const from = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  await e.page.mouse.move(from.x, from.y);
  await e.page.mouse.down();
  await e.page.mouse.move(from.x + 30, from.y + 20, { steps: 6 });
  await e.page.keyboard.press("Escape");
  await e.page.mouse.up();
  await pause(600);
  assert.equal(e.file(), untouched, "Escape leaves the file as it was");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("adds a temporary construction with three clicks", { skip, timeout: 300000 }, async () => {
  const e = await open(await session());
  await e.chooseKind("temporary_construction");
  await e.clickAt(0.40, 0.40);
  await e.clickAt(0.50, 0.40);
  await e.clickAt(0.50, 0.46);
  await e.page.keyboard.press("Enter");
  await e.until(() => /kind = "temporary_construction"/.test(e.file()), "the file holds the construction");
  await e.listed("temporary-construction-1").waitFor({ timeout: 30000 });
  assert.equal((e.block("temporary-construction-1").match(/\[-?[\d.]+, -?[\d.]+\]|-?[\d.]+,\s*-?[\d.]+/g) ?? []).length >= 3, true);
  assert.deepEqual(e.errors, [], "no page errors");
});

test("picks an image file and places it", { skip, timeout: 300000 }, async () => {
  const s = await session();
  const png = path.join(s.dir, "logo.png");
  fs.writeFileSync(png, PNG);
  const e = await open(s);
  await e.chooseKind("image");
  await e.page.setInputFiles("#special-file", png);
  await e.clickAt(0.40, 0.40);
  await e.clickAt(0.50, 0.48);
  await e.until(() => /kind = "image"/.test(e.file()), "the file holds the image");
  assert.ok(e.file().includes(PNG.toString("base64")), "the file holds the picked bytes");
  assert.ok(e.file().includes('format = "png"'));
  await e.listed("image-1").waitFor({ timeout: 30000 });
  await e.select("image-1");
  // The page never carries the data; the panel names the format and the size.
  assert.match(await e.page.locator("#pane-props").innerText(), /png/i);
  assert.deepEqual(e.errors, [], "no page errors");
});

test("changes the font and bold of a text in the Look block", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "text", "--id", "T1", "--at", "-60,-60", "--text", "Hallo");
  const e = await open(s);
  await e.select("T1");
  await e.page.fill("#prop-text-font", "Courier");
  await e.page.check("#prop-text-bold");
  await e.page.fill("#prop-text-box-width", "25");
  await e.page.fill("#prop-text-box-height", "8");
  await e.page.click("#prop-text-look-apply");
  await e.until(() => /font = "Courier"/.test(e.file()) && /bold = true/.test(e.file()), "the file holds the look");
  assert.match(e.file(), /box_width_mm = 25/);
  assert.match(e.file(), /box_height_mm = 8/);
  await e.page.click("#undo-btn");
  await e.until(() => !/Courier/.test(e.file()), "undo takes the look back");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("changes a line to dashed and sets gap and dash", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "line", "--id", "L1", "--point", "-60,-60", "--point", "-30,-60");
  const e = await open(s);
  await e.select("L1");
  await e.page.selectOption("#prop-line-kind", "dashed");
  await e.page.fill("#prop-line-width", "0.6");
  await e.page.fill("#prop-line-gap", "1.2");
  await e.page.fill("#prop-line-dash", "2.5");
  await e.page.click("#prop-line-look-apply");
  await e.until(() => /kind = "dashed"/.test(e.file()), "the file holds the dashed line");
  assert.match(e.file(), /gap_mm = 1\.2/);
  assert.match(e.file(), /dash_mm = 2\.5/);
  assert.match(e.file(), /width_mm = 0\.6/);
  assert.deepEqual(e.errors, [], "no page errors");
});

test("rotate field is disabled for image and descriptions", { skip, timeout: 300000 }, async () => {
  const s = await session();
  const png = path.join(s.dir, "logo.png");
  fs.writeFileSync(png, PNG);
  s.cli("special", "add", s.project, "--kind", "image", "--id", "IMG1", "--from", "-80,-80", "--to", "-60,-60", "--file", png);
  s.cli("special", "add", s.project, "--kind", "descriptions", "--id", "D1", "--from", "-40,-80", "--to", "-20,-50");
  s.cli("special", "add", s.project, "--kind", "optional-crossing", "--id", "OC1", "--at", "-10,-60");
  const e = await open(s);
  for (const id of ["IMG1", "D1"]) {
    await e.select(id);
    await e.page.locator("#prop-rotate-degrees").waitFor({ timeout: 30000 });
    assert.ok(await e.page.locator("#prop-rotate-degrees").isDisabled(), `${id}: the rotate field is off`);
    assert.ok(await e.page.locator("#prop-rotate-apply").isDisabled(), `${id}: the rotate button is off`);
  }
  await e.select("OC1");
  assert.ok(await e.page.locator("#prop-rotate-degrees").isEnabled(), "an optional crossing turns");
  assert.deepEqual(e.errors, [], "no page errors");
});

// The map section the editor would request for the print preview of course A, as text.
async function previewSvg(page) {
  return page.evaluate(async () => {
    const view = await (await fetch("api/map/view")).json();
    const [x0, y0, x1, y1] = view.page_box;
    const answer = await fetch(`api/map.svg?x0=${x0}&y0=${y0}&x1=${x1}&y1=${y1}&zoom=1&course=A`);
    return answer.text();
  });
}

test("the white-out whitens the preview and the overlay keeps its fill", { skip, timeout: 300000 }, async () => {
  const s = await session();
  const plain = await open(s);
  const before = (await previewSvg(plain.page)).match(/<clipPath/g)?.length ?? 0;
  s.cli("special", "add", s.project, "--kind", "white-out", "--id", "WO1",
    "--point", "-60,-60", "--point", "-20,-60", "--point", "-20,-20");
  const e = await open(s);
  const after = (await previewSvg(e.page)).match(/<clipPath/g)?.length ?? 0;
  assert.equal(after, before + 1, "the preview has one more clip: the mask of the white-out");
  const fill = await e.drawn("WO1").locator("polygon").first().evaluate((n) => getComputedStyle(n).fillOpacity);
  assert.equal(fill, "0.85", "the overlay keeps its white fill");
  assert.deepEqual(e.errors, [], "no page errors");
});

test("the text is drawn bold and italic", { skip, timeout: 300000 }, async () => {
  const s = await session();
  s.cli("special", "add", s.project, "--kind", "text", "--id", "T1", "--at", "-60,-60", "--text", "Hallo");
  s.cli("special", "text-style", s.project, "T1", "--font", "Courier", "--bold", "true", "--italic", "true");
  const e = await open(s);
  const style = await e.drawn("T1").locator("text").first().evaluate((n) => {
    const c = getComputedStyle(n);
    return { weight: c.fontWeight, style: c.fontStyle, family: c.fontFamily };
  });
  assert.ok(Number(style.weight) >= 600 || style.weight === "bold", JSON.stringify(style));
  assert.equal(style.style, "italic");
  assert.match(style.family, /Courier/);
  assert.deepEqual(e.errors, [], "no page errors");
});

test("every S3b kind and look is drawn without page errors", { skip, timeout: 300000 }, async () => {
  const s = await session();
  const png = path.join(s.dir, "logo.png");
  fs.writeFileSync(png, PNG);
  s.cli("special", "add", s.project, "--kind", "image", "--id", "IMG1", "--from", "-80,-80", "--to", "-60,-60", "--file", png);
  s.cli("special", "add", s.project, "--kind", "descriptions", "--id", "D1", "--from", "-40,-80", "--to", "-20,-50");
  s.cli("special", "add", s.project, "--kind", "optional-crossing", "--id", "OC1", "--at", "-10,-60");
  s.cli("special", "add", s.project, "--kind", "temporary-construction", "--id", "TC1", "--point", "0,0", "--point", "20,0", "--point", "20,20");
  s.cli("special", "add", s.project, "--kind", "line", "--id", "L1", "--point", "-60,10", "--point", "-30,10", "--point", "-30,30");
  s.cli("special", "line-style", s.project, "L1", "--kind", "double", "--width-mm", "0.6");
  const e = await open(s);
  for (const id of ["IMG1", "D1", "OC1", "TC1", "L1"]) await e.drawn(id).waitFor({ state: "attached", timeout: 30000 });
  assert.equal(await e.drawn("IMG1").locator("image").count(), 1, "the image is one <image>");
  assert.equal(await e.drawn("L1").locator("polyline:not(.hit-line)").count(), 2, "a double line has two lines");
  assert.deepEqual(e.errors, [], "no page errors");
});
