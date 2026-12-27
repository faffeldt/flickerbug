// Splits formulas and exported Rust into coloured spans.

const KEYWORDS = new Set(
  "let if else true false use pub const static fn for in mod mut as return struct impl match while".split(" "),
);
const VARIABLES = new Set("x y width height index leds t progress".split(" "));
const TOKEN = /(?<comment>\/\/.*)|(?<number>\b\d\w*(?:\.\d\w*)?)|(?<word>[a-zA-Z_]\w*)(?=(?<call>\s*\()?)/g;

function kindOfWord(word, isCall, params) {
  if (KEYWORDS.has(word)) return "keyword";
  if (isCall) return "function";
  if (params.has(word)) return "param";
  return VARIABLES.has(word) ? "variable" : null;
}

/** Lists all parts of the code in order, `kind` is null for those without a colour. */
export function tokenize(code, params = new Set()) {
  const tokens = [];
  let end = 0;
  for (const { 0: text, index, groups } of code.matchAll(TOKEN)) {
    const kind = groups.comment ? "comment"
      : groups.number ? "number"
      : kindOfWord(text, groups.call !== undefined, params);
    if (!kind) continue;
    if (index > end) tokens.push({ kind: null, text: code.slice(end, index) });
    tokens.push({ kind, text });
    end = index + text.length;
  }
  if (end < code.length) tokens.push({ kind: null, text: code.slice(end) });
  return tokens;
}

export function highlight(code, params) {
  return tokenize(code, params).map(({ kind, text }) => {
    if (!kind) return text;
    const span = document.createElement("span");
    span.className = `code-${kind}`;
    span.textContent = text;
    return span;
  });
}
