//! Turns an animation into LED colours.

use std::array::from_fn;

use rgb::RGB8;

use crate::{
    animation::{Animation, Ease, KeyValue, Param},
    formula::{self, Formula, LANES, Type, Value, Values},
    layout::Layout,
    runtime,
};

pub const FRAME_MS: u32 = 20;
const MAX_DURATION_MS: u32 = 60_000;
const MAX_TARGET_FPS: u32 = 1000;

/// The side of the square of LEDs that is computed at once.
const BLOCK: usize = LANES.isqrt();

/// The first three differ per LED.
pub const VARIABLES: [(&str, Type); 8] = [
    ("x", Type::Number),
    ("y", Type::Number),
    ("index", Type::Number),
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
    pub formula: Formula,
    pub params: Vec<(String, Track)>,
    /// LEDs that are computed together are close to each other, so they rarely need both branches of an `if`.
    order: Vec<usize>,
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
        if animation
            .target_fps
            .is_some_and(|fps| !(1..=MAX_TARGET_FPS).contains(&fps))
        {
            return Err(format!("target_fps must be between 1 and {MAX_TARGET_FPS}"));
        }

        let mut variables = VARIABLES.to_vec();
        let mut params = Vec::new();
        for (name, param) in &animation.params {
            let track = Track::new(name, param)?;
            variables.push((name, track.kind()));
            params.push((name.clone(), track));
        }
        for (name, rows) in &animation.bitmaps {
            if !is_free_name(name) || animation.params.contains_key(name) {
                return Err(format!("bitmap {name:?}: {NAME_RULE}"));
            }
            if rows.contains(|pixel| !matches!(pixel, '#' | '.' | '\n')) {
                return Err(format!("bitmap {name:?}: only use # and . in rows"));
            }
        }
        let formula = Formula::compile(&animation.code, &variables, &animation.bitmaps)
            .map_err(|error| format!("code: {error}"))?;
        Ok(Self {
            order: order(&layout),
            layout,
            duration_ms,
            formula,
            params,
        })
    }

    pub fn frame(&self, t_ms: u32) -> Vec<RGB8> {
        let t_ms = (t_ms % self.duration_ms) as f32;
        let number = |value: f32| Value::Number(Values::Same(value));
        let mut variables = vec![
            number(0.0),
            number(0.0),
            number(0.0),
            number(self.layout.width as f32),
            number(self.layout.height as f32),
            number(self.layout.leds as f32),
            number(t_ms / 1000.0),
            number(t_ms / self.duration_ms as f32),
        ];
        variables.extend(self.params.iter().map(|(_, track)| track.at(t_ms)));
        let mut memory = self.formula.memory(variables);

        let mut leds = vec![RGB8::default(); self.layout.leds];
        for chunk in self.order.chunks(LANES) {
            // The last chunk repeats its last LED to fill all lanes.
            let index: [usize; LANES] = from_fn(|lane| chunk[lane.min(chunk.len() - 1)]);
            let position = index.map(|led| self.layout.position(led));
            memory[0] = Value::Number(Values::each(|lane| position[lane][0]));
            memory[1] = Value::Number(Values::each(|lane| position[lane][1]));
            memory[2] = Value::Number(Values::each(|lane| index[lane] as f32));
            for (&led, color) in chunk.iter().zip(&*self.formula.eval(&mut memory).lanes()) {
                leds[led] = color.to_rgb8();
            }
        }
        leds
    }
}

fn order(layout: &Layout) -> Vec<usize> {
    let mut order: Vec<usize> = (0..layout.leds).collect();
    if layout.positions.is_none() {
        order.sort_by_key(|led| (led / layout.width / BLOCK, led % layout.width / BLOCK));
    }
    order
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
            Track::Number(keys) => Value::Number(Values::Same(runtime::keyed(t_ms, keys))),
            Track::Color(keys) => Value::Color(Values::Same(runtime::keyed(t_ms, keys))),
        }
    }
}
