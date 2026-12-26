// Runs the emulated chip in real time, in a worker because that must not slow down the page.
//
// Gets `{ image, leds, at, playing }` for new firmware, `{ at, playing }` to start again at another time
// and `{ playing }` to pause or continue. `at` is in milliseconds.
// Answers with `{ uptimeMs, colors, status }`, the last two only when there are new ones, or with `{ error }`.

import { Chip } from "./chip.js";
import { TICKS_PER_MS } from "./clock.js";

const PAUSE_MS = 4;
const LONGEST_STEP_MS = 12;
const LARGEST_DELAY_MS = 100;
const STATUS_MS = 500;

let chip = null;
let playing = false;
let timer = 0;
let wanted = {};
/// When the chip would have been started if it always ran in real time.
let origin = 0;
let shownFrames = 0;
/// The last status and the state of the chip at that time.
let status = null;

onmessage = ({ data }) => {
  // Only the latest wish counts, because starting again takes longer than moving the playhead.
  wanted = { ...wanted, ...data };
  clearTimeout(timer);
  timer = setTimeout(work);
};

function work() {
  try {
    if ("playing" in wanted) follow(wanted);
    if (chip && playing) step();
  } catch (error) {
    chip = null;
    postMessage({ error: error.message });
  }
}

function follow({ image, leds, at, playing: isPlaying }) {
  wanted = {};
  if (image) chip = new Chip(new Uint8Array(image), leds);
  if (!chip) return;
  if (at !== undefined) {
    chip.start(at);
    shownFrames = 0;
    if (!isPlaying) chip.runToFrame();
  }
  playing = isPlaying;
  status = null;
  origin = performance.now() - chip.now / TICKS_PER_MS;
  status = measure();
  report();
}

function step() {
  const start = performance.now();
  origin = Math.max(origin, start - LARGEST_DELAY_MS - chip.now / TICKS_PER_MS);
  const target = (start - origin) * TICKS_PER_MS;
  while (chip.now < target && performance.now() - start < LONGEST_STEP_MS) {
    chip.run(Math.min(target, chip.now + TICKS_PER_MS));
    if (chip.strip.frames !== status.frames) status.lastFrame = chip.now;
  }
  report();
  timer = setTimeout(work, PAUSE_MS);
}

function measure() {
  const { now, slept, strip: { frames } } = chip;
  return { at: performance.now(), now, slept, frames, firstFrame: status?.lastFrame ?? now, lastFrame: now };
}

function report() {
  const message = { uptimeMs: chip.uptimeMs };
  if (chip.strip.frames !== shownFrames) {
    shownFrames = chip.strip.frames;
    message.colors = chip.strip.colors.slice();
  }
  const elapsed = performance.now() - status.at;
  if (elapsed >= STATUS_MS && chip.strip.frames > status.frames) {
    const ran = chip.now - status.now;
    message.status = {
      fps: (chip.strip.frames - status.frames) / (status.lastFrame - status.firstFrame) * TICKS_PER_MS * 1000,
      load: 1 - (chip.slept - status.slept) / ran,
      speed: ran / TICKS_PER_MS / elapsed,
    };
    status = measure();
  }
  postMessage(message, message.colors ? [message.colors.buffer] : []);
}
