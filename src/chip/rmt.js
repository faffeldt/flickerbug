// The RMT, which turns a list of durations into a signal. Only what is needed to send on the first channel.

import { LATCH_TICKS } from "./strip.js";

const APB_CLOCK_TICKS = 6; // 80 MHz.
const WORDS_PER_BLOCK = 48;
const WORDS = 4 * WORDS_PER_BLOCK;

const CONF0 = 0x10, INT_RAW = 0x38, INT_ST = 0x3c, INT_ENA = 0x40, INT_CLR = 0x44, TX_LIM = 0x58, SYS_CONF = 0x68;
const MEMORY = 0x400;

const TX_START = 1, MEM_RD_RST = 1 << 1, MEM_TX_WRAP_EN = 1 << 4;
const TX_END = 1, TX_THR_EVENT = 1 << 8;

export class Rmt {
  /// When to call `advance` at the latest.
  next = Infinity;
  #conf = 0;
  #limit = 128;
  #divider = 2;
  #raw = 0;
  #enabled = 0;
  #memory = new Uint32Array(WORDS);
  #isSending = false;
  /// The next word to send, when that starts and how many were sent since the last event.
  #position = 0;
  #time = 0;
  #sinceEvent = 0;
  #idleSince = 0;
  #output;

  /// `output` gets each level and for how long the signal had it.
  constructor(output) {
    this.#output = output;
  }

  get interrupt() {
    return (this.#raw & this.#enabled) !== 0;
  }

  read(register) {
    if (register >= MEMORY) return this.#memory[register - MEMORY >> 2] ?? 0;
    switch (register) {
      case CONF0: return this.#conf;
      case INT_RAW: return this.#raw;
      case INT_ST: return this.#raw & this.#enabled;
      case INT_ENA: return this.#enabled;
      case TX_LIM: return this.#limit;
      default: return 0;
    }
  }

  write(register, value, now) {
    if (register >= MEMORY) {
      const word = register - MEMORY >> 2;
      if (this.#isSending && this.#isSoon(word)) {
        // What was sent until now had the old value.
        this.advance(now);
        this.#memory[word] = value;
        this.#plan();
      } else if (word < WORDS) {
        this.#memory[word] = value;
      }
      return;
    }
    switch (register) {
      case CONF0:
        this.#conf = value & ~(TX_START | MEM_RD_RST | 1 << 2 | 1 << 23 | 1 << 24);
        if (value & MEM_RD_RST) this.#position = 0;
        if (value & TX_START) this.#start(now);
        break;
      case INT_ENA: this.#enabled = value; break;
      case INT_CLR: this.#raw &= ~value; break;
      case TX_LIM: this.#limit = value & 0x1ff; break;
      case SYS_CONF: this.#divider = 1 + (value >>> 4 & 0xff); break;
    }
  }

  get #size() {
    return Math.min((this.#conf >>> 16 & 7) * WORDS_PER_BLOCK, WORDS);
  }

  /// The ticks of one step of a duration.
  get #step() {
    return APB_CLOCK_TICKS * this.#divider * (this.#conf >>> 8 & 0xff || 256);
  }

  #start(now) {
    this.#output(false, now - this.#idleSince);
    this.#isSending = true;
    this.#time = now;
    this.#sinceEvent = 0;
    this.#plan();
  }

  /// Whether the word is sent before the next event.
  #isSoon(word) {
    const size = this.#size;
    return word < size && (word - this.#position + size) % size < this.#limit - this.#sinceEvent;
  }

  /// Finds out when the next event is, if the memory stays as it is.
  #plan() {
    const [size, step] = [this.#size, this.#step];
    let time = this.#time;
    let position = this.#position;
    for (let count = this.#sinceEvent; count < this.#limit; count++) {
      const word = this.#memory[position];
      time += ((word & 0x7fff) + (word >>> 16 & 0x7fff)) * step;
      if (!(word & 0x7fff) || !(word >>> 16 & 0x7fff)) break;
      position = this.#follow(position, size);
    }
    this.next = time;
  }

  #follow(position, size) {
    if (position + 1 < size) return position + 1;
    return this.#conf & MEM_TX_WRAP_EN ? 0 : position;
  }

  /// Sends everything that is over by `now`.
  advance(now) {
    if (!this.#isSending) {
      this.#output(false, now - this.#idleSince);
      this.#idleSince = now;
      this.next = Infinity;
      return;
    }
    const [size, step] = [this.#size, this.#step];
    while (this.#isSending) {
      const word = this.#memory[this.#position];
      const [first, second] = [(word & 0x7fff) * step, (word >>> 16 & 0x7fff) * step];
      if (this.#time + first + second > now) break;
      if (first) this.#output((word >>> 15 & 1) === 1, first);
      if (first && second) this.#output(word >>> 31 === 1, second);
      this.#time += first + second;
      if (!first || !second) {
        this.#isSending = false;
        this.#idleSince = this.#time;
        this.#raw |= TX_END;
        this.next = this.#time + LATCH_TICKS;
        return;
      }
      this.#position = this.#follow(this.#position, size);
      this.#sinceEvent += 1;
      if (this.#sinceEvent === this.#limit) {
        this.#sinceEvent = 0;
        this.#raw |= TX_THR_EVENT;
        this.#plan();
      }
    }
  }
}
