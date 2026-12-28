// Runs the emulated chip in real time, in a worker because that must not slow down the page.
//
// Gets `{ image, leds, at, playing }` for new firmware, `{ at, playing }` to start again at another time
// and `{ playing }` to pause or continue. `at` is in milliseconds.
// Answers with `{ uptimeMs, colors, status, lines }`, all but the first only when there are new ones, with `{ error }`,
// or with `{ isRestarted }` when the chip starts from the beginning.

import { Lines } from "/player/console.js";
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
let printed = new Lines();
/// Where to continue, if the chip only ran further to show something while paused.
let resumeAt;
/// The state of the chip at a frame, from which the next status is measured.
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
  if (isPlaying) at ??= resumeAt;
  if (at !== undefined) {
    chip.start(at);
    printed = new Lines();
    postMessage({ isRestarted: true });
    shownFrames = 0;
  }
  if (isPlaying) {
    resumeAt = undefined;
  } else if (!chip.strip.frames) {
    resumeAt = chip.uptimeMs;
    chip.runToFrame();
  }
  playing = isPlaying;
  status = null;
  origin = performance.now() - chip.now / TICKS_PER_MS;
  report();
}

function step() {
  const start = performance.now();
  origin = Math.max(origin, start - LARGEST_DELAY_MS - chip.now / TICKS_PER_MS);
  const target = (start - origin) * TICKS_PER_MS;
  while (chip.now < target && performance.now() - start < LONGEST_STEP_MS) {
    chip.run(Math.min(target, chip.now + TICKS_PER_MS));
  }
  report();
  timer = setTimeout(work, PAUSE_MS);
}

/// Measures from frame to frame, because some animations need longer than a second for one.
function measure() {
  const { now, slept, strip: { frames } } = chip;
  const next = { at: performance.now(), now, slept, frames };
  const before = status;
  if (before && next.at - before.at < STATUS_MS) return undefined;
  status = next;
  if (!before) return undefined;
  const ranMs = (now - before.now) / TICKS_PER_MS;
  return {
    fps: (frames - before.frames) / ranMs * 1000,
    load: 1 - (slept - before.slept) / (now - before.now),
    speed: ranMs / (next.at - before.at),
  };
}

function report() {
  printed.add(Uint8Array.from(chip.printed), Math.floor(chip.uptimeMs));
  chip.printed.length = 0;
  const message = { uptimeMs: chip.uptimeMs, lines: printed.take() };
  if (chip.strip.frames !== shownFrames) {
    shownFrames = chip.strip.frames;
    message.colors = chip.strip.colors.slice();
    if (playing) message.status = measure();
  }
  postMessage(message, message.colors ? [message.colors.buffer] : []);
}
