// Runs single instructions, encoded by LLVM, and checks what the specification says about their results.

import assert from "node:assert";
import { CODE_START, RAM_START, REGISTERS, Recompiler, WINDOW, WINDOW_START } from "../src/chip/recompiler.js";

const LOWEST = -(2 ** 31);
const [SP, A0, A1, A2, A3] = [2, 10, 11, 12, 13];
const EBREAK = 0x00100073;

function run(word, registers, memory = {}) {
  const isCompressed = (word & 3) !== 3;
  const code = isCompressed ? [word | EBREAK << 16, EBREAK >>> 16] : [word, EBREAK];
  const bytes = new DataView(new Uint32Array([...code, 0, 0]).buffer);
  const fetch = (pc) => bytes.getInt32(pc - CODE_START, true);
  const chip = new Recompiler({ fetch, load: assert.fail, store: assert.fail });
  const ram = new Int32Array(chip.memory.buffer, WINDOW + RAM_START - WINDOW_START, 1024);
  const file = new Int32Array(chip.memory.buffer, REGISTERS, 32);
  for (const [register, value] of Object.entries(registers)) file[register] = value;
  for (const [offset, value] of Object.entries(memory)) ram[offset / 4] = value;
  chip.dispatch(CODE_START, CODE_START + (isCompressed ? 2 : 4), 1000);
  return { file, ram };
}

// a2 = a0 op a1
for (const [name, word, a0, a1, expected] of [
  ["sub", 0x40b50633, 3, 5, -2],
  ["sll", 0x00b51633, 1, 33, 2],
  ["slt", 0x00b52633, -1, 1, 1],
  ["sltu", 0x00b53633, -1, 1, 0],
  ["srl", 0x00b55633, -1, 28, 15],
  ["sra", 0x40b55633, -16, 34, -4],
  ["mul", 0x02b50633, 0x10001, 0x10001, 0x20001],
  ["mulh", 0x02b51633, -1, -1, 0],
  ["mulhsu", 0x02b52633, -1, -1, -1],
  ["mulhu", 0x02b53633, -1, -1, -2],
  ["div", 0x02b54633, -7, 2, -3],
  ["div by zero", 0x02b54633, 7, 0, -1],
  ["div overflow", 0x02b54633, LOWEST, -1, LOWEST],
  ["divu", 0x02b55633, -1, 16, 0x0fffffff],
  ["divu by zero", 0x02b55633, 7, 0, -1],
  ["rem", 0x02b56633, -7, 2, -1],
  ["rem by zero", 0x02b56633, -7, 0, -7],
  ["rem overflow", 0x02b56633, LOWEST, -1, 0],
  ["remu", 0x02b57633, -1, 16, 15],
  ["remu by zero", 0x02b57633, -7, 0, -7],
  ["addi -3", 0xffd50613, 1, 0, -2],
  ["slti -3", 0xffd52613, -4, 0, 1],
  ["sltiu -3", 0xffd53613, 4, 0, 1],
  ["srai 5", 0x40555613, -64, 0, -2],
  ["lui 0xfffff", 0xfffff637, 0, 0, -4096],
  ["c.mv", 0x862a, 7, 0, 7],
]) assert.equal(run(word, { [A0]: a0, [A1]: a1 }).file[A2], expected, name);

// a2 = a2 op a3
for (const [name, word, a2, a3, expected] of [
  ["c.addi -32", 0x1601, 2, 0, -30],
  ["c.li -17", 0x563d, 0, 0, -17],
  ["c.lui 0xfffe1", 0x7605, 0, 0, -0x1f000],
  ["c.srli 9", 0x8225, -1, 0, 0x7fffff],
  ["c.srai 9", 0x8625, -1024, 0, -2],
  ["c.slli 9", 0x0626, 3, 0, 1536],
  ["c.andi -7", 0x9a65, 15, 0, 9],
  ["c.sub", 0x8e15, 3, 5, -2],
  ["c.xor", 0x8e35, 3, 5, 6],
  ["c.or", 0x8e55, 3, 5, 7],
  ["c.and", 0x8e75, 3, 5, 1],
]) assert.equal(run(word, { [A2]: a2, [A3]: a3 }).file[A2], expected, name);

assert.equal(run(0x1ff0, { [SP]: 4 }).file[A2], 1024, "c.addi4spn 1020");
assert.equal(run(0x7101, { [SP]: 1024 }).file[SP], 512, "c.addi16sp -512");
assert.equal(run(0x617d, { [SP]: 16 }).file[SP], 512, "c.addi16sp 496");
assert.equal(run(0x5d70, { [A0]: RAM_START }, { 124: 42 }).file[A2], 42, "c.lw 124(a0)");
assert.equal(run(0x567e, { [SP]: RAM_START }, { 252: 42 }).file[A2], 42, "c.lwsp 252(sp)");
assert.equal(run(0xdd70, { [A0]: RAM_START, [A2]: 42 }).ram[31], 42, "c.sw 124(a0)");
assert.equal(run(0xdfb2, { [SP]: RAM_START, [A2]: 42 }).ram[63], 42, "c.swsp 252(sp)");
