// Runs an animation in Node and writes frames to stdout, evenly spaced from one time to another.
// Usage: node frames.js <program.wasm> <from ms> <to ms, exclusive> <count>
//
// The first line is the layout as JSON. After that each message is a byte and what belongs to it:
// FRAME and three bytes per LED, or ALIVE while it runs towards the next one, or FRESH if that takes too long.
// Then the program starts again right at that time and does not know what happened before.
// PRINTED comes with the length of a text as four bytes, and the text.

import { readFileSync, writeSync } from "node:fs";
import { FRAME_MS, load } from "./program.js";

const [ALIVE, FRAME, FRESH, PRINTED] = [0, 1, 2, 3];
const ALIVE_EVERY_MS = 500;
const LONGEST_REPLAY_MS = 3000;

const [file, ...numbers] = process.argv.slice(2);
const [from, to, count] = numbers.map(Number);
const timeOf = (i) => from + Math.floor((to - from) * i / count);
const module = new WebAssembly.Module(readFileSync(file));

class Stop extends Error {}
class Jump extends Error {}

function write(data) {
  for (let at = 0; at < data.length;) at += writeSync(1, data, at);
}

let written = 0;
let isLayoutWritten = false;

function writeLayout(layout) {
  if (!isLayoutWritten) write(Buffer.from(`${JSON.stringify(layout)}\n`));
  isLayoutWritten = true;
}

function print(program) {
  const lines = program.lines.take();
  if (!lines) return;
  const text = Buffer.from(lines.map(({ at, text }) => `${at} ms: ${text}\n`).join(""));
  const header = Buffer.alloc(5);
  header.writeUInt8(PRINTED);
  header.writeUInt32LE(text.length, 1);
  write(header);
  write(text);
}

async function run(startMs) {
  let shown = null;
  let replayStart = performance.now();
  let lastSign = replayStart;

  const finish = (until, leds) => {
    while (written < count && timeOf(written) < until) {
      write(Uint8Array.of(FRAME));
      write(shown ?? new Uint8Array(leds * 3));
      written += 1;
      replayStart = lastSign = performance.now();
    }
    if (written >= count) throw new Stop();
  };

  const program = await load(module, {
    startMs,
    onLayout: writeLayout,
    show(colors) {
      print(program);
      if (shown || program.now > startMs) finish(program.now, program.layout.leds);
      (shown ??= new Uint8Array(colors.length)).set(colors);
      program.now += FRAME_MS;
      const now = performance.now();
      if (now - replayStart > LONGEST_REPLAY_MS && timeOf(written) >= program.now + FRAME_MS) throw new Jump();
      if (now - lastSign > ALIVE_EVERY_MS) {
        write(Uint8Array.of(ALIVE));
        lastSign = now;
      }
    },
  });
  try {
    program.run();
    if (!program.layout) throw new Error("it ended without a panel! or strips!");
    writeLayout(program.layout);
    print(program);
    finish(Infinity, program.layout.leds);
  } catch (error) {
    if (error instanceof Stop) return false;
    if (error instanceof Jump) return true;
    if (isLayoutWritten) print(program);
    process.stderr.write(program.explain(error));
    process.exit(1);
  }
}

if (await run(0)) {
  do {
    write(Uint8Array.of(FRESH));
  } while (await run(timeOf(written)));
}
