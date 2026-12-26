//! Turns an animation into LED colours.

use std::thread;

use rgb::RGB8;

use crate::{
    animation::{Animation, Ease, KeyValue, Param},
    formula::{self, Formula, Type, Value},
    runtime,
};

pub const FRAME_MS: u32 = 20;
const MAX_LEDS: usize = 4096;
const MAX_DURATION_MS: u32 = 60_000;

const VARIABLES: [(&str, Type); 7] = [
    ("x", Type::Number),
    ("y", Type::Number),
    ("width", Type::Number),
    ("height", Type::Number),
    ("t", Type::Number),
    ("progress", Type::Number),
    ("below", Type::Color),
];

const NAME_RULE: &str = "use a unique lowercase name that is not a built-in variable or function";

fn is_free_name(name: &str) -> bool {
    formula::is_plain_name(name) && !VARIABLES.iter().any(|(taken, _)| *taken == name)
}

pub struct Player {
    pub width: usize,
    pub height: usize,
    pub duration_ms: u32,
    layers: Vec<Layer>,
}

struct Layer {
    formula: Formula,
    tracks: Vec<Track>,
}

enum Track {
    Number(Vec<runtime::Key<f32>>),
    Color(Vec<runtime::Key<runtime::Color>>),
}

impl Player {
    /// Fails with a message for the author if the animation is not valid.
    pub fn new(animation: &Animation) -> Result<Self, String> {
        let &Animation {
            width,
            height,
            duration_ms,
            ..
        } = animation;
        if width == 0 || height == 0 || width.saturating_mul(height) > MAX_LEDS {
            return Err(format!("width * height must be between 1 and {MAX_LEDS}"));
        }
        if !(FRAME_MS..=MAX_DURATION_MS).contains(&duration_ms) {
            return Err(format!(
                "duration_ms must be between {FRAME_MS} and {MAX_DURATION_MS}"
            ));
        }

        let mut layers = Vec::new();
        for layer in &animation.layers {
            let in_layer = |error: String| format!("layer {:?}: {error}", layer.name);
            let mut variables = VARIABLES.to_vec();
            let mut tracks = Vec::new();
            for (name, param) in &layer.params {
                let track = Track::new(name, param).map_err(in_layer)?;
                variables.push((name, track.kind()));
                tracks.push(track);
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
                layers.push(Layer { formula, tracks });
            }
        }
        Ok(Self {
            width,
            height,
            duration_ms,
            layers,
        })
    }

    pub fn frame(&self, t_ms: u32) -> Vec<RGB8> {
        let t_ms = (t_ms % self.duration_ms) as f32;
        let mut layers: Vec<(&Formula, Vec<Value>)> = self
            .layers
            .iter()
            .map(|layer| {
                let mut variables = vec![
                    Value::Number(0.0),
                    Value::Number(0.0),
                    Value::Number(self.width as f32),
                    Value::Number(self.height as f32),
                    Value::Number(t_ms / 1000.0),
                    Value::Number(t_ms / self.duration_ms as f32),
                    Value::Color(runtime::rgb(0.0, 0.0, 0.0)),
                ];
                variables.extend(layer.tracks.iter().map(|track| track.at(t_ms)));
                (&layer.formula, variables)
            })
            .collect();
        let mut memory = Vec::new();

        (0..self.width * self.height)
            .map(|i| {
                let mut below = runtime::rgb(0.0, 0.0, 0.0);
                for (formula, variables) in &mut layers {
                    variables[0] = Value::Number((i % self.width) as f32);
                    variables[1] = Value::Number((i / self.width) as f32);
                    variables[6] = Value::Color(below);
                    below = formula.eval(variables, &mut memory);
                }
                below.to_rgb8()
            })
            .collect()
    }

    /// The whole loop as RGB bytes, one frame every `FRAME_MS`.
    pub fn loop_bytes(&self) -> Vec<u8> {
        let times: Vec<u32> = (0..self.duration_ms).step_by(FRAME_MS as usize).collect();
        let threads = thread::available_parallelism().map_or(1, usize::from);
        thread::scope(|scope| {
            let parts: Vec<_> = times
                .chunks(times.len().div_ceil(threads))
                .map(|times| {
                    scope.spawn(|| {
                        times
                            .iter()
                            .flat_map(|&t_ms| self.frame(t_ms))
                            .flat_map(|led| [led.r, led.g, led.b])
                            .collect::<Vec<u8>>()
                    })
                })
                .collect();
            parts
                .into_iter()
                .flat_map(|part| part.join().expect("drawing a valid animation cannot fail"))
                .collect()
        })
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

    fn kind(&self) -> Type {
        match self {
            Track::Number(_) => Type::Number,
            Track::Color(_) => Type::Color,
        }
    }

    fn at(&self, t_ms: f32) -> Value {
        match self {
            Track::Number(keys) => Value::Number(runtime::keyed(t_ms, keys)),
            Track::Color(keys) => Value::Color(runtime::keyed(t_ms, keys)),
        }
    }
}
