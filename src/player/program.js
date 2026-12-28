// The host of an animation that was compiled to WebAssembly, see board/wasm.rs for the other side.

import { Lines } from "./console.js";

export const FRAME_MS = 20;

const encodable = (value) => Number.isFinite(value) ? value : 0;

/// Prepares an animation to run from `startMs` on. `show` gets the colours of a frame, three bytes per LED,
/// which are only valid until it returns. `suspending` wraps it, if the program can wait for it.
export async function load(module, { startMs = 0, onLayout, show, suspending = (call) => call }) {
  const program = { now: startMs, layout: null, run: null, lines: new Lines() };
  let memory;
  let message = null;
  const bytes = (at, length) => new Uint8Array(memory.buffer, at, length);
  const { exports } = await WebAssembly.instantiate(module, {
    flickerbug: {
      layout(width, height, leds, positions, spacing) {
        const list = positions ? new Float32Array(memory.buffer, positions, leds * 2) : null;
        program.layout = {
          width,
          height,
          leds,
          positions: list && Array.from({ length: leds }, (_, i) => [encodable(list[2 * i]), encodable(list[2 * i + 1])]),
          spacing,
          target_fps: null,
        };
      },
      target_fps(fps) {
        if (program.layout) program.layout.target_fps = fps || null;
      },
      show: suspending((colors) => {
        const isFirst = !program.isShown;
        program.isShown = true;
        if (isFirst) onLayout?.(program.layout);
        return show(bytes(colors, program.layout.leds * 3));
      }),
      millis: () => program.now,
      sleep_ms(ms) {
        program.now = program.now + (ms >>> 0) >>> 0;
      },
      print(text, length) {
        program.lines.add(bytes(text, length), program.now);
      },
      panic(text, length) {
        message = new TextDecoder().decode(bytes(text, length));
      },
    },
  });
  memory = exports.memory;
  program.run = exports.run_animation;
  /// What to tell the author about an error that ended the program.
  program.explain = (error) => message ?? `the animation crashed: ${error.message}`;
  return program;
}
