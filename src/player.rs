//! Turns an animation into LED colours.

use std::array::from_fn;

use rgb::RGB8;

use crate::{
    animation::{Animation, Ease, KeyValue, Param},
    formula::{self, Formula, LANES, Type, Value},
    layout::Layout,
    runtime,
};

pub const FRAME_MS: u32 = 20;
const MAX_DURATION_MS: u32 = 60_000;

/// The first four differ per LED.
pub const VARIABLES: [(&str, Type); 9] = [
    ("x", Type::Number),
    ("y", Type::Number),
    ("index", Type::Number),
    ("below", Type::Color),
    ("width", Type::Number),
    ("height", Type::Number),
    ("leds", Type::Number),
    ("t", Type::Number),
    ("progress", Type::Number),
];

const NAME_RULE: &str = "use a unique lowercase name that is not a built-in variable or function";

fn is_free_name(name: &str) -> bool {
    formula::is_plain_name(name) && !VARIABLES.iter().any(|(taken, _)| *taken == name)
}

pub struct Player {
    pub layout: Layout,
    pub duration_ms: u32,
    /// Without the hidden ones.
    pub layers: Vec<Layer>,
}

pub struct Layer {
    pub formula: Formula,
    pub params: Vec<(String, Track)>,
}

pub enum Track {
    Number(Vec<runtime::Key<f32>>),
    Color(Vec<runtime::Key<runtime::Color>>),
}

impl Player {
    /// Fails with a message for the author if the animation is not valid.
    pub fn new(animation: &Animation) -> Result<Self, String> {
        let layout = Layout::new(animation)?;
        let duration_ms = animation.duration_ms;
        if !(FRAME_MS..=MAX_DURATION_MS).contains(&duration_ms) {
            return Err(format!(
                "duration_ms must be between {FRAME_MS} and {MAX_DURATION_MS}"
            ));
        }

        let mut layers = Vec::new();
        for layer in &animation.layers {
            let in_layer = |error: String| format!("layer {:?}: {error}", layer.name);
            let mut variables = VARIABLES.to_vec();
            let mut params = Vec::new();
            for (name, param) in &layer.params {
                let track = Track::new(name, param).map_err(in_layer)?;
                variables.push((name, track.kind()));
                params.push((name.clone(), track));
            }
            for (name, rows) in &layer.bitmaps {
                if !is_free_name(name) || layer.params.contains_key(name) {
                    return Err(in_layer(format!("bitmap {name:?}: {NAME_RULE}")));
                }
                if rows.contains(|pixel| !matches!(pixel, '#' | '.' | '\n')) {
                    return Err(in_layer(format!(
                        "bitmap {name:?}: only use # and . in rows"
                    )));
                }
            }
            let formula =
                Formula::compile(&layer.code, &variables, &layer.bitmaps).map_err(in_layer)?;
            if !layer.hidden {
                layers.push(Layer { formula, params });
            }
        }
        Ok(Self {
            layout,
            duration_ms,
            layers,
        })
    }

    pub fn frame(&self, t_ms: u32) -> Vec<RGB8> {
        let t_ms = (t_ms % self.duration_ms) as f32;
        let number = |value: f32| Value::Number([value; LANES]);
        let black = [runtime::rgb(0.0, 0.0, 0.0); LANES];
        let mut layers: Vec<(&Formula, Vec<Value>)> = self
            .layers
            .iter()
            .map(|layer| {
                let mut variables = vec![
                    number(0.0),
                    number(0.0),
                    number(0.0),
                    Value::Color(black),
                    number(self.layout.width as f32),
                    number(self.layout.height as f32),
                    number(self.layout.leds as f32),
                    number(t_ms / 1000.0),
                    number(t_ms / self.duration_ms as f32),
                ];
                variables.extend(layer.params.iter().map(|(_, track)| track.at(t_ms)));
                (&layer.formula, layer.formula.memory(variables))
            })
            .collect();

        let mut leds = vec![RGB8::default(); self.layout.leds];
        for (chunk, leds) in leds.chunks_mut(LANES).enumerate() {
            // The last chunk repeats its last LED to fill all lanes.
            let index: [usize; LANES] = from_fn(|lane| chunk * LANES + lane.min(leds.len() - 1));
            let position = index.map(|led| self.layout.position(led));
            let mut below = black;
            for (formula, memory) in &mut layers {
                memory[0] = Value::Number(position.map(|[x, _]| x));
                memory[1] = Value::Number(position.map(|[_, y]| y));
                memory[2] = Value::Number(index.map(|led| led as f32));
                memory[3] = Value::Color(below);
                below = formula.eval(memory);
            }
            for (led, color) in leds.iter_mut().zip(below) {
                *led = color.to_rgb8();
            }
        }
        leds
    }
}

impl Track {
    fn new(name: &str, param: &Param) -> Result<Self, String> {
        let error = |message: &str| Err(format!("param {name:?}: {message}"));
        if !is_free_name(name) {
            return error(NAME_RULE);
        }
        if [param.min, param.max]
            .iter()
            .flatten()
            .any(|limit| !limit.is_finite())
        {
            return error("min and max must be finite numbers");
        }
        if !param.keys.is_sorted_by(|a, b| a.at_ms < b.at_ms) {
            return error("keys must be sorted by at_ms without duplicates");
        }

        let mut numbers = Vec::new();
        let mut colors = Vec::new();
        for key in &param.keys {
            let at_ms = key.at_ms as f32;
            let ease = match key.ease {
                Ease::Linear => runtime::Ease::Linear,
                Ease::Smooth => runtime::Ease::Smooth,
                Ease::Hold => runtime::Ease::Hold,
            };
            match key.value {
                KeyValue::Number(value) if !value.is_finite() => {
                    return error("values must be finite numbers");
                }
                KeyValue::Number(value) => numbers.push(runtime::Key { at_ms, value, ease }),
                KeyValue::Color(color) => colors.push(runtime::Key {
                    at_ms,
                    value: color.to_color(),
                    ease,
                }),
            }
        }
        match (numbers.is_empty(), colors.is_empty()) {
            (false, true) => Ok(Track::Number(numbers)),
            (true, false) => Ok(Track::Color(colors)),
            (true, true) => error("needs at least one key"),
            (false, false) => error("keys must be all numbers or all colours"),
        }
    }

    pub fn kind(&self) -> Type {
        match self {
            Track::Number(_) => Type::Number,
            Track::Color(_) => Type::Color,
        }
    }

    fn at(&self, t_ms: f32) -> Value {
        match self {
            Track::Number(keys) => Value::Number([runtime::keyed(t_ms, keys); LANES]),
            Track::Color(keys) => Value::Color([runtime::keyed(t_ms, keys); LANES]),
        }
    }
}
