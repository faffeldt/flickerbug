// Usage: node tests/highlight.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { tokenize } from "../src/highlight.js";

const colored = (code, params) =>
  tokenize(code, new Set(params)).filter(({ kind }) => kind).map(({ kind, text }) => `${kind} ${text}`);

test("names what each part of a formula is", () => {
  assert.deepEqual(colored("let a = sin(x * 2.0) + speed; // if 1.0", ["speed"]), [
    "keyword let", "function sin", "variable x", "number 2.0", "param speed", "comment // if 1.0",
  ]);
});

test("does not colour parts of longer names", () => {
  assert.deepEqual(colored("let mirrored_x2 = letter - x1;"), ["keyword let"]);
});

test("keeps the text as it is, so it stays below the cursor", () => {
  const code = "// é\n\tlet a = if x<1.0 {0.5}\n  else { b(1., .5) };\n\n";
  assert.equal(tokenize(code).map(({ text }) => text).join(""), code);
});
