//! Turns an animation into a shader, so the browser can draw it on the GPU without asking the server for frames.

use std::fmt::Write;

use crate::{
    formula::{Formula, Node, Type},
    player::{Player, VARIABLES},
};

pub struct Shader {
    /// A WebGL 2 fragment shader that draws one LED per pixel, `ROW` LEDs per line.
    pub source: String,
    /// The rows of all bitmaps in one long string, filled up to the same width per bitmap.
    pub bitmaps: String,
}

pub fn shader(player: &Player) -> Shader {
    let mut uniforms = String::new();
    let mut layers = String::new();
    let mut bitmaps = String::new();
    for (i, layer) in player.layers.iter().enumerate() {
        let mut inputs: Vec<(String, Type)> = VARIABLES
            .iter()
            .map(|(name, kind)| (name.to_string(), *kind))
            .collect();
        for (name, track) in &layer.params {
            // GLSL reserves names with a double underscore. The editor builds the same name.
            let name = format!("layer{i}_{}", name.replace('_', "U"));
            writeln!(uniforms, "uniform {} {name};", type_name(track.kind())).unwrap();
            inputs.push((name, track.kind()));
        }
        let (statements, color) = Writer::write(&layer.formula, inputs, &mut bitmaps);
        write!(layers, "    {{\n{statements}    below = {color};\n    }}\n").unwrap();
    }
    let source = format!(
        "\
#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
precision highp usampler2D;
const int ROW = 4096;
uniform float width, height, leds, t, progress;
uniform bool arranged;
uniform sampler2D positions;
uniform usampler2D bitmaps;
{uniforms}out vec4 led;
{runtime}
void main() {{
    int i = int(gl_FragCoord.x) + int(gl_FragCoord.y) * ROW;
    vec2 position = arranged
        ? texelFetch(positions, ivec2(i % ROW, i / ROW), 0).xy
        : vec2(i % int(width), i / int(width));
    float x = position.x;
    float y = position.y;
    float index = float(i);
    vec3 below = vec3(0.0);
{layers}    led = vec4(clamp(below, 0.0, 1.0), 1.0);
}}
",
        runtime = include_str!("runtime.glsl"),
    );
    Shader { source, bitmaps }
}

fn type_name(kind: Type) -> &'static str {
    match kind {
        Type::Number => "float",
        Type::Bool => "bool",
        Type::Color => "vec3",
    }
}

struct Writer {
    /// The GLSL name and type of each slot.
    slots: Vec<(String, Type)>,
    bitmaps: Vec<String>,
    branches: usize,
}

impl Writer {
    fn write(
        formula: &Formula,
        inputs: Vec<(String, Type)>,
        pixels: &mut String,
    ) -> (String, String) {
        let bitmaps = formula
            .bitmaps
            .iter()
            .map(|rows| {
                let width = rows.iter().map(String::len).max().unwrap_or(0);
                let area = format!("ivec3({}, {width}, {})", pixels.len(), rows.len());
                for row in rows {
                    write!(pixels, "{row:.<width$}").unwrap();
                }
                area
            })
            .collect();
        let mut writer = Self {
            slots: inputs,
            bitmaps,
            branches: 0,
        };
        let mut statements = String::new();
        let (color, _) = writer.node(&formula.code, &mut statements);
        (statements, color)
    }

    /// Returns an expression and its type. What has to run before it goes to `out`.
    fn node(&mut self, node: &Node, out: &mut String) -> (String, Type) {
        match node {
            Node::Number(value) => (format!("{value:?}"), Type::Number),
            Node::Bool(value) => (value.to_string(), Type::Bool),
            Node::Slot(slot) => self.slots[*slot].clone(),
            Node::Negate(value) => (format!("(-{})", self.node(value, out).0), Type::Number),
            Node::Not(value) => (format!("(!{})", self.node(value, out).0), Type::Bool),
            Node::Binary(op, operands) => {
                let (left, _) = self.node(&operands.0, out);
                let (right, _) = self.node(&operands.1, out);
                let code = match op.symbol {
                    "/" => format!("f_divide({left}, {right})"),
                    "%" => format!("f_remainder({left}, {right})"),
                    symbol => format!("({left} {symbol} {right})"),
                };
                (code, op.returns)
            }
            Node::If(parts) => {
                let (condition, then, otherwise) = &**parts;
                let (condition, _) = self.node(condition, out);
                let name = format!("branch{}", self.branches);
                self.branches += 1;
                let (mut then_out, mut otherwise_out) = (String::new(), String::new());
                let (then, kind) = self.node(then, &mut then_out);
                let (otherwise, _) = self.node(otherwise, &mut otherwise_out);
                write!(
                    out,
                    "    {} {name};\n    if ({condition}) {{\n{then_out}    {name} = {then};\n    }} else {{\n\
                     {otherwise_out}    {name} = {otherwise};\n    }}\n",
                    type_name(kind)
                )
                .unwrap();
                (name, kind)
            }
            Node::Call(function, args) => {
                let args: Vec<String> = args.iter().map(|arg| self.node(arg, out).0).collect();
                let code = format!("f_{}({})", function.name, args.join(", "));
                (code, function.returns)
            }
            Node::Bitmap(bitmap, position) => {
                let (x, _) = self.node(&position.0, out);
                let (y, _) = self.node(&position.1, out);
                let area = &self.bitmaps[*bitmap];
                (format!("f_bitmap({area}, {x}, {y})"), Type::Number)
            }
            Node::Block(lets, result) => {
                for (slot, value) in lets {
                    let (value, kind) = self.node(value, out);
                    let name = format!("slot{slot}");
                    writeln!(out, "    {} {name} = {value};", type_name(kind)).unwrap();
                    if self.slots.len() <= *slot {
                        self.slots.resize(*slot + 1, (String::new(), Type::Bool));
                    }
                    self.slots[*slot] = (name, kind);
                }
                self.node(result, out)
            }
        }
    }
}
