// Writes WebAssembly modules byte by byte.

export const I32 = 0x7f;

export const op = {
  unreachable: 0x00, block: 0x02, loop: 0x03, if: 0x04, else: 0x05, end: 0x0b, br: 0x0c, br_if: 0x0d, br_table: 0x0e,
  return: 0x0f, call: 0x10, call_indirect: 0x11, get: 0x20, set: 0x21, tee: 0x22,
  load: 0x28, load8_s: 0x2c, load8_u: 0x2d, load16_s: 0x2e, load16_u: 0x2f, store: 0x36, store8: 0x3a, store16: 0x3b,
  const: 0x41, eqz: 0x45, eq: 0x46, ne: 0x47, lt_s: 0x48, lt_u: 0x49, gt_s: 0x4a, le_s: 0x4c, ge_s: 0x4e, ge_u: 0x4f,
  add: 0x6a, sub: 0x6b, mul: 0x6c, div_s: 0x6d, div_u: 0x6e, rem_s: 0x6f, rem_u: 0x70, and: 0x71, or: 0x72, xor: 0x73,
  shl: 0x74, shr_s: 0x75, shr_u: 0x76, i64_mul: 0x7e, i64_shr_u: 0x88, wrap: 0xa7, extend_s: 0xac, extend_u: 0xad,
  i64_const: 0x42,
};

const NO_RESULT = 0x40;

export function unsigned(value) {
  const bytes = [];
  do {
    bytes.push(value & 0x7f | (value > 0x7f ? 0x80 : 0));
    value >>>= 7;
  } while (value);
  return bytes;
}

export function signed(value) {
  const bytes = [];
  while (value < -64 || value > 63) {
    bytes.push(value & 0x7f | 0x80);
    value >>= 7;
  }
  bytes.push(value & 0x7f);
  return bytes;
}

/// The body of one function. Remembers which labels are open, so jumps can name them.
export class Code {
  bytes = [];
  labels = [];

  emit(...bytes) {
    for (const byte of bytes) this.bytes.push(byte);
    return this;
  }

  const(value) { return this.emit(op.const, ...signed(value | 0)); }
  get(local) { return this.emit(op.get, ...unsigned(local)); }
  set(local) { return this.emit(op.set, ...unsigned(local)); }
  tee(local) { return this.emit(op.tee, ...unsigned(local)); }
  call(index) { return this.emit(op.call, ...unsigned(index)); }
  callIndirect(type) { return this.emit(op.call_indirect, ...unsigned(type), 0); }
  /// `kind` is one of the load and store instructions.
  memory(kind, offset) { return this.emit(kind, 0, ...unsigned(offset)); }

  /// Opens a `block`, `loop` or `if`.
  open(kind, label = null, result = NO_RESULT) {
    this.labels.push(label);
    return this.emit(kind, result);
  }

  close() {
    this.labels.pop();
    return this.emit(op.end);
  }

  depth(label) {
    const at = this.labels.lastIndexOf(label);
    if (at < 0) throw new Error(`no open label ${label}`);
    return this.labels.length - 1 - at;
  }

  jump(label) { return this.emit(op.br, ...unsigned(this.depth(label))); }
  jumpIf(label) { return this.emit(op.br_if, ...unsigned(this.depth(label))); }

  /// Jumps to the label at the index on the stack, or to the last one if there are not that many.
  jumpTable(labels) {
    const depths = labels.map((label) => unsigned(this.depth(label)));
    return this.emit(op.br_table, ...unsigned(labels.length - 1), ...depths.flat());
  }
}

const vector = (items) => [...unsigned(items.length), ...items.flat()];
const text = (value) => vector([...new TextEncoder().encode(value)]);

function append(target, source) {
  for (const byte of source) target.push(byte);
}

/// `types` are `[params, results]`, `imports` are functions `[module, name, type]` besides the shared memory and table,
/// `functions` are `{ type, locals, code, name }`, of which those with a name are exported.
export function assemble({ types, imports, functions, memoryPages }) {
  const module = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
  const section = (id, content) => append(module, [id, ...unsigned(content.length)]) ?? append(module, content);
  section(1, vector(types.map(([params, results]) => [0x60, ...vector(params), ...vector(results)])));
  section(2, vector([
    ...imports.map(([from, name, type]) => [...text(from), ...text(name), 0x00, ...unsigned(type)]),
    [...text("chip"), ...text("memory"), 0x02, 0x00, ...unsigned(memoryPages)],
    [...text("chip"), ...text("table"), 0x01, 0x70, 0x00, 0x00],
  ]));
  section(3, vector(functions.map(({ type }) => unsigned(type))));
  section(7, vector(functions.flatMap(({ name }, i) =>
    name ? [[...text(name), 0x00, ...unsigned(imports.length + i)]] : [])));
  const bodies = [...unsigned(functions.length)];
  for (const { locals, code } of functions) {
    const head = locals ? [1, ...unsigned(locals), I32] : [0];
    append(bodies, unsigned(head.length + code.bytes.length + 1));
    append(bodies, head);
    append(bodies, code.bytes);
    bodies.push(op.end);
  }
  section(10, bodies);
  return new Uint8Array(module);
}
