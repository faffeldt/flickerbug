// What a frame may cost to reach a frame rate. Data line and CPU work at the same time, so each has the whole frame.

export const CYCLES_PER_MS = 160_000;
export const DEFAULT_FPS = 30;
const LED_MS = 0.03; // Both as in the firmware: 24 bits of 1.25 µs, and the silence after a frame.
const LATCH_MS = 0.3;
const LIMITED = 0.98; // Share of the time in which something works.

export const lineMs = (leds) => leds * LED_MS + LATCH_MS;
export const formatFps = (fps) => `${fps.toFixed(fps < 10 ? 1 : 0)} fps`;
export const formatCount = (value) => Math.round(value).toLocaleString("en");

/// What the frame rate depends on, if the CPU works for that share of the time.
export function limitedBy(leds, frameMs, cpuLoad) {
  if (cpuLoad > LIMITED) return "the CPU";
  return lineMs(leds) / frameMs > LIMITED ? "the data line" : "sleep_ms";
}

/// What is possible before anything is measured. `fps` can be missing, as in the animation.
export function limits(leds, fps) {
  fps ??= DEFAULT_FPS;
  const frameMs = 1000 / fps;
  return {
    fps,
    frameMs,
    lineShare: lineMs(leds) / frameMs,
    lineLeds: Math.max(0, Math.floor((frameMs - LATCH_MS) / LED_MS)),
    cyclesPerLed: frameMs * CYCLES_PER_MS / leds,
  };
}

/// Compares what `profile` measured with the limits. `cpuLeds` assumes that each further LED costs the same.
export function budget(leds, fps, { busyCycles, slowest, frames, frameMs }) {
  const limit = limits(leds, fps);
  const cycles = limit.frameMs * CYCLES_PER_MS;
  const slowestShare = slowest.busyCycles / cycles;
  const problems = [];
  if (limit.lineShare > 1) {
    problems.push(`the data line can send at most ${formatCount(limit.lineLeds)} LEDs that fast`);
  }
  if (slowestShare > 1) problems.push(`the code has to be ${slowestShare.toFixed(slowestShare < 10 ? 2 : 0)}× faster in the slowest frame`);
  if (!problems.length && frameMs * LIMITED > limit.frameMs) problems.push("it sleeps too long");
  return {
    ...limit,
    cpuShare: busyCycles / cycles,
    slowestShare,
    cpuLeds: Math.floor(leds / slowestShare),
    verdict: problems.length
      ? `Misses the target of ${limit.fps} fps: ${problems.join(", and ")}.`
      : `Holds the target of ${limit.fps} fps in all ${frames} measured frames.`,
  };
}
