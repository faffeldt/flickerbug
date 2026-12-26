// Decodes the instructions of the ESP32-C3: RV32IMC with control registers.
// Compressed instructions come out as the full ones they stand for.

const field = (word, low, count) => word >>> low & (1 << count) - 1;
const signed = (value, size) => value << 32 - size >> 32 - size;

const LOADS = ["lb", "lh", "lw", , "lbu", "lhu"];
const STORES = ["sb", "sh", "sw"];
const BRANCHES = ["beq", "bne", , , "blt", "bge", "bltu", "bgeu"];
const IMMEDIATE = ["addi", "slli", "slti", "sltiu", "xori", "srli", "ori", "andi"];
const REGISTER = ["add", "sll", "slt", "sltu", "xor", "srl", "or", "and"];
const MULTIPLY = ["mul", "mulh", "mulhsu", "mulhu", "div", "divu", "rem", "remu"];
const CONTROL = [, "csrrw", "csrrs", "csrrc", , "csrrwi", "csrrsi", "csrrci"];

const ILLEGAL = { op: "illegal", rd: 0, rs1: 0, rs2: 0, imm: 0 };

/// `word` holds the 32 bits at the address, of which a compressed instruction only uses the lower half.
export function decode(word) {
  return (word & 3) === 3 ? { ...full(word), size: 4 } : { ...compressed(word & 0xffff), size: 2 };
}

function full(word) {
  const rd = field(word, 7, 5);
  const rs1 = field(word, 15, 5);
  const rs2 = field(word, 20, 5);
  const kind = field(word, 12, 3);
  const top = word >>> 25;
  const make = (op, imm = 0, into = rd) => op ? { op, rd: into, rs1, rs2, imm } : ILLEGAL;
  switch (word & 0x7f) {
    case 0x37: return make("lui", word & 0xfffff000);
    case 0x17: return make("auipc", word & 0xfffff000);
    case 0x6f: return make("jal", signed(
      field(word, 31, 1) << 20 | field(word, 12, 8) << 12 | field(word, 20, 1) << 11 | field(word, 21, 10) << 1, 21));
    case 0x67: return make(kind === 0 && "jalr", word >> 20);
    case 0x63: return make(BRANCHES[kind], signed(
      field(word, 31, 1) << 12 | field(word, 7, 1) << 11 | field(word, 25, 6) << 5 | field(word, 8, 4) << 1, 13), 0);
    case 0x03: return make(LOADS[kind], word >> 20);
    case 0x23: return make(STORES[kind], word >> 25 << 5 | rd, 0);
    case 0x13:
      if (kind === 1) return make(top === 0 && "slli", rs2);
      if (kind === 5) return make({ 0: "srli", 32: "srai" }[top], rs2);
      return make(IMMEDIATE[kind], word >> 20);
    case 0x33:
      if (top === 0) return make(REGISTER[kind]);
      if (top === 1) return make(MULTIPLY[kind]);
      return make(top === 32 && { 0: "sub", 5: "sra" }[kind]);
    case 0x0f: return make(kind === 1 ? "fence.i" : "fence");
    case 0x73:
      if (kind !== 0) return make(CONTROL[kind], word >>> 20);
      return make({ 0x000: "ecall", 0x001: "ebreak", 0x105: "wfi", 0x302: "mret" }[word >>> 20]);
    default: return ILLEGAL;
  }
}

function compressed(half) {
  const rd = field(half, 7, 5);
  const rs2 = field(half, 2, 5);
  const [high, low] = [8 + field(half, 7, 3), 8 + field(half, 2, 3)]; // The registers of the short forms.
  const small = signed(field(half, 12, 1) << 5 | rs2, 6);
  const word = field(half, 10, 3) << 3 | field(half, 6, 1) << 2 | field(half, 5, 1) << 6;
  const make = (op, rd, rs1, rs2, imm = 0) => ({ op, rd, rs1, rs2, imm });
  const jump = () => signed(
    field(half, 12, 1) << 11 | field(half, 11, 1) << 4 | field(half, 9, 2) << 8 | field(half, 8, 1) << 10 |
    field(half, 7, 1) << 6 | field(half, 6, 1) << 7 | field(half, 3, 3) << 1 | field(half, 2, 1) << 5, 12);
  const branch = () => signed(
    field(half, 12, 1) << 8 | field(half, 10, 2) << 3 | field(half, 5, 2) << 6 | field(half, 3, 2) << 1 |
    field(half, 2, 1) << 5, 9);

  switch ((half & 3) << 3 | half >>> 13) {
    case 0b00_000: {
      const imm = field(half, 11, 2) << 4 | field(half, 7, 4) << 6 | field(half, 6, 1) << 2 | field(half, 5, 1) << 3;
      return imm ? make("addi", low, 2, 0, imm) : ILLEGAL;
    }
    case 0b00_010: return make("lw", low, high, 0, word);
    case 0b00_110: return make("sw", 0, high, low, word);
    case 0b01_000: return make("addi", rd, rd, 0, small);
    case 0b01_001: return make("jal", 1, 0, 0, jump());
    case 0b01_010: return make("addi", rd, 0, 0, small);
    case 0b01_011: {
      if (rd !== 2) return small ? make("lui", rd, 0, 0, small << 12) : ILLEGAL;
      const imm = signed(
        field(half, 12, 1) << 9 | field(half, 6, 1) << 4 | field(half, 5, 1) << 6 | field(half, 3, 2) << 7 |
        field(half, 2, 1) << 5, 10);
      return imm ? make("addi", 2, 2, 0, imm) : ILLEGAL;
    }
    case 0b01_100: {
      const kind = field(half, 10, 2);
      if (kind === 2) return make("andi", high, high, 0, small);
      if (half >>> 12 & 1) return ILLEGAL;
      if (kind === 3) return make(["sub", "xor", "or", "and"][field(half, 5, 2)], high, high, low);
      return make(kind ? "srai" : "srli", high, high, 0, rs2);
    }
    case 0b01_101: return make("jal", 0, 0, 0, jump());
    case 0b01_110: return make("beq", 0, high, 0, branch());
    case 0b01_111: return make("bne", 0, high, 0, branch());
    case 0b10_000: return half >>> 12 & 1 ? ILLEGAL : make("slli", rd, rd, 0, rs2);
    case 0b10_010: {
      const imm = field(half, 12, 1) << 5 | field(half, 4, 3) << 2 | field(half, 2, 2) << 6;
      return rd ? make("lw", rd, 2, 0, imm) : ILLEGAL;
    }
    case 0b10_100: {
      const links = half >>> 12 & 1;
      if (rs2) return make("add", rd, links ? rd : 0, rs2);
      if (rd) return make("jalr", links, rd, 0);
      return links ? make("ebreak", 0, 0, 0) : ILLEGAL;
    }
    case 0b10_110: return make("sw", 0, 2, rs2, field(half, 9, 4) << 2 | field(half, 7, 2) << 6);
    default: return ILLEGAL;
  }
}
