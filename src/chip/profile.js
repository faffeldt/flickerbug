// Finds out where the time of the chip goes: counts each block of code that runs, together with the calls that led there.

import { Chip } from "./chip.js";
import { TICKS_PER_MS } from "./clock.js";

const MOMENTS = 16;
const LONGEST_MS = 2000;
const GOLDEN = 0.618034; // Multiples of it spread evenly over the loop, however many there are.
const CYCLE_TICKS = 3; // At 160 MHz.
const SOFT_FLOAT = /^__\w*[sd]f/;

const newCall = (caller, site) => ({ caller, site, callees: new Map(), runs: [], jumps: [] });

/// Listens to a chip that gets it as its last argument.
export class Profile {
  #blocks = [];
  #main = newCall(null);
  #interrupt = newCall(null);
  #calls = [this.#main, this.#interrupt];
  #call = this.#main;
  #interrupted = null;
  /// The number of the block that runs now and the call it belongs to.
  #id = -1;
  #owner = null;

  /// Returns the number for `visit`. `parts` are `[address, cycles]` for each instruction, `jump` is what it costs more
  /// not to continue at `next`, and `does` is "call", "return", "resume" (after an interrupt) or undefined.
  add(block) {
    return this.#blocks.push(block) - 1;
  }

  visit = (id) => {
    const { start, parts, does } = this.#blocks[id];
    this.#leave(start);
    const call = this.#owner = this.#call;
    this.#id = id;
    call.runs[id] = (call.runs[id] ?? 0) + 1;
    if (does === "call") {
      const [site] = parts.at(-1);
      let next = call.callees.get(site);
      if (!next) {
        next = newCall(call, site);
        call.callees.set(site, next);
        this.#calls.push(next);
      }
      this.#call = next;
    } else if (does === "return") {
      this.#call = call.caller ?? call;
    } else if (does === "resume") {
      this.#call = this.#interrupted;
    }
  };

  /// The code wanted to continue at `pc`, but the handler comes first.
  interrupt(pc) {
    this.#leave(pc);
    this.#interrupted = this.#call;
    this.#call = this.#interrupt;
  }

  #leave(pc) {
    if (this.#id < 0) return;
    const { jump, next } = this.#blocks[this.#id];
    if (jump && pc !== next) this.#owner.jumps[this.#id] = (this.#owner.jumps[this.#id] ?? 0) + 1;
    this.#id = -1;
  }

  /// The chip starts again.
  restart() {
    this.#call = this.#main;
    this.#id = -1;
  }

  clear() {
    for (const call of this.#calls) Object.assign(call, { runs: [], jumps: [] });
  }

  /// Calls `add(cycles, place, isSoftFloat)` for everything that ran. A place is `{ line, name }`, as the outermost
  /// caller in the animation has them.
  sum(placeAt, add) {
    const isSoftFloat = (address) => SOFT_FLOAT.test(placeAt(address).name);
    const within = (outer, address) => {
      if (outer.line !== null && outer.name) return outer;
      const { line, name } = placeAt(address);
      return outer.line !== null ? { line: outer.line, name } : { line, name };
    };
    const outers = new Map([[null, { place: { line: null, name: null }, isFloat: false }]]);
    for (const call of this.#calls) {
      const caller = outers.get(call.caller);
      const outer = call.caller
        ? { place: within(caller.place, call.site), isFloat: caller.isFloat || isSoftFloat(call.site) }
        : caller;
      outers.set(call, outer);
      call.runs.forEach((runs, id) => {
        const { parts, jump } = this.#blocks[id];
        parts.forEach(([address, cycles], i) => {
          const jumps = i === parts.length - 1 ? jump * (call.jumps[id] ?? 0) : 0;
          add(runs * cycles + jumps, within(outer.place, address), outer.isFloat || isSoftFloat(address));
        });
      });
    }
  }
}

/// Runs the firmware at moments all over the loop. `places` are `[address, line, name]` for the code from there on.
/// `lines` in the result has the cycles per frame of each line of the animation and of the functions it calls.
export function profile({ image, leds, durationMs, places }) {
  const listener = new Profile();
  const chip = new Chip(image, leds, listener);
  const total = { frames: 0, ticks: 0, slept: 0, cycles: 0, softFloat: 0, firmware: 0, unknown: 0 };
  const lines = new Map();
  let slowest = { busyCycles: 0, atMs: 0 };

  const placeAt = (address) => {
    let [low, high] = [0, places.length];
    while (low < high) {
      const middle = low + high >> 1;
      if (places[middle][0] <= address) low = middle + 1;
      else high = middle;
    }
    const [, line, name] = places[low - 1] ?? [0, null, null];
    return { line, name };
  };
  const add = (cycles, { line, name }, isSoftFloat) => {
    total.cycles += cycles;
    if (isSoftFloat) total.softFloat += cycles;
    if (line === null) return void (total.firmware += cycles);
    if (line === 0) return void (total.unknown += cycles);
    const entry = lines.get(line) ?? { cycles: 0, functions: {} };
    lines.set(line, entry);
    entry.cycles += cycles;
    const title = name && !name.startsWith("__") ? name : "arithmetic";
    entry.functions[title] = (entry.functions[title] ?? 0) + cycles;
  };

  const start = performance.now();
  for (let i = 0; i < MOMENTS && (!i || performance.now() - start < LONGEST_MS); i++) {
    chip.start(Math.floor(i * GOLDEN % 1 * durationMs));
    chip.runToFrame(); // From here on it draws one frame while it sends the one before.
    listener.clear();
    const { now, slept, uptimeMs } = chip;
    chip.runToFrame();
    total.frames += 1;
    total.ticks += chip.now - now;
    total.slept += chip.slept - slept;
    const busyCycles = (chip.now - now - (chip.slept - slept)) / CYCLE_TICKS;
    if (busyCycles > slowest.busyCycles) slowest = { busyCycles, atMs: uptimeMs % durationMs };
    listener.sum(placeAt, add);
  }

  const perFrame = (value) => value / total.frames;
  return {
    frames: total.frames,
    slowest,
    frameMs: perFrame(total.ticks) / TICKS_PER_MS,
    busyCycles: perFrame(total.ticks - total.slept) / CYCLE_TICKS,
    cycles: perFrame(total.cycles),
    softFloat: perFrame(total.softFloat),
    firmware: perFrame(total.firmware),
    unknown: perFrame(total.unknown),
    lines: [...lines].sort(([a], [b]) => a - b).map(([line, { cycles, functions }]) => ({
      line,
      cycles: perFrame(cycles),
      functions: Object.entries(functions)
        .map(([name, cycles]) => ({ name, cycles: perFrame(cycles) }))
        .sort((a, b) => b.cycles - a.cycles),
    })),
  };
}
