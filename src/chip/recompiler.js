// Translates machine code into WebAssembly, because interpreting it would be too slow for real time.
//
// Every guest function becomes one WebAssembly function. It keeps the registers it works with in locals and only
// writes them back to memory where other code can see them: before calls and when it returns.
// Guest calls are WebAssembly calls. A function returns `[pc, budget]`: where the guest wants to continue and how many
// cycles are left. If a caller gets another pc than expected, it returns that pc as well, until a dispatcher takes over.
// So the WebAssembly stack never holds any state of the guest, and an interrupt can happen at every loop and call.

import { decode } from "./riscv.js";
import { Code, I32, assemble, op } from "./wasm.js";

/// Where the chip's memory is inside of the WebAssembly memory.
export const REGISTERS = 0;
export const WINDOW = 0x10000; // Data addresses from 0x3c000000 to 0x3fffffff.
export const WINDOW_START = 0x3c000000;
export const WINDOW_SIZE = 0x4000000;
export const RAM_START = 0x3fc80000;
export const RAM_SIZE = 0x60000;
export const CODE_START = 0x42000000;
export const CODE_SIZE = 0x400000;
const ENTRIES = WINDOW + WINDOW_SIZE; // For each possible address of an instruction: table index << 16 | entry.
export const MEMORY_PAGES = (ENTRIES + CODE_SIZE * 2) / 0x10000;

/// In a returned pc: this instruction needs the chip, such as `wfi`. Instructions never have odd addresses.
export const SYSTEM = 1;

// Approximate cycles, as Espressif does not publish them. An instruction takes one, and these take more.
const JUMP_CYCLES = 2;
const LOAD_USE_CYCLES = 1;
const DIVIDE_CYCLES = 16;

const ALL = -1;
const RA = 1;

const BRANCHES = { beq: op.eq, bne: op.ne, blt: op.lt_s, bge: op.ge_s, bltu: op.lt_u, bgeu: op.ge_u };
const LOADS = { lb: op.load8_s, lh: op.load16_s, lw: op.load, lbu: op.load8_u, lhu: op.load16_u };
const STORES = { sb: op.store8, sh: op.store16, sw: op.store };
const SIZES = { b: 1, h: 2, w: 4 };
const IMMEDIATE = {
  addi: op.add, slti: op.lt_s, sltiu: op.lt_u, xori: op.xor, ori: op.or, andi: op.and,
  slli: op.shl, srli: op.shr_u, srai: op.shr_s,
};
const REGISTER = {
  add: op.add, sub: op.sub, slt: op.lt_s, sltu: op.lt_u, xor: op.xor, or: op.or, and: op.and,
  sll: op.shl, srl: op.shr_u, sra: op.shr_s, mul: op.mul,
};
const MULTIPLY_HIGH = {
  mulh: [op.extend_s, op.extend_s], mulhsu: [op.extend_s, op.extend_u], mulhu: [op.extend_u, op.extend_u],
};
const DIVIDE = { div: op.div_s, divu: op.div_u, rem: op.rem_s, remu: op.rem_u };

const SYSTEM_OPS = Object.fromEntries([
  "illegal", "ecall", "ebreak", "wfi", "mret", "csrrw", "csrrs", "csrrc", "csrrwi", "csrrsi", "csrrci",
].map((name) => [name, true]));

const TRANSLATED_TYPE = 0, LOAD_TYPE = 1, STORE_TYPE = 2, FIND_TYPE = 3, DISPATCH_TYPE = 4, VISIT_TYPE = 5;
const TYPES = [
  [[I32, I32], [I32, I32]], // (entry, budget) -> (pc, budget)
  [[I32, I32, I32], [I32]], // (address, funct3, budget) -> value
  [[I32, I32, I32, I32], [I32]], // (address, value, size, budget) -> budget
  [[I32], [I32]], // (pc) -> entry
  [[I32, I32, I32], [I32, I32]], // (pc, until, budget) -> (pc, budget)
  [[I32], []], // (number of the block)
];
const IMPORTS = [
  ["chip", "load", LOAD_TYPE], ["chip", "store", STORE_TYPE], ["chip", "find", FIND_TYPE],
  ["chip", "dispatch", DISPATCH_TYPE], ["chip", "visit", VISIT_TYPE],
];
const [LOAD, STORE, FIND, DISPATCH, VISIT] = [0, 1, 2, 3, 4];

// The locals of a translated function. The registers follow, x0 is not used.
const ENTRY = 0, BUDGET = 1, ADDRESS = 2, REGISTER_0 = 3;

const bit = (register) => register ? 1 << register : 0;

function* registersIn(set) {
  for (let register = 1; register < 32; register++) if (set >>> register & 1) yield register;
}

// Where the code goes

const sources = ({ op, rs1, rs2 }) =>
  op in BRANCHES || op in REGISTER || op in MULTIPLY_HIGH || op in DIVIDE || op in STORES ? bit(rs1) | bit(rs2)
    : op === "jalr" || op in IMMEDIATE || op in LOADS ? bit(rs1) : 0;
const isReturn = ({ op, rd, rs1, imm }) => op === "jalr" && !rd && rs1 === RA && imm === 0;
const target = ({ op, rd }) => op in BRANCHES || op in STORES ? 0 : bit(rd);

/// Follows the code from `start` to its ends. Other functions only count as calls, even if they are jumped to.
function explore(start, fetch, functions) {
  const instructions = new Map();
  const leaders = new Set([start]);
  const calls = new Set();
  const queue = [start];
  const isOther = (pc) => pc !== start && functions.has(pc);

  while (queue.length) {
    let pc = queue.pop();
    let before = null;
    while (!instructions.has(pc)) {
      const it = { pc, ...decode(fetch(pc)) };
      it.next = pc + it.size;
      instructions.set(pc, it);
      const lead = (to) => {
        if (isOther(to)) return calls.add(to);
        leaders.add(to);
        queue.push(to);
      };

      it.ends = true;
      if (it.op in BRANCHES) {
        it.to = pc + it.imm;
        lead(it.to);
        lead(it.next);
      } else if (it.op === "jal" || it.op === "jalr") {
        if (it.op === "jal") it.to = pc + it.imm;
        // Far calls load the upper part of the address right before.
        else if (it.rs1 && before?.rd === it.rs1 && before.op === "auipc") it.to = before.pc + before.imm + it.imm & ~1;
        else if (it.rs1 && before?.rd === it.rs1 && before.op === "lui") it.to = before.imm + it.imm & ~1;
        if (it.rd) {
          if (it.to !== undefined) calls.add(it.to);
          lead(it.next);
        } else if (it.to !== undefined) {
          lead(it.to);
        }
      } else if (it.op in SYSTEM_OPS) {
        if (it.op !== "illegal") lead(it.next);
      } else {
        it.ends = false;
      }
      if (it.ends) break;
      before = it;
      pc = it.next;
      if (isOther(pc)) {
        calls.add(pc);
        break;
      }
    }
  }

  for (const leader of leaders) {
    // Whoever jumps right to it can have another address in the register.
    const it = instructions.get(leader);
    if (it.op === "jalr") it.to = undefined;
  }
  const blocks = [...leaders].sort((a, b) => a - b).map((leader) => {
    const list = [];
    for (let it = instructions.get(leader); it; it = instructions.get(it.next)) {
      list.push(it);
      if (it.ends || leaders.has(it.next)) break;
    }
    return { start: leader, instructions: list, last: list.at(-1) };
  });
  return { start, blocks, calls };
}

function exploreAll(start, fetch, known) {
  // First find out where functions start, then cut the code there.
  const starts = new Set([start]);
  const all = new Set([start, ...known.keys()]);
  for (const from of starts) {
    for (const to of explore(from, fetch, all).calls) if (!all.has(to)) starts.add(to);
    for (const to of starts) all.add(to);
  }
  return new Map([...starts].map((from) => [from, explore(from, fetch, all)]));
}

/// Which registers can be different after a call. Everything if not all of the called code is known.
function findChanges(functions, known) {
  const changes = new Map();
  const visit = (start) => {
    if (changes.has(start)) return changes.get(start);
    const it = functions.get(start);
    if (!it) return known.get(start)?.changes ?? ALL;
    changes.set(start, ALL); // For recursion.
    let set = 0;
    for (const { last, instructions } of it.blocks) {
      for (const instruction of instructions) set |= target(instruction);
      if (last.op in SYSTEM_OPS || last.op === "jalr" && last.to === undefined && !isReturn(last)) set = ALL;
    }
    for (const called of it.calls) set |= visit(called);
    changes.set(start, set);
    return set;
  };
  for (const start of functions.keys()) visit(start);
  return changes;
}

// Translation

/// Loops as ranges of blocks from the target of a jump back to the last place that jumps there, all properly nested.
function findLoops(blocks, indexOf) {
  const ends = new Map();
  blocks.forEach(({ last }, i) => {
    const to = last.rd ? undefined : indexOf.get(last.to);
    if (to <= i) ends.set(to, Math.max(ends.get(to) ?? 0, i));
  });
  const loops = [...ends].map(([start, end]) => ({ start, end })).sort((a, b) => a.start - b.start);
  for (let changed = true; changed;) {
    changed = false;
    for (const outer of loops) {
      for (const inner of loops) {
        if (inner.start > outer.start && inner.start <= outer.end && inner.end > outer.end) {
          outer.end = inner.end;
          changed = true;
        }
      }
    }
  }
  return loops;
}

class Translation {
  code = new Code();
  /// Registers that are in locals, and those of them that are newer than in memory.
  cached = 0;
  dirty = 0;

  constructor({ start, blocks }, context) {
    this.context = context;
    this.blocks = blocks;
    this.indexOf = new Map(blocks.map((block, i) => [block.start, i]));
    this.loops = findLoops(blocks, this.indexOf);
    blocks.forEach((block, i) => {
      block.index = i;
      block.loop = this.loops.find((loop) => loop.start === i);
      block.states = [];
    });

    // Entries are where a dispatcher can start: after calls, at loops and where an instruction needed the chip.
    const entries = new Set([this.indexOf.get(start), ...this.loops.map((loop) => loop.start)]);
    for (const { last } of blocks) {
      if (last.rd && (last.op === "jal" || last.op === "jalr")) entries.add(this.indexOf.get(last.next));
      if (last.op in SYSTEM_OPS && last.op !== "illegal") entries.add(this.indexOf.get(last.next));
    }
    for (const { index, last } of blocks) {
      for (const to of this.successors(last)) if (this.isIntoLoop(index, to)) entries.add(to);
    }
    this.entries = [...entries].filter((entry) => entry !== undefined).sort((a, b) => a - b);
    this.entryOf = new Map(this.entries.map((block, i) => [block, i + 1]));
  }

  /// The blocks that directly follow, without those after calls.
  successors(last) {
    const next = this.indexOf.get(last.next);
    const to = last.rd ? undefined : this.indexOf.get(last.to);
    if (last.op in BRANCHES) return [to, next].filter((block) => block !== undefined);
    if (last.ends) return to === undefined ? [] : [to];
    return next === undefined ? [] : [next];
  }

  /// The loops around a block, the outermost first. The start of a loop is outside of it for those who jump there.
  loopsAround(block) {
    return this.loops.filter((loop) => loop.start < block && block <= loop.end);
  }

  isIntoLoop(from, to) {
    return to > from && this.loopsAround(to).some((loop) => from < loop.start);
  }

  translate() {
    this.plan();
    this.openScope(null);
    this.blocks.forEach((block, i) => {
      if (this.isLabel.has(i)) this.code.close();
      if (block.loop) {
        this.code.open(op.loop, `loop ${i}`);
        this.openScope(block.loop);
      }
      this.block(block);
      for (const loop of this.loops) if (loop.end === i) this.code.close();
    });
    this.code.emit(op.unreachable);
    return this.code;
  }

  // Registers in locals

  /// Decides for each block which registers are in locals when it starts, so all ways into it agree.
  plan() {
    for (const block of this.blocks) {
      const { loop, index } = block;
      if (loop) {
        // Everything the loop uses stays in locals all the time.
        const inside = this.blocks.slice(loop.start, loop.end + 1).flatMap(({ instructions }) => instructions);
        block.dirty = inside.reduce((set, it) => set | target(it), 0);
        block.cached = inside.reduce((set, it) => set | sources(it), block.dirty);
      } else {
        block.cached = block.states.reduce((set, state) => set & state.cached, block.states.length ? ALL : 0);
        block.dirty = block.states.reduce((set, state) => set | state.dirty, 0) & block.cached;
      }
      const state = { cached: block.cached, dirty: block.dirty };
      for (const it of block.instructions) {
        state.dirty |= target(it);
        state.cached |= sources(it) | target(it);
      }
      for (const to of this.successors(block.last)) {
        if (to > index && !this.isIntoLoop(index, to)) this.blocks[to].states.push(state);
      }
      const { last } = block;
      if (last.rd && last.ends && !(last.op in SYSTEM_OPS)) {
        const changes = last.to === undefined ? ALL : this.context.changesOf(last.to);
        const after = this.blocks[this.indexOf.get(last.next)];
        after?.states.push({ cached: state.cached & ~changes, dirty: 0 }); // Without one another function follows.
      }
    }
  }

  loadRegisters(set) {
    for (const register of registersIn(set)) {
      this.code.const(0).memory(op.load, REGISTERS + 4 * register).set(REGISTER_0 + register);
    }
  }

  storeRegisters(set) {
    for (const register of registersIn(set)) {
      this.code.const(0).get(REGISTER_0 + register).memory(op.store, REGISTERS + 4 * register);
    }
  }

  use(set) {
    this.loadRegisters(set & ~this.cached);
    this.cached |= set;
  }

  read(register) {
    return register ? this.code.get(REGISTER_0 + register) : this.code.const(0);
  }

  write(register) {
    if (!register) return this.code.emit(0x1a);
    this.cached |= bit(register);
    this.dirty |= bit(register);
    return this.code.set(REGISTER_0 + register);
  }

  // Jumps

  /// Opens the labels for all jumps to blocks inside of `loop`, or of the whole function without one.
  openScope(loop) {
    this.isLabel ??= new Set();
    const isDirectlyInside = (block) => (this.loopsAround(block).at(-1) ?? null) === loop;
    const labels = new Set(this.entries.filter(isDirectlyInside));
    for (const { index, last } of this.blocks) {
      for (const to of this.successors(last)) if (to > index && isDirectlyInside(to)) labels.add(to);
    }
    for (const label of [...labels].sort((a, b) => b - a)) {
      this.isLabel.add(label);
      this.code.open(op.block, `block ${label}`);
    }

    const inside = this.entries.filter((entry) => !loop || loop.start < entry && entry <= loop.end);
    if (!inside.length) return;
    // Someone wants to go further into the loop. Loops inside of this one do the same again.
    const { code } = this;
    code.open(op.block, "start").get(ENTRY).emit(op.eqz).jumpIf("start");
    code.get(ENTRY).jumpTable(["start", ...this.entries.map((entry) => {
      if (!inside.includes(entry)) return "start";
      const way = [...this.loopsAround(entry).map((around) => around.start), entry];
      return `block ${way.find((block) => isDirectlyInside(block))}`;
    })]);
    code.close();
  }

  /// Goes to a block of this function from the one with the index `from`.
  goTo(to, from) {
    const block = this.blocks[to];
    const { code } = this;
    if (to <= from) {
      code.get(BUDGET).const(0).emit(op.le_s).open(op.if);
      this.leave(() => code.const(block.start));
      code.close();
    }
    if (this.isIntoLoop(from, to)) {
      this.storeRegisters(this.dirty);
      code.const(this.entryOf.get(to)).set(ENTRY);
      code.jump(`block ${this.loopsAround(to).find((loop) => from < loop.start).start}`);
      return;
    }
    this.storeRegisters(this.dirty & ~block.dirty);
    this.loadRegisters(block.cached & ~this.cached);
    if (to <= from) code.jump(`loop ${to}`);
    else if (to !== from + 1 || code.labels.at(-1) !== `block ${to}`) code.jump(`block ${to}`);
  }

  /// Returns to whoever called with the pc that `pushPc` puts on the stack.
  leave(pushPc) {
    this.storeRegisters(this.dirty);
    pushPc();
    this.code.get(BUDGET).emit(op.return);
  }

  /// Goes to an address outside or inside of this function that is known now.
  goToAddress(address, from) {
    const to = this.indexOf.get(address);
    if (to !== undefined) return this.goTo(to, from);
    // The end of this function is a call of another one, which then returns to our caller.
    this.storeRegisters(this.dirty);
    this.callFunction(address);
    this.code.emit(op.return);
  }

  /// Leaves the results on the stack. All registers must be stored.
  callFunction(address) {
    const { code } = this;
    code.get(BUDGET).const(0).emit(op.le_s).open(op.if);
    code.const(address).get(BUDGET).emit(op.return);
    code.close();
    const { index, entry, tableIndex } = this.context.find(address);
    code.const(entry).get(BUDGET);
    if (index !== undefined) code.call(index);
    else code.const(tableIndex).callIndirect(TRANSLATED_TYPE);
  }

  spend(cycles) {
    if (cycles) this.code.get(BUDGET).const(cycles).emit(op.sub).set(BUDGET);
  }

  // Blocks

  block(block) {
    const { code } = this;
    const { index, instructions, last } = block;
    this.cached = block.cached;
    this.dirty = block.dirty;
    if (this.entryOf.has(index)) {
      code.get(ENTRY).open(op.if);
      this.loadRegisters(block.cached);
      code.const(0).set(ENTRY);
      code.close();
    }

    const costs = instructions.map((it, i) => {
      const waits = i > 0 && instructions[i - 1].op in LOADS && target(instructions[i - 1]) & sources(it);
      return 1 + (waits ? LOAD_USE_CYCLES : 0) + (it.op in DIVIDE ? DIVIDE_CYCLES : 0);
    });
    if (this.context.profile) code.const(this.context.profile.add(describe(block, costs))).call(VISIT);
    let rest = costs.reduce((sum, cost) => sum + cost, 0);
    this.spend(rest);
    instructions.forEach((it, i) => {
      rest -= costs[i];
      this.use(sources(it));
      if (!it.ends) this.instruction(it, rest);
    });
    this.end(last, index);
  }

  /// The way out of a block.
  end(last, index) {
    const { code } = this;
    const { op: name, rd, rs1, rs2, imm, next, to } = last;
    if (!last.ends) {
      this.goToAddress(next, index);
    } else if (name in BRANCHES) {
      this.read(rs1);
      this.read(rs2).emit(BRANCHES[name]).open(op.if);
      const { cached, dirty } = this;
      this.spend(JUMP_CYCLES);
      this.goToAddress(to, index);
      code.close();
      Object.assign(this, { cached, dirty });
      this.goToAddress(next, index);
    } else if (name in SYSTEM_OPS) {
      this.leave(() => code.const(last.pc | SYSTEM));
    } else {
      this.spend(JUMP_CYCLES);
      if (to === undefined) this.read(rs1).const(imm).emit(op.add).const(~1).emit(op.and).set(ADDRESS);
      if (rd) {
        code.const(next);
        this.write(rd);
        this.call(to, next);
        this.cached &= ~(to === undefined ? ALL : this.context.changesOf(to));
        this.dirty = 0;
        this.goToAddress(next, index);
      } else if (to === undefined) {
        this.leave(() => code.get(ADDRESS));
      } else {
        this.goToAddress(to, index);
      }
    }
  }

  call(to, next) {
    const { code } = this;
    this.storeRegisters(this.dirty);
    if (to === undefined) {
      code.get(ADDRESS).const(next).get(BUDGET).call(DISPATCH);
    } else {
      this.callFunction(to);
      if (this.context.changesOf(to) === ALL) {
        // It can end anywhere, for example with a jump to a computed address. Follow it until it comes back.
        code.set(BUDGET).const(next).get(BUDGET).call(DISPATCH);
      }
    }
    code.set(BUDGET).tee(ADDRESS).const(next).emit(op.ne).open(op.if);
    code.get(ADDRESS).get(BUDGET).emit(op.return);
    code.close();
  }

  /// `rest` is what the instructions after this one cost, which is already subtracted from the budget.
  instruction({ op: name, pc, rd, rs1, rs2, imm }, rest) {
    const { code } = this;
    if (name in IMMEDIATE) {
      if (!rd) return;
      if (name === "addi" && !rs1) code.const(imm);
      else if (name === "addi" && !imm) this.read(rs1);
      else this.read(rs1).const(imm).emit(IMMEDIATE[name]);
      this.write(rd);
    } else if (name in REGISTER) {
      this.read(rs1);
      this.read(rs2).emit(REGISTER[name]);
      this.write(rd);
    } else if (name in LOADS) {
      this.address(rs1, imm, WINDOW_START);
      code.const(WINDOW_SIZE).emit(op.lt_u).open(op.if, null, I32);
      code.get(ADDRESS).memory(LOADS[name], WINDOW).emit(op.else);
      code.get(ADDRESS).const(WINDOW_START).emit(op.add).const(FUNCT3[name]);
      code.get(BUDGET).const(rest).emit(op.add).call(LOAD).close();
      this.write(rd);
    } else if (name in STORES) {
      this.address(rs1, imm, RAM_START);
      code.const(RAM_SIZE).emit(op.lt_u).open(op.if);
      code.get(ADDRESS);
      this.read(rs2).memory(STORES[name], WINDOW + RAM_START - WINDOW_START).emit(op.else);
      code.get(ADDRESS).const(RAM_START).emit(op.add);
      this.read(rs2).const(SIZES[name[1]]).get(BUDGET).const(rest).emit(op.add).call(STORE);
      code.const(rest).emit(op.sub).set(BUDGET).close();
    } else if (name === "lui" || name === "auipc") {
      code.const(name === "lui" ? imm : pc + imm);
      this.write(rd);
    } else if (name in MULTIPLY_HIGH) {
      const [extendLeft, extendRight] = MULTIPLY_HIGH[name];
      this.read(rs1).emit(extendLeft);
      this.read(rs2).emit(extendRight, op.i64_mul, op.i64_const, 32, op.i64_shr_u, op.wrap);
      this.write(rd);
    } else if (name in DIVIDE) {
      this.divide(name, rs1, rs2);
      this.write(rd);
    } else if (!name.startsWith("fence")) {
      throw new Error(`cannot translate ${name}`);
    }
  }

  /// Leaves the address relative to `start` on the stack and in its local.
  address(register, offset, start) {
    this.read(register).const(offset - start).emit(op.add).tee(ADDRESS);
  }

  /// Dividing by zero is defined on RISC-V, and so is the only quotient that is too large.
  divide(name, rs1, rs2) {
    const { code } = this;
    const isSigned = name === "div" || name === "rem";
    const isQuotient = name.startsWith("div");
    this.read(rs2).emit(op.eqz).open(op.if, null, I32);
    if (isQuotient) code.const(-1);
    else this.read(rs1);
    code.emit(op.else);
    if (isSigned) {
      this.read(rs2).const(-1).emit(op.eq).open(op.if, null, I32);
      if (isQuotient) {
        code.const(0);
        this.read(rs1).emit(op.sub);
      } else {
        code.const(0);
      }
      code.emit(op.else);
    }
    this.read(rs1);
    this.read(rs2).emit(DIVIDE[name]);
    if (isSigned) code.close();
    code.close();
  }
}

/// What a profile needs to know about a block.
function describe({ start, instructions, last }, costs) {
  const isJump = last.op === "jal" || last.op === "jalr";
  const parts = instructions.map(({ pc }, i) => [pc, costs[i] + (isJump && i === costs.length - 1 ? JUMP_CYCLES : 0)]);
  const does = isJump && last.rd ? "call" : isReturn(last) ? "return" : last.op === "mret" ? "resume" : undefined;
  return { start, next: last.next, parts, jump: last.op in BRANCHES ? JUMP_CYCLES : 0, does };
}

const FUNCT3 = { lb: 0, lh: 1, lw: 2, lbu: 4, lhu: 5 };

/// Runs translated code until the guest arrives at `until`, needs the chip or has used up its budget.
function dispatcher() {
  const PC = 0, UNTIL = 1, LEFT = 2, FOUND = 3;
  const code = new Code();
  code.open(op.block, "done").open(op.loop, "again");
  code.get(PC).get(UNTIL).emit(op.eq).jumpIf("done");
  code.get(LEFT).const(0).emit(op.le_s).jumpIf("done");
  code.get(PC).const(SYSTEM).emit(op.and).jumpIf("done");

  code.open(op.block, "found");
  code.get(PC).const(CODE_START).emit(op.sub).const(CODE_SIZE).emit(op.lt_u).open(op.if);
  code.get(PC).const(CODE_START).emit(op.sub).const(1).emit(op.shl).memory(op.load, ENTRIES).tee(FOUND).jumpIf("found");
  code.close();
  code.get(PC).call(FIND).set(FOUND);
  code.close();

  code.get(FOUND).const(0xffff).emit(op.and).get(LEFT);
  code.get(FOUND).const(16).emit(op.shr_u).callIndirect(TRANSLATED_TYPE);
  code.set(LEFT).set(PC).jump("again");
  code.close().close();
  code.get(PC).get(LEFT);
  return code;
}

export class Recompiler {
  memory = new WebAssembly.Memory({ initial: MEMORY_PAGES });
  table = new WebAssembly.Table({ element: "anyfunc", initial: 1 });
  /// By the address where they start: the index in the table, the entry and the registers they change.
  #functions = new Map();
  #fetch;
  #profile;
  #imports;

  /// `fetch` reads the 32 bits at an address, `load` and `store` do what is not a plain memory access.
  /// With a `profile`, the code tells it about every block that runs.
  constructor({ fetch, load, store, profile }) {
    this.#fetch = fetch;
    this.#profile = profile;
    this.#imports = {
      load, store, find: (pc) => this.#translate(pc), visit: profile?.visit ?? (() => {}),
      memory: this.memory, table: this.table,
    };
    const imports = IMPORTS.slice(0, DISPATCH);
    const functions = [{ type: DISPATCH_TYPE, locals: 1, code: dispatcher(), name: "dispatch" }];
    this.dispatch = this.#instantiate({ imports, functions }).dispatch;
    this.#imports.dispatch = this.dispatch;
  }

  #instantiate(parts) {
    const module = new WebAssembly.Module(assemble({ types: TYPES, memoryPages: MEMORY_PAGES, ...parts }));
    return new WebAssembly.Instance(module, { chip: this.#imports }).exports;
  }

  /// Translates everything that can be reached from `start` and returns its entry.
  #translate(start) {
    const explored = exploreAll(start, this.#fetch, this.#functions);
    const changes = findChanges(explored, this.#functions);
    const starts = [...explored.keys()];
    const firstIndex = this.table.grow(starts.length);
    const translations = new Map(starts.map((from, i) => [from, { index: i }]));
    const context = {
      profile: this.#profile,
      changesOf: (address) => changes.get(address) ?? this.#functions.get(address)?.changes ?? ALL,
      find: (address) => translations.get(address) ?? this.#functions.get(address),
    };
    for (const [from, it] of translations) {
      it.translation = new Translation(explored.get(from), context);
      it.entry = it.translation.entryOf.get(it.translation.indexOf.get(from));
      it.index += IMPORTS.length;
    }
    const functions = starts.map((from) => ({
      type: TRANSLATED_TYPE, locals: REGISTER_0 + 32 - 2, code: translations.get(from).translation.translate(),
      name: from.toString(16),
    }));
    const exports = this.#instantiate({ imports: IMPORTS, functions });
    const map = new Uint32Array(this.memory.buffer, ENTRIES); // Ignores what is outside of the flash.
    starts.forEach((from, i) => {
      const { translation, entry } = translations.get(from);
      const tableIndex = firstIndex + i;
      this.table.set(tableIndex, exports[from.toString(16)]);
      this.#functions.set(from, { tableIndex, entry, changes: changes.get(from) });
      for (const [block, number] of translation.entryOf) {
        const place = translation.blocks[block].start - CODE_START >>> 1;
        if (block === translation.indexOf.get(from) || !map[place]) map[place] = tableIndex << 16 | number;
      }
    });
    return firstIndex << 16 | translations.get(start).entry;
  }
}
