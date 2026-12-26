//! Layer formulas: a strict subset of Rust, so the export can contain them verbatim.
//!
//! Everything accepted here must also compile as Rust. When in doubt, reject it.

use std::collections::BTreeMap;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{BinOp, Block, Expr, Lit, Pat, Stmt, UnOp, parse::Parser, spanned::Spanned};

use crate::runtime::{self, Color};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Type {
    Number,
    Bool,
    Color,
}

#[derive(Clone, Copy, Debug)]
pub enum Value {
    Number(f32),
    Bool(bool),
    Color(Color),
}

pub struct Function {
    name: &'static str,
    args: &'static [Type],
    returns: Type,
    call: fn(&[Value]) -> Value,
    pub help: &'static str,
}

macro_rules! functions {
    ($($name:ident($($arg:ident: $type:ident),*) -> $returns:ident, $help:literal;)*) => {
        &[$(Function {
            name: stringify!($name),
            args: &[$(Type::$type),*],
            returns: Type::$returns,
            call: |args| {
                let [$(Value::$type($arg)),*] = *args else {
                    unreachable!("arguments are type checked");
                };
                Value::$returns(runtime::$name($($arg),*))
            },
            help: concat!(
                stringify!($name),
                "(",
                $(stringify!($arg), ": ", stringify!($type), ", ",)*
                ") -> ",
                stringify!($returns),
                ": ",
                $help
            ),
        }),*]
    };
}

pub const FUNCTIONS: &[Function] = functions! {
    sin(angle: Number) -> Number, "sine, in radians";
    cos(angle: Number) -> Number, "cosine, in radians";
    atan2(y: Number, x: Number) -> Number, "angle of a direction, in radians";
    sqrt(value: Number) -> Number, "square root";
    hypot(x: Number, y: Number) -> Number, "length of a vector, use it for distances";
    pow(base: Number, exponent: Number) -> Number, "power";
    exp(value: Number) -> Number, "e to the given power";
    abs(value: Number) -> Number, "absolute value";
    floor(value: Number) -> Number, "round down";
    fract(value: Number) -> Number, "value minus its floor, wraps into 0..1";
    min(a: Number, b: Number) -> Number, "smaller of the two";
    max(a: Number, b: Number) -> Number, "larger of the two";
    clamp(value: Number, low: Number, high: Number) -> Number, "limit to a range";
    lerp(from: Number, to: Number, amount: Number) -> Number, "linear interpolation, amount 0..1";
    smoothstep(from: Number, to: Number, value: Number) -> Number, "0 at from, 1 at to, soft in between";
    random(x: Number, y: Number, z: Number) -> Number, "0..1, unrelated for each input, same input gives same result";
    noise(x: Number, y: Number, z: Number) -> Number, "0..1, changes smoothly about once per unit";
    rgb(r: Number, g: Number, b: Number) -> Color, "each 0..1";
    hsv(hue: Number, saturation: Number, value: Number) -> Color, "each 0..1, hue wraps around";
    mix(from: Color, to: Color, amount: Number) -> Color, "blend two colours, amount 0..1";
};

pub struct Formula {
    code: Node,
    slots: usize,
    bitmaps: Vec<Vec<String>>,
}

enum Node {
    Const(Value),
    Slot(usize),
    Negate(Box<Node>),
    Not(Box<Node>),
    Binary(Operator, Box<(Node, Node)>),
    If(Box<(Node, Node, Node)>),
    Call(&'static Function, Vec<Node>),
    Bitmap(usize, Box<(Node, Node)>),
    Block(Vec<(usize, Node)>, Box<Node>),
}

impl Formula {
    /// `variables` are the names the formula can use. `eval` takes their values in the same order.
    /// `bitmaps` are callable like functions.
    pub fn compile(
        source: &str,
        variables: &[(&str, Type)],
        bitmaps: &BTreeMap<String, String>,
    ) -> Result<Self, String> {
        let tokens: TokenStream = source.parse().map_err(|error: proc_macro2::LexError| {
            at(error.span(), "unreadable code, check brackets and quotes")
        })?;
        reject_attributes(tokens.clone())?;
        let statements = Block::parse_within
            .parse2(tokens)
            .map_err(|error| at(error.span(), error))?;
        let mut compiler = Compiler {
            scope: variables
                .iter()
                .enumerate()
                .map(|(slot, (name, kind))| (name.to_string(), slot, *kind))
                .collect(),
            slots: variables.len(),
            bitmaps: bitmaps.keys().map(String::as_str).collect(),
        };
        let (code, kind) = compiler.block(&statements, Span::call_site())?;
        if kind != Type::Color {
            return Err(format!(
                "a formula must end with a Color, this one ends with a {kind:?}"
            ));
        }
        Ok(Self {
            code,
            slots: compiler.slots,
            bitmaps: bitmaps
                .values()
                .map(|rows| rows.lines().map(str::to_string).collect())
                .collect(),
        })
    }

    pub fn eval(&self, variables: &[Value], memory: &mut Vec<Value>) -> Color {
        memory.clear();
        memory.extend_from_slice(variables);
        memory.resize(self.slots, Value::Bool(false));
        match self.code.eval(memory, &self.bitmaps) {
            Value::Color(color) => color,
            _ => unreachable!("the result is type checked"),
        }
    }
}

pub fn is_plain_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && syn::parse_str::<syn::Ident>(name).is_ok()
        && !FUNCTIONS.iter().any(|function| function.name == name)
}

fn at(span: Span, message: impl std::fmt::Display) -> String {
    format!("line {}: {message}", span.start().line)
}

fn reject_attributes(tokens: TokenStream) -> Result<(), String> {
    for token in tokens {
        match token {
            TokenTree::Punct(punct) if punct.as_char() == '#' => {
                return Err(at(
                    punct.span(),
                    "attributes and doc comments are not supported",
                ));
            }
            TokenTree::Group(group) => reject_attributes(group.stream())?,
            _ => {}
        }
    }
    Ok(())
}

struct Compiler<'a> {
    scope: Vec<(String, usize, Type)>,
    slots: usize,
    bitmaps: Vec<&'a str>,
}

type Typed = (Node, Type);

impl Compiler<'_> {
    fn block(&mut self, statements: &[Stmt], span: Span) -> Result<Typed, String> {
        let outer = self.scope.len();
        let mut lets = Vec::new();
        let Some((last, rest)) = statements.split_last() else {
            return Err(at(span, "this block needs a value"));
        };
        for statement in rest {
            lets.push(self.binding(statement)?);
        }
        let Stmt::Expr(result, None) = last else {
            return Err(at(
                last.span(),
                "the last line must be a value without a semicolon",
            ));
        };
        let (result, kind) = self.expr(result)?;
        self.scope.truncate(outer);
        Ok((Node::Block(lets, Box::new(result)), kind))
    }

    fn binding(&mut self, statement: &Stmt) -> Result<(usize, Node), String> {
        let unsupported = || {
            at(
                statement.span(),
                "only `let name = value;` can come before the final value",
            )
        };
        let Stmt::Local(local) = statement else {
            return Err(unsupported());
        };
        let (Pat::Ident(pattern), Some(init)) = (&local.pat, &local.init) else {
            return Err(unsupported());
        };
        if pattern.by_ref.is_some()
            || pattern.mutability.is_some()
            || pattern.subpat.is_some()
            || init.diverge.is_some()
        {
            return Err(unsupported());
        }
        let name = pattern.ident.to_string();
        if !is_plain_name(&name) || self.bitmaps.contains(&name.as_str()) {
            return Err(at(
                pattern.span(),
                format!(
                    "`{name}` is not usable as a name, use lowercase letters and no function or bitmap names"
                ),
            ));
        }
        let (value, kind) = self.expr(&init.expr)?;
        let slot = self.slots;
        self.slots += 1;
        self.scope.push((name, slot, kind));
        Ok((slot, value))
    }

    fn expr(&mut self, expr: &Expr) -> Result<Typed, String> {
        let error = |message: String| Err(at(expr.span(), message));
        match expr {
            Expr::Paren(paren) => self.expr(&paren.expr),
            Expr::Block(block) if block.label.is_none() => {
                self.block(&block.block.stmts, expr.span())
            }
            Expr::Lit(literal) => match &literal.lit {
                Lit::Float(float) if matches!(float.suffix(), "" | "f32") => {
                    match float.base10_parse::<f32>() {
                        Ok(value) if value.is_finite() => {
                            Ok((Node::Const(Value::Number(value)), Type::Number))
                        }
                        _ => error("this number is too large".into()),
                    }
                }
                Lit::Int(int) => error(format!(
                    "numbers need a decimal point, write {}.0",
                    int.base10_digits()
                )),
                Lit::Bool(value) => Ok((Node::Const(Value::Bool(value.value)), Type::Bool)),
                _ => error("this kind of value is not supported".into()),
            },
            Expr::Path(path) => {
                let Some(name) = path.path.get_ident().map(ToString::to_string) else {
                    return error("only plain names are supported".into());
                };
                match self.scope.iter().rev().find(|(known, ..)| *known == name) {
                    Some((_, slot, kind)) => Ok((Node::Slot(*slot), *kind)),
                    None => error(format!("unknown name `{name}`")),
                }
            }
            Expr::Unary(unary) => {
                let (value, kind) = self.expr(&unary.expr)?;
                match (&unary.op, kind) {
                    (UnOp::Neg(_), Type::Number) => Ok((Node::Negate(Box::new(value)), kind)),
                    (UnOp::Not(_), Type::Bool) => Ok((Node::Not(Box::new(value)), kind)),
                    _ => error(format!("this operator does not work on a {kind:?}")),
                }
            }
            Expr::Binary(binary) => {
                let (left, left_type) = self.expr(&binary.left)?;
                let (right, right_type) = self.expr(&binary.right)?;
                match operator(&binary.op, left_type, right_type) {
                    Some((kind, op)) => Ok((Node::Binary(op, Box::new((left, right))), kind)),
                    None => error(format!(
                        "this operator does not work on a {left_type:?} and a {right_type:?}"
                    )),
                }
            }
            Expr::If(branch) => {
                let (condition, kind) = self.expr(&branch.cond)?;
                if kind != Type::Bool {
                    return error(format!("an if condition must be a Bool, not a {kind:?}"));
                }
                let Some((_, otherwise)) = &branch.else_branch else {
                    return error("an if needs an else".into());
                };
                let (then, then_type) = self.block(&branch.then_branch.stmts, expr.span())?;
                let (otherwise, else_type) = self.expr(otherwise)?;
                if then_type != else_type {
                    return error(format!(
                        "both branches must have the same type, not {then_type:?} and {else_type:?}"
                    ));
                }
                Ok((Node::If(Box::new((condition, then, otherwise))), then_type))
            }
            Expr::Call(call) => {
                let name = match &*call.func {
                    Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
                    _ => None,
                };
                let mut args = Vec::new();
                let mut types = Vec::new();
                for arg in &call.args {
                    let (arg, kind) = self.expr(arg)?;
                    args.push(arg);
                    types.push(kind);
                }
                if let Some(bitmap) = self
                    .bitmaps
                    .iter()
                    .position(|bitmap| Some(*bitmap) == name.as_deref())
                {
                    if types != [Type::Number, Type::Number] {
                        return error("wrong arguments, a bitmap takes x and y".into());
                    }
                    let [x, y] = args.try_into().ok().expect("two arguments");
                    return Ok((Node::Bitmap(bitmap, Box::new((x, y))), Type::Number));
                }
                let Some(function) = FUNCTIONS
                    .iter()
                    .find(|function| Some(function.name) == name.as_deref())
                else {
                    return error(match name {
                        Some(name) => format!("unknown function `{name}`"),
                        None => "only plain function names can be called".into(),
                    });
                };
                if types != function.args {
                    return error(format!("wrong arguments, expected {}", function.help));
                }
                Ok((Node::Call(function, args), function.returns))
            }
            _ => error("this syntax is not supported in formulas".into()),
        }
    }
}

type Operator = fn(Value, Value) -> Value;

fn operator(op: &BinOp, left: Type, right: Type) -> Option<(Type, Operator)> {
    macro_rules! operator {
        ($left:ident, $right:ident -> $returns:ident, $compute:expr) => {
            Some((Type::$returns, |left, right| match (left, right) {
                (Value::$left(left), Value::$right(right)) => {
                    Value::$returns($compute(left, right))
                }
                _ => unreachable!("operands are type checked"),
            }))
        };
    }
    use Type::{Bool, Color, Number};
    match (op, left, right) {
        (BinOp::Add(_), Number, Number) => operator!(Number, Number -> Number, |a, b| a + b),
        (BinOp::Sub(_), Number, Number) => operator!(Number, Number -> Number, |a, b| a - b),
        (BinOp::Mul(_), Number, Number) => operator!(Number, Number -> Number, |a, b| a * b),
        (BinOp::Div(_), Number, Number) => operator!(Number, Number -> Number, |a, b| a / b),
        (BinOp::Rem(_), Number, Number) => operator!(Number, Number -> Number, |a, b| a % b),
        (BinOp::Add(_), Color, Color) => operator!(Color, Color -> Color, |a, b| a + b),
        (BinOp::Sub(_), Color, Color) => operator!(Color, Color -> Color, |a, b| a - b),
        (BinOp::Mul(_), Color, Number) => operator!(Color, Number -> Color, |a, b| a * b),
        (BinOp::Mul(_), Number, Color) => operator!(Number, Color -> Color, |a, b| a * b),
        (BinOp::Lt(_), Number, Number) => operator!(Number, Number -> Bool, |a, b| a < b),
        (BinOp::Le(_), Number, Number) => operator!(Number, Number -> Bool, |a, b| a <= b),
        (BinOp::Gt(_), Number, Number) => operator!(Number, Number -> Bool, |a, b| a > b),
        (BinOp::Ge(_), Number, Number) => operator!(Number, Number -> Bool, |a, b| a >= b),
        (BinOp::Eq(_), Number, Number) => operator!(Number, Number -> Bool, |a, b| a == b),
        (BinOp::Ne(_), Number, Number) => operator!(Number, Number -> Bool, |a, b| a != b),
        (BinOp::And(_), Bool, Bool) => operator!(Bool, Bool -> Bool, |a, b| a && b),
        (BinOp::Or(_), Bool, Bool) => operator!(Bool, Bool -> Bool, |a, b| a || b),
        _ => None,
    }
}

impl Node {
    fn eval(&self, memory: &mut Vec<Value>, bitmaps: &[Vec<String>]) -> Value {
        match self {
            Node::Const(value) => *value,
            Node::Slot(slot) => memory[*slot],
            Node::Negate(value) => match value.eval(memory, bitmaps) {
                Value::Number(value) => Value::Number(-value),
                _ => unreachable!("operands are type checked"),
            },
            Node::Not(value) => Value::Bool(!value.eval_bool(memory, bitmaps)),
            Node::Binary(op, operands) => {
                let left = operands.0.eval(memory, bitmaps);
                let right = operands.1.eval(memory, bitmaps);
                op(left, right)
            }
            Node::If(parts) => {
                let (condition, then, otherwise) = &**parts;
                if condition.eval_bool(memory, bitmaps) {
                    then.eval(memory, bitmaps)
                } else {
                    otherwise.eval(memory, bitmaps)
                }
            }
            Node::Call(function, args) => {
                let mut values = [Value::Bool(false); 3];
                for (value, arg) in values.iter_mut().zip(args) {
                    *value = arg.eval(memory, bitmaps);
                }
                (function.call)(&values[..args.len()])
            }
            Node::Bitmap(bitmap, position) => {
                let x = position.0.eval(memory, bitmaps);
                let y = position.1.eval(memory, bitmaps);
                match (x, y) {
                    (Value::Number(x), Value::Number(y)) => {
                        Value::Number(runtime::bitmap(&bitmaps[*bitmap], x, y))
                    }
                    _ => unreachable!("arguments are type checked"),
                }
            }
            Node::Block(lets, result) => {
                for (slot, value) in lets {
                    memory[*slot] = value.eval(memory, bitmaps);
                }
                result.eval(memory, bitmaps)
            }
        }
    }

    fn eval_bool(&self, memory: &mut Vec<Value>, bitmaps: &[Vec<String>]) -> bool {
        matches!(self.eval(memory, bitmaps), Value::Bool(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red(source: &str) -> Result<f32, String> {
        let bitmaps = BTreeMap::from([("dots".to_string(), "#.\n..#".to_string())]);
        let formula = Formula::compile(source, &[("x", Type::Number)], &bitmaps)?;
        Ok(formula.eval(&[Value::Number(3.0)], &mut Vec::new()).r)
    }

    #[test]
    fn follows_rust_scoping_and_precedence() {
        assert_eq!(red("rgb(1.0 + x * 2.0, 0.0, 0.0)"), Ok(7.0));
        assert_eq!(
            red("let x = x + 1.0; let y = { let x = 10.0; x }; rgb(x + y, 0.0, 0.0)"),
            Ok(14.0)
        );
        assert_eq!(
            red("if x > 2.0 && !(x == 4.0) { rgb(1.0, 0.0, 0.0) } else { rgb(2.0, 0.0, 0.0) }"),
            Ok(1.0)
        );
    }

    #[test]
    fn bitmaps_are_dark_outside_their_rows() {
        for (position, expected) in [
            ("0.9, 0.0", 1.0),
            ("1.0, 0.0", 0.0),
            ("2.0, 0.0", 0.0),
            ("2.0, 1.0", 1.0),
            ("-0.1, 0.0", 0.0),
            ("0.0, 9.0", 0.0),
        ] {
            assert_eq!(
                red(&format!("rgb(dots({position}), 0.0, 0.0)")),
                Ok(expected),
                "{position}"
            );
        }
    }

    #[test]
    fn rejects_code_that_rust_would_not_compile() {
        for source in [
            "rgb(1, 0.0, 0.0)",
            "rgb(1.0f64, 0.0, 0.0)",
            "rgb(1e99, 0.0, 0.0)",
            "rgb(missing, 0.0, 0.0)",
            "rgb(0.0, 0.0)",
            "let sin = 1.0; rgb(sin(x), 0.0, 0.0)",
            "let a = { let inner = 1.0; inner }; rgb(inner, 0.0, 0.0)",
            "if x { rgb(0.0, 0.0, 0.0) } else { rgb(0.0, 0.0, 0.0) }",
            "x",
            "let dots = 1.0; rgb(dots(x, x), 0.0, 0.0)",
            "rgb(dots, 0.0, 0.0)",
            "rgb(dots(x), 0.0, 0.0)",
            "rgb(x, x, x);",
            "",
        ] {
            assert!(red(source).is_err(), "{source}");
        }
    }

    #[test]
    fn rejects_code_that_would_do_more_than_compute_a_colour() {
        for source in [
            "std::process::exit(1)",
            "panic!()",
            "loop {}",
            "unsafe { rgb(x, x, x) }",
            "#[cfg(any())] let a = 1.0; rgb(x, x, x)",
            "rgb(x, x, x) } fn other() {",
        ] {
            assert!(red(source).is_err(), "{source}");
        }
    }

    #[test]
    fn errors_name_the_line() {
        assert_eq!(
            red("let a = 1.0;\nrgb(a, b, a)"),
            Err("line 2: unknown name `b`".into())
        );
    }
}
