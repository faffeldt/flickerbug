// Runs an animation in real time, in a worker because it could need long for a frame or never show one.
//
// Gets `{ program, at, playing }` for a new program, `{ at, playing }` to go to another time in ms,
// `{ playing }` to pause or continue, and `{ ping }`, which it answers with `{ pong }` between two frames.
// Answers with `{ layout }` for a new program, `{ at, colors, isFresh }` for each frame, `{ ended }` or `{ error }`.
// `{ isRestarted }` comes whenever the program starts from the beginning, and `{ lines }` when it printed something.

import { FRAME_MS, load } from "./program.js";

const LONGEST_REPLAY_MS = 1000;
const YIELD_MS = 15;

const never = new Promise(() => {});
const channel = new MessageChannel();
const nextTurn = () => new Promise((resolve) => {
  channel.port1.onmessage = resolve;
  channel.port2.postMessage(null);
});

let module = null;
let playing = false;
let current = null; // Older runs stay suspended forever and are thrown away.
let wake = () => {};

onmessage = async ({ data }) => {
  if ("ping" in data) return postMessage({ pong: data.ping });
  const { program, at, playing: isPlaying } = data;
  playing = isPlaying;
  if (program) {
    module = null;
    current = null;
    module = await WebAssembly.compile(program);
  }
  if (module && (program || at !== undefined)) start(at ?? 0, Boolean(program));
  else current?.follow();
  wake();
};

function start(target, isNew, isFresh = false) {
  const run = current = { follow() { origin = performance.now() - shownAt; } };
  const isCurrent = () => run === current;
  const startMs = isFresh ? target : 0;
  postMessage({ isRestarted: true });
  const replayStart = performance.now();
  let lastTurn = replayStart;
  let previous = null;
  let isReplaying = true;
  let shownAt = target;
  let origin = 0; // When the program would have started if it always ran in real time.

  const print = (program) => {
    const lines = program?.lines.take();
    if (lines) postMessage({ lines });
  };

  const post = (colors, at) => {
    shownAt = at;
    const rgba = new Uint8Array(colors.length / 3 * 4);
    for (let from = 0, to = 0; from < colors.length; from += 3, to += 4) {
      rgba[to] = colors[from];
      rgba[to + 1] = colors[from + 1];
      rgba[to + 2] = colors[from + 2];
      rgba[to + 3] = 255;
    }
    postMessage({ at, colors: rgba, isFresh }, [rgba.buffer]);
  };

  const waitUntil = async (at) => {
    do {
      await nextTurn();
      if (!isCurrent()) return never;
      const rest = playing ? at - (performance.now() - origin) : Infinity;
      if (rest <= 0) return;
      await new Promise((resolve) => {
        wake = resolve;
        if (rest !== Infinity) setTimeout(resolve, rest);
      });
    } while (true);
  };

  async function show(program, colors) {
    const at = program.now;
    print(program);
    if (isReplaying) {
      const now = performance.now();
      if (at + FRAME_MS <= target) {
        // The next frame could be later than wanted, then this is the one to show.
        (previous ??= new Uint8Array(colors.length)).set(colors);
        program.now += FRAME_MS;
        if (now - lastTurn > YIELD_MS) {
          await nextTurn();
          if (!isCurrent()) return never;
          lastTurn = performance.now();
        }
        if (now - replayStart > LONGEST_REPLAY_MS) {
          start(target, false, true);
          return never;
        }
        return;
      }
      isReplaying = false;
      origin = now - target;
      if (at > target && previous) post(previous, target);
      else return present(program, colors, Math.max(at, target));
    }
    const copy = colors.slice(); // The memory could move while this waits.
    await waitUntil(at);
    present(program, copy, at);
  }

  function present(program, colors, at) {
    post(colors, at);
    // A program that is too slow skips frames instead of running in slow motion, like on a chip.
    const late = playing ? Math.floor((performance.now() - origin - program.now) / FRAME_MS) : 0;
    program.now += FRAME_MS * Math.max(1, late);
  }

  (async () => {
    let program;
    try {
      program = await load(module, {
        startMs,
        onLayout: (layout) => { if (isNew) postMessage({ layout }); },
        show: (colors) => isCurrent() ? show(program, colors) : never,
        suspending: (call) => new WebAssembly.Suspending(call),
      });
      if (!isCurrent()) return;
      await WebAssembly.promising(program.run)();
      if (!isCurrent()) return;
      if (!program.layout) throw new Error("it ended without a panel! or strips!");
      print(program);
      if (isReplaying && previous) post(previous, target);
      postMessage({ ended: true });
    } catch (error) {
      if (isCurrent()) print(program);
      if (isCurrent()) postMessage({ error: program ? program.explain(error) : error.message });
    }
  })();
}
