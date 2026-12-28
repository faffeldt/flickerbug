// Writes to stdout what the firmware prints before its first frame.
// Usage: node chip-prints.mjs <image>

import { readFileSync, writeSync } from "node:fs";
import { Chip } from "../src/chip/chip.js";

const chip = new Chip(new Uint8Array(readFileSync(process.argv[2])), 1);
chip.runToFrame();
writeSync(1, Uint8Array.from(chip.printed));
