//! Where the LEDs are, in the order of the data line.

use serde::{Deserialize, Serialize};

/// The size to draw an LED at, small enough that dense strips still show single LEDs.
const DOT: f32 = 0.75;

/// As the animation tells it when it starts.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Layout {
    pub width: usize,
    pub height: usize,
    pub leds: usize,
    /// Only for strips. Without them the LEDs are a full panel, row by row from the top left.
    pub positions: Option<Vec<[f32; 2]>>,
    /// The smallest distance between two LEDs of a strip.
    pub spacing: f32,
    pub target_fps: Option<u32>,
}

impl Layout {
    pub fn position(&self, led: usize) -> [f32; 2] {
        match &self.positions {
            Some(positions) => positions[led],
            None => [(led % self.width) as f32, (led / self.width) as f32],
        }
    }

    pub fn dot(&self) -> f32 {
        DOT * self.spacing
    }
}
