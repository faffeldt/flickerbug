// Describes the speed of an animation for agents. Runs in Node with the file that `firmware::profiled` made.

import { readFileSync } from "node:fs";
import { budget, CYCLES_PER_MS, formatCount, formatFps, lineMs } from "./budget.js";
import { profile } from "./profile.js";

const MAX_LINES = 12;
const MAX_FUNCTIONS = 3;
const SMALLEST_SHARE = 0.01;

const { image, leds, duration_ms: durationMs, target_fps: fps, places, source, formula } =
  JSON.parse(readFileSync(process.argv[2]));
const result = profile({ image: new Uint8Array(image), leds, durationMs, places });
const { frames, frameMs, busyCycles, slowest, lines } = result;
const { verdict, frameMs: targetMs, cpuShare, slowestShare, lineShare, lineLeds, cpuLeds, cyclesPerLed } =
  budget(leds, fps, result);
const percent = (share) => `${Math.round(share * 100)} %`;

const isLarge = ({ cycles }) => cycles / busyCycles >= SMALLEST_SHARE;
const largest = lines.filter(isLarge).sort((a, b) => b.cycles - a.cycles).slice(0, MAX_LINES);
const expensive = largest.map(({ line, cycles, functions }) => {
  const isFormula = line > formula.start && line <= formula.end;
  const names = functions.filter(isLarge).slice(0, MAX_FUNCTIONS).map((it) => `${it.name} ${percent(it.cycles / busyCycles)}`);
  const place = isFormula ? `line ${line - formula.start}` : "outside of code";
  const detail = names.length ? ` (${names.join(", ")})` : "";
  return `- ${percent(cycles / busyCycles)}, ${place}: \`${source[line - 1].trim()}\`${detail}`;
});

console.log(`${verdict}
Measured on an emulated ESP32-C3 with one data line: ${formatFps(1000 / frameMs)} on average over ${frames} frames.

Share of the ${targetMs.toFixed(1)} ms per frame that the target allows:
- CPU on average: ${percent(cpuShare)}, ${(busyCycles / CYCLES_PER_MS).toFixed(1)} ms
- CPU in the slowest frame: ${percent(slowestShare)}, around ${Math.round(slowest.atMs)} ms in the loop
- Data line: ${percent(lineShare)}, ${lineMs(leds).toFixed(1)} ms

LEDs: ${leds}. The data line allows ${lineLeds}, the CPU about ${cpuLeds} if each costs the same as now.
CPU per LED: ${formatCount(busyCycles / leds)} cycles on average, the target allows ${formatCount(cyclesPerLed)}.

Most expensive lines, by share of the CPU time:
${expensive.join("\n")}`);
