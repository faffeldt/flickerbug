// Turns what an animation prints into lines, and keeps one that prints all the time from filling the memory.

const MAX_LINES = 500;
const MAX_LINE = 1000;

export class Lines {
  /// How many lines were lost since the last `take`.
  #lost = 0;
  #lines = [];
  #open = "";
  #decoder = new TextDecoder();

  /// The bytes can end anywhere, also within a character.
  add(bytes, at) {
    const parts = (this.#open + this.#decoder.decode(bytes, { stream: true })).split("\n");
    this.#open = parts.pop().slice(0, MAX_LINE);
    for (const text of parts) {
      if (this.#lines.length < MAX_LINES) this.#lines.push({ at, text: text.slice(0, MAX_LINE) });
      else this.#lost += 1;
    }
  }

  /// The lines since the last call, each `{ at, text }` with a time in ms, or `undefined`.
  take() {
    if (!this.#lines.length) return undefined;
    const lines = this.#lines;
    if (this.#lost) lines.push({ at: lines.at(-1).at, text: `… and ${this.#lost} more lines` });
    this.#lines = [];
    this.#lost = 0;
    return lines;
  }
}
