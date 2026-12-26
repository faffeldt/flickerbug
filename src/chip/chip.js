// An ESP32-C3 with an LED strip at one of its pins.
//
// It contains what the firmware in `src/firmware` uses. Other registers only remember what was written to them.

import { TICKS_PER_MS } from "./clock.js";
import { decode } from "./riscv.js";
import {
  CODE_SIZE, CODE_START, RAM_SIZE, RAM_START, REGISTERS, Recompiler, SYSTEM, WINDOW, WINDOW_START,
} from "./recompiler.js";
import { Rmt } from "./rmt.js";
import { Strip } from "./strip.js";

const BOOT_MAGIC = 0xaedb041d;
const BOOT_START = CODE_START + 8;
const CONST_START = 0x3c000000;
const CODE_RAM_START = 0x40380000; // The same RAM as at RAM_START.

const DEVICES_START = 0x60000000;
const DEVICES_SIZE = 0xd1000;
const RMT = 0x60016000;
const RMT_SIZE = 0x800;
const GPIO_ENABLE = 0x60004020;
const GPIO_ENABLE_W1TS = 0x60004024;
const GPIO_ENABLE_W1TC = 0x60004028;
const GPIO_FUNC_OUT_SEL_CFG = 0x60004554;
const RMT_SIG_OUT0 = 51;
const SYSTIMER_UNIT0_OP = 0x60023004;
const SYSTIMER_UNIT0_VALUE_HI = 0x60023040;
const SYSTIMER_UNIT0_VALUE_LO = 0x60023044;
const SYSTIMER_VALUE_VALID = 1 << 29;
const SYSTIMER_TICKS = 30; // 16 MHz.
const CPU_PER_CONF = 0x600c0008;
const SYSCLK_CONF = 0x600c0058;
const RMT_INTR_MAP = 0x600c2070;
const CPU_INT_ENABLE = 0x600c2104;
const CPU_INT_PRI = 0x600c2114;
const CPU_INT_THRESH = 0x600c2194;

const CSR = { mstatus: 0x300, mtvec: 0x305, mepc: 0x341, mcause: 0x342 };
const MIE = 1 << 3;
const MPIE = 1 << 7;
const MACHINE = 3 << 11;

const LED_PIN = 10;
const NEVER = -2; // An address that no instruction has.
const LONGEST_RUN = TICKS_PER_MS;

const hex = (value) => `0x${(value >>> 0).toString(16).padStart(8, "0")}`;

export class Chip {
  strip;
  /// The time since the start, and how much of it the CPU slept.
  now;
  slept;

  #leds;
  #uptimeAtStart;
  #pc;
  #isSleeping;
  #control;
  #devices;
  #rmt;
  /// Ticks per cycle of the CPU.
  #cycle;
  /// The running code spends a budget of cycles until then.
  #end;
  #recompiler;
  #memory;
  #registers;

  /// `image` is what is in the flash.
  constructor(image, leds) {
    this.#leds = leds;
    this.#recompiler = new Recompiler({
      fetch: (address) => this.#fetch(address),
      load: (address, kind, budget) => this.#load(address >>> 0, kind, budget),
      store: (address, value, size, budget) => this.#store(address >>> 0, value, size, budget),
    });
    const { buffer } = this.#recompiler.memory;
    this.#memory = new DataView(buffer);
    this.#registers = new Int32Array(buffer, REGISTERS, 32);
    new Uint8Array(buffer).set(image, WINDOW + CONST_START - WINDOW_START);
    const magic = new DataView(image.buffer, image.byteOffset);
    if (image.length < 8 || magic.getUint32(0, true) !== BOOT_MAGIC || magic.getUint32(4, true) !== BOOT_MAGIC) {
      throw new Error("This is not an image that the chip can start.");
    }

    this.start();
  }

  /// Turns the chip off and on again. The system timer starts at `uptimeMs`.
  start(uptimeMs = 0) {
    this.now = this.slept = this.#end = 0;
    this.#uptimeAtStart = uptimeMs * TICKS_PER_MS;
    this.#pc = BOOT_START;
    this.#isSleeping = false;
    this.#control = new Map([[CSR.mstatus, MACHINE]]);
    new Uint8Array(this.#memory.buffer, this.#place(RAM_START), RAM_SIZE).fill(0);
    this.#recompiler.forgetRam();

    this.strip = new Strip(this.#leds);
    this.#rmt = new Rmt((isHigh, ticks) => {
      if (this.#isConnected()) this.strip.signal(isHigh, ticks);
    });
    this.#devices = new Uint32Array(DEVICES_SIZE / 4);
    this.#devices[SYSCLK_CONF - DEVICES_START >> 2] = 1; // Half of the 40 MHz crystal.
    this.#devices[CPU_PER_CONF - DEVICES_START >> 2] = 1 << 2;
    this.#cycle = this.#cycleTicks();
  }

  get uptimeMs() {
    return (this.#uptimeAtStart + this.now) / TICKS_PER_MS;
  }

  /// Runs until then, or slightly longer because instructions are not interrupted.
  run(until) {
    while (this.now < until) {
      if (this.#rmt.next <= this.now) this.#rmt.advance(this.now);
      const line = this.#pendingLine();
      if (line) {
        this.#isSleeping = false;
        if (this.#control.get(CSR.mstatus) & MIE) this.#interrupt(line);
      }
      const end = Math.min(until, this.#rmt.next, this.now + LONGEST_RUN);
      if (this.#isSleeping) {
        this.slept += end - this.now;
        this.now = end;
        continue;
      }
      const [pc, budget] = this.#recompiler.dispatch(this.#pc, NEVER, this.#budgetUntil(end));
      this.now = this.#timeAt(budget);
      this.#pc = pc;
      if (pc & SYSTEM) this.#system(pc - SYSTEM);
    }
  }

  /// Runs until the LEDs show the next frame.
  runToFrame() {
    const { frames } = this.strip;
    while (this.strip.frames === frames) this.run(this.now + LONGEST_RUN);
  }

  #budgetUntil(end) {
    const cycles = Math.max(0, Math.ceil((end - this.now) / this.#cycle));
    this.#end = this.now + cycles * this.#cycle;
    return cycles;
  }

  #timeAt(budget) {
    return this.#end - budget * this.#cycle;
  }

  // Memory

  /// Where an address of the flash or the RAM is in the WebAssembly memory.
  #place(address) {
    if (address - RAM_START >>> 0 < RAM_SIZE) return WINDOW + address - WINDOW_START;
    if (address - CODE_RAM_START >>> 0 < RAM_SIZE) return WINDOW + address - CODE_RAM_START + RAM_START - WINDOW_START;
    if (address - CODE_START >>> 0 < CODE_SIZE) return WINDOW + address - CODE_START + CONST_START - WINDOW_START;
    return undefined;
  }

  #fetch(address) {
    const place = this.#place(address);
    return place === undefined ? 0 : this.#memory.getInt32(place, true); // 0 is an illegal instruction.
  }

  #load(address, kind, budget) {
    const place = this.#place(address);
    if (place === undefined) {
      if (address - DEVICES_START >>> 0 >= DEVICES_SIZE) {
        throw new Error(`The chip crashed: it read from ${hex(address)}, where nothing is.`);
      }
      this.now = this.#timeAt(budget);
      const word = this.#readDevice(address & ~3) >> 8 * (address & 3);
      return [word << 24 >> 24, word << 16 >> 16, word, , word & 0xff, word & 0xffff][kind];
    }
    switch (kind) {
      case 0: return this.#memory.getInt8(place);
      case 1: return this.#memory.getInt16(place, true);
      case 2: return this.#memory.getInt32(place, true);
      case 4: return this.#memory.getUint8(place);
      default: return this.#memory.getUint16(place, true);
    }
  }

  #store(address, value, size, budget) {
    if (address - DEVICES_START >>> 0 < DEVICES_SIZE && size === 4) {
      this.now = this.#timeAt(budget);
      this.#writeDevice(address, value >>> 0);
      // This can change when the next event is, or make an interrupt pending.
      if (this.#pendingLine()) return this.#budgetUntil(this.now);
      return this.#budgetUntil(Math.min(this.#end, this.#rmt.next));
    }
    if (address - CODE_RAM_START >>> 0 >= RAM_SIZE) {
      throw new Error(`The chip crashed: it wrote to ${hex(address)}, which is not possible.`);
    }
    const place = this.#place(address);
    if (size === 1) this.#memory.setInt8(place, value);
    else if (size === 2) this.#memory.setInt16(place, value, true);
    else this.#memory.setInt32(place, value, true);
    return budget;
  }

  // Devices

  #readDevice(address) {
    if (address - RMT >>> 0 < RMT_SIZE) return this.#rmt.read(address - RMT);
    return this.#devices[address - DEVICES_START >> 2];
  }

  #writeDevice(address, value) {
    if (address - RMT >>> 0 < RMT_SIZE) return this.#rmt.write(address - RMT, value, this.now);
    const device = (address) => address - DEVICES_START >> 2;
    this.#devices[device(address)] = value;
    switch (address) {
      case GPIO_ENABLE_W1TS: this.#devices[device(GPIO_ENABLE)] |= value; break;
      case GPIO_ENABLE_W1TC: this.#devices[device(GPIO_ENABLE)] &= ~value; break;
      case SYSTIMER_UNIT0_OP: {
        const ticks = Math.floor((this.#uptimeAtStart + this.now) / SYSTIMER_TICKS);
        this.#devices[device(SYSTIMER_UNIT0_VALUE_HI)] = ticks / 2 ** 32;
        this.#devices[device(SYSTIMER_UNIT0_VALUE_LO)] = ticks;
        this.#devices[device(address)] = SYSTIMER_VALUE_VALID;
        break;
      }
      case CPU_PER_CONF:
      case SYSCLK_CONF: this.#cycle = this.#cycleTicks(); break;
    }
  }

  #cycleTicks() {
    const sysclk = this.#readDevice(SYSCLK_CONF);
    const isPll = (sysclk >>> 10 & 3) === 1;
    if (isPll) return this.#readDevice(CPU_PER_CONF) & 3 ? 3 : 6;
    return 12 * ((sysclk & 0x3ff) + 1);
  }

  #isConnected() {
    const isOutput = this.#readDevice(GPIO_ENABLE) >>> LED_PIN & 1;
    return isOutput && (this.#readDevice(GPIO_FUNC_OUT_SEL_CFG + 4 * LED_PIN) & 0xff) === RMT_SIG_OUT0;
  }

  // Interrupts and system instructions

  /// The interrupt line of the CPU that is active, or 0.
  #pendingLine() {
    if (!this.#rmt.interrupt) return 0;
    const line = this.#readDevice(RMT_INTR_MAP) & 31;
    const isEnabled = this.#readDevice(CPU_INT_ENABLE) >>> line & 1;
    const priority = this.#readDevice(CPU_INT_PRI + 4 * line);
    return isEnabled && priority >= this.#readDevice(CPU_INT_THRESH) ? line : 0;
  }

  #interrupt(line) {
    const status = this.#control.get(CSR.mstatus);
    this.#control.set(CSR.mstatus, status & ~(MIE | MPIE) | (status & MIE ? MPIE : 0));
    this.#control.set(CSR.mepc, this.#pc);
    this.#control.set(CSR.mcause, 1 << 31 | line);
    this.#pc = (this.#control.get(CSR.mtvec) & ~0xff) + 4 * line;
  }

  #system(pc) {
    const { op, rd, rs1, imm, size } = decode(this.#fetch(pc));
    this.#pc = pc + size;
    switch (op) {
      case "wfi":
        this.#isSleeping = true;
        return;
      case "mret": {
        const status = this.#control.get(CSR.mstatus);
        this.#control.set(CSR.mstatus, status & ~MIE | MPIE | (status & MPIE ? MIE : 0));
        this.#pc = this.#control.get(CSR.mepc);
        return;
      }
      case "fence.i":
        this.#recompiler.forgetRam();
        return;
    }
    if (!op.startsWith("csrr")) throw new Error(`The chip crashed: ${op} instruction at ${hex(pc)}.`);
    const before = this.#control.get(imm) ?? 0;
    const value = op.endsWith("i") ? rs1 : this.#registers[rs1];
    if (op.startsWith("csrrw")) this.#control.set(imm, value);
    else if (op.startsWith("csrrs")) this.#control.set(imm, before | value);
    else this.#control.set(imm, before & ~value);
    if (rd) this.#registers[rd] = before;
  }
}
