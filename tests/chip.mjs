// Starts the firmware on the emulated chip once per time and writes the first frame each to stdout.
// Usage: node chip.mjs <image> <leds> <time in ms>...

import { readFileSync, writeSync } from "node:fs";
import { Chip } from "../src/chip/chip.js";

const [file, leds, ...times] = process.argv.slice(2);
const image = new Uint8Array(readFileSync(file));
for (const time of times) {
  const chip = new Chip(image, { leds: Number(leds), uptimeMs: Number(time) });
  chip.runToFrame();
  writeSync(1, chip.strip.colors);
}
