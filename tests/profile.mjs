// Profiles what `firmware::profiled` made and writes the result to stdout.
// Usage: node profile.mjs <file>

import { readFileSync } from "node:fs";
import { profile } from "../src/chip/profile.js";

const { image, leds, duration_ms: durationMs, places } = JSON.parse(readFileSync(process.argv[2]));
console.log(JSON.stringify(profile({ image: new Uint8Array(image), leds, durationMs, places })));
