#![no_std]

pub mod crosshair;

pub use rgb::RGB8;

/// A pixel buffer addressed by logical x/y, with (0, 0) at the top left.
///
/// Pixels are stored row by row. Physical wiring order is the firmware's concern.
pub struct Frame<'a> {
    width: usize,
    height: usize,
    leds: &'a mut [RGB8],
}

impl<'a> Frame<'a> {
    pub fn new(width: usize, height: usize, leds: &'a mut [RGB8]) -> Self {
        assert_eq!(
            leds.len(),
            width * height,
            "buffer must hold width * height LEDs"
        );
        Self {
            width,
            height,
            leds,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn set(&mut self, x: usize, y: usize, color: RGB8) {
        assert!(
            x < self.width && y < self.height,
            "({x}, {y}) is outside the frame"
        );
        self.leds[y * self.width + x] = color;
    }
}
