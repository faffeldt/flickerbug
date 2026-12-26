// WS2812 LEDs. Each one keeps the first 24 bits that arrive and passes on the rest.

import { TICKS_PER_US } from "./clock.js";

const ONE_TICKS = 0.55 * TICKS_PER_US; // The signal is high for longer than that for a one.
export const LATCH_TICKS = 280 * TICKS_PER_US; // Low for that long shows the new colours.

export class Strip {
  /// What the LEDs show: red, green, blue and alpha each.
  colors;
  /// How often they got new colours.
  frames = 0;
  #received;
  #bits = 0;
  #byte = 0;
  #low = 0;

  constructor(leds) {
    this.colors = new Uint8Array(leds * 4);
    this.#received = new Uint8Array(leds * 3);
  }

  /// The data line had this level for some time.
  signal(isHigh, ticks) {
    if (!isHigh) {
      this.#low += ticks;
      if (this.#low >= LATCH_TICKS && this.#bits) this.#latch();
      return;
    }
    this.#low = 0;
    this.#byte = this.#byte << 1 | (ticks > ONE_TICKS);
    this.#bits += 1;
    if (this.#bits % 8 === 0) this.#received[this.#bits / 8 - 1] = this.#byte; // Ignored after the last LED.
  }

  #latch() {
    const [from, to] = [this.#received, this.colors];
    for (let i = 0, led = 0; i < from.length; i += 3, led += 4) {
      to[led] = from[i + 1];
      to[led + 1] = from[i];
      to[led + 2] = from[i + 2];
      to[led + 3] = 255;
    }
    this.#bits = 0;
    this.frames += 1;
  }
}
