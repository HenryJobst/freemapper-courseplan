// SPDX-License-Identifier: AGPL-3.0-or-later

// The bodies of the four fork operations that the Forks panel builds from its text fields, and the stops it offers.
// Pure functions, no browser and no server.

import assert from "node:assert/strict";
import test from "node:test";
import {
  branchBody,
  forkBody,
  loopBody,
  parseBranches,
  parseCodes,
  places,
  removeBody,
  visits,
} from "../../crates/freemapper-courseplan-cli/web/js/forks.js";

test("codes are split at commas and white space", () => {
  assert.deepEqual(parseCodes("31,32"), ["31", "32"]);
  assert.deepEqual(parseCodes(" 31 , 32  33 "), ["31", "32", "33"]);
  assert.deepEqual(parseCodes(""), []);
  assert.deepEqual(parseCodes(" , "), []);
});

test("branches are split at semicolons", () => {
  assert.deepEqual(parseBranches("32,33; 34"), [["32", "33"], ["34"]]);
  assert.deepEqual(parseBranches("32;"), [["32"], []]);
  assert.deepEqual(parseBranches(""), [[]]);
});

test("a fork or loop behind the start has from_start, behind a stop its number", () => {
  assert.deepEqual(forkBody("A", 0, "32;33"), { name: "A", from_start: true, branches: [["32"], ["33"]] });
  assert.deepEqual(forkBody("A", 2, "32;33"), { name: "A", after: 2, branches: [["32"], ["33"]] });
  assert.deepEqual(loopBody("A", 0, "35"), { name: "A", from_start: true, body: ["35"] });
  assert.deepEqual(loopBody("A", 1, "35, 36"), { name: "A", after: 1, body: ["35", "36"] });
});

test("a branch and a split are named by their numbers from 1", () => {
  assert.deepEqual(branchBody("A", 1, 2, "35"), { name: "A", split: 1, branch: 2, controls: ["35"] });
  assert.deepEqual(removeBody("A", 3), { name: "A", split: 3 });
});

test("an individual course offers the places behind its start and each stop", () => {
  const course = { kind: "individual", controls: [{ code: 31 }, { code: "34" }] };
  assert.deepEqual(places(course), [
    { after: 0, code: null },
    { after: 1, code: "31" },
    { after: 2, code: "34" },
  ]);
});

test("a forked course offers the places along its first branches, without start and finish", () => {
  // S1 -> 31 -> (32 | 33) -> 34 -> F1, the first branch of the fork is 32.
  const nodes = [
    { cc: 1, control: "S1", next: 1 },
    { cc: 2, control: "31", next: 2 },
    { cc: 3, control: "32", next: 4, split: 0 },
    { cc: 4, control: "33", next: 4, split: 0 },
    { cc: 5, control: "34", next: 5 },
    { cc: 6, control: "F1" },
  ];
  const course = { kind: "forked", nodes, splits: [{ kind: "fork", end: 4, members: [2, 3] }] };
  assert.deepEqual(places(course).map((p) => [p.after, p.code]), [[0, null], [1, "31"], [2, "32"], [3, "34"]]);
});

test("a course visits a control by its stops or its graph", () => {
  assert.equal(visits({ controls: [{ code: 31 }] }, "31"), true);
  assert.equal(visits({ controls: [{ code: 31 }] }, "32"), false);
  assert.equal(visits({ kind: "forked", nodes: [{ control: "32" }] }, 32), true);
  assert.equal(visits({ kind: "forked", nodes: [{ control: "32" }] }, "33"), false);
});
