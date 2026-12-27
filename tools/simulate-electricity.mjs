// Simulates how electricity creeps across the panel and writes it into the bitmaps of animations/electricity.toml:
//
//     node tools/simulate-electricity.mjs
//
// Formulas have no memory between frames, so they cannot grow a discharge themselves.
// This is the dielectric breakdown model of Niemeyer, Pietronero and Wiesmann: solve the electric field around the
// discharge, let it grow at a random spot where a strong field makes that likely, and repeat until it hits the
// opposite edge.

import { readFileSync, writeFileSync } from "node:fs";

const FILE = new URL("../animations/electricity.toml", import.meta.url);
const LEDS = 33;
const EDGES = [0, 2, 1, 3, 2, 0, 3, 1]; // Where each strike starts: top, right, bottom or left.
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

/** What each LED shows, all values 0..1: when the discharge arrives, how bright it creeps and how bright it flashes. */
function strike(edge, seed) {
  const cells = grow(generator(seed));
  const end = cells.at(-1).time;
  const carried = cells.map(() => 1); // The current of a cell feeds everything that grew out of it.
  for (let i = cells.length - 1; i > 0; i--) carried[cells[i].parent] += carried[i];
  const isTrunk = cells.map(() => false);
  for (let i = cells.length - 1; i >= 0; i = cells[i].parent) isTrunk[i] = true;

  const lights = cells.map(({ x, y, time }, i) => {
    const current = Math.min(1, carried[i] / 40);
    const [column, row] = [
      [x, y],
      [LEDS - 1 - y, x],
      [LEDS - 1 - x, LEDS - 1 - y],
      [y, LEDS - 1 - x],
    ][edge];
    return {
      column,
      row,
      time: time / end,
      creep: 0.25 + 0.75 * current ** 0.5,
      flash: isTrunk[i] ? 1 : 0.08 + 0.25 * current ** 0.5,
    };
  });

  return Array.from({ length: LEDS * LEDS }, (_, led) => {
    let [creep, flash, near, arrival] = [0, 0, 0, 0];
    for (const light of lights) {
      const squared = (light.column - (led % LEDS)) ** 2 + (light.row - Math.floor(led / LEDS)) ** 2;
      // A channel is exactly one LED wide to look sharp, only the flash lights up the air around it a little.
      if (squared === 0) {
        creep += light.creep;
        flash += light.flash;
      }
      flash += (light.flash * 0.03) / (1 + squared) ** 1.3;
      const weight = 1 / (0.02 + squared) ** 3;
      near += weight;
      arrival += weight * light.time;
    }
    return { arrival: arrival / near, creep: Math.min(1, creep), flash: Math.min(1, flash) };
  });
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
    return `${name}_${bit} = '''\n${rows.join("\n")}\n'''\n`;
  });
}

const strikes = EDGES.map((edge, i) => strike(edge, i + 1));
const pictures = [
  ...bitmaps("arrival", strikes, 6, ({ arrival }) => arrival),
  // The formula squares these, so that dark steps are as fine as the eye needs them.
  ...bitmaps("creep", strikes, 4, ({ creep }) => Math.sqrt(creep)),
  ...bitmaps("flash", strikes, 4, ({ flash }) => Math.sqrt(flash)),
];
const [animation] = readFileSync(FILE, "utf8").split("\n[bitmaps]\n");
writeFileSync(FILE, `${animation}\n[bitmaps]\n${pictures.join("")}`);
