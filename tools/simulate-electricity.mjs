// Simulates how electricity creeps across the panel and writes it into the bitmaps at the end of animations/electricity.rs:
//
//     node tools/simulate-electricity.mjs
//
// Growing a discharge takes far too long for an animation that a chip should show.
// This is the dielectric breakdown model of Niemeyer, Pietronero and Wiesmann: solve the electric field around the
// discharge, let it grow at a random spot where a strong field makes that likely, and repeat until it hits the
// opposite edge.

import { readFileSync, writeFileSync } from "node:fs";

const FILE = new URL("../animations/electricity.rs", import.meta.url);
const LEDS = 33;
const EDGES = [0, 2, 1, 3, 2, 0, 3, 1, 0, 3, 2, 1]; // Where each strike starts: top, right, bottom or left.
const BRANCHING = 1.5; // Lower values branch more.
const SWEEPS = 24;

function generator(seed) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let hash = Math.imul(seed ^ (seed >>> 15), seed | 1);
    hash ^= hash + Math.imul(hash ^ (hash >>> 7), hash | 61);
    return ((hash ^ (hash >>> 14)) >>> 0) / 2 ** 32;
  };
}

/** Grows from the top to the bottom. Cells come in the order of growth, `parent` is the number of an earlier cell. */
function grow(random) {
  const potential = Float64Array.from({ length: LEDS * LEDS }, (_, i) => Math.floor(i / LEDS) / (LEDS - 1));
  const taken = new Uint8Array(LEDS * LEDS);
  const parents = new Map(); // Free cells next to the discharge.
  const cells = [];
  let time = 0;

  const take = (x, y, parent) => {
    const at = y * LEDS + x;
    taken[at] = 1;
    potential[at] = 0;
    parents.delete(at);
    cells.push({ x, y, parent, time });
    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        const next = (y + dy) * LEDS + x + dx;
        const isInside = x + dx >= 0 && x + dx < LEDS && y + dy >= 0 && y + dy < LEDS;
        if (isInside && !taken[next] && !parents.has(next)) parents.set(next, cells.length - 1);
      }
    }
  };

  const relax = () => {
    for (let y = 0; y < LEDS - 1; y++) {
      for (let x = 0; x < LEDS; x++) {
        const at = y * LEDS + x;
        if (taken[at]) continue;
        const left = potential[x > 0 ? at - 1 : at + 1];
        const right = potential[x < LEDS - 1 ? at + 1 : at - 1];
        const above = potential[y > 0 ? at - LEDS : at + LEDS];
        potential[at] += 1.85 * ((left + right + above + potential[at + LEDS]) / 4 - potential[at]);
      }
    }
  };

  take(Math.floor(LEDS * (0.15 + 0.7 * random())), 0, -1);
  for (let i = 0; i < 300; i++) relax();
  while (cells.at(-1).y < LEDS - 1) {
    for (let i = 0; i < SWEEPS; i++) relax();
    const options = [...parents].map(([at, parent]) => {
      const { x, y } = cells[parent];
      const distance = Math.hypot((at % LEDS) - x, Math.floor(at / LEDS) - y);
      return { at, parent, chance: Math.max(0, potential[at] / distance) ** BRANCHING };
    });
    const total = options.reduce((sum, { chance }) => sum + chance, 0);
    let pick = random() * total;
    const { at, parent } = options.find(({ chance }) => (pick -= chance) <= 0) ?? options.at(-1);
    // A stronger field grows faster, so the discharge speeds up when it gets close to the other side.
    time += total ** (-1 / BRANCHING);
    take(at % LEDS, Math.floor(at / LEDS), parent);
  }
  return cells;
}

/** What each LED shows: when the discharge arrives, how bright it creeps (both 0..1) and if it is on the direct way. */
function strike(edge, seed) {
  const cells = grow(generator(seed));
  const carried = cells.map(() => 1); // The current of a cell feeds everything that grew out of it.
  for (let i = cells.length - 1; i > 0; i--) carried[cells[i].parent] += carried[i];
  const leds = Array.from({ length: LEDS * LEDS }, () => ({ arrival: 0, creep: 0, direct: 0 }));
  const places = cells.map(({ x, y }) => {
    const [column, row] = [
      [x, y],
      [LEDS - 1 - y, x],
      [LEDS - 1 - x, LEDS - 1 - y],
      [y, LEDS - 1 - x],
    ][edge];
    return row * LEDS + column;
  });
  cells.forEach(({ time }, i) => {
    const current = Math.min(1, carried[i] / 40);
    leds[places[i]] = { arrival: time / cells.at(-1).time, creep: 0.3 + 0.7 * current ** 0.5, direct: 0 };
  });
  for (let i = cells.length - 1; i >= 0; i = cells[i].parent) leds[places[i]].direct = 1;
  return leds;
}

/** Splits numbers into one picture per bit, all strikes next to each other. */
function bitmaps(name, strikes, bits, number) {
  const highest = 2 ** bits - 1;
  return Array.from({ length: bits }, (_, i) => {
    const bit = 2 ** (bits - 1 - i);
    const rows = Array.from({ length: LEDS }, (_, y) =>
      strikes
        .flatMap((leds) => leds.slice(y * LEDS, (y + 1) * LEDS))
        .map((led) => (Math.round(number(led) * highest) & bit ? "#" : "."))
        .join(""),
    );
    return `\nconst ${name}_${bit}: &[&str] = &[\n${rows.map((row) => `    "${row}",\n`).join("")}];\n`;
  });
}

const strikes = EDGES.map((edge, i) => strike(edge, i + 1));
const pictures = [
  ...bitmaps("ARRIVAL", strikes, 6, ({ arrival }) => arrival),
  // The animation squares this. Lit LEDs have at least 8, so CREEP_8 alone tells which ones are.
  ...bitmaps("CREEP", strikes, 4, ({ creep }) => Math.sqrt(creep)),
  ...bitmaps("DIRECT", strikes, 1, ({ direct }) => direct),
];
const [animation] = readFileSync(FILE, "utf8").split("\nconst ARRIVAL_32:");
writeFileSync(FILE, `${animation}${pictures.join("")}`);
