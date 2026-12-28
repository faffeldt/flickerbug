//! Draws LEDs into an RGB picture.

use rgb::RGB8;

use crate::layout::Layout;

/// LEDs with fewer pixels than this are squares without a gap, circles would only look like noise.
const MIN_CIRCLE_PITCH: f32 = 3.0;

pub struct Image {
    pub width: usize,
    pub height: usize,
    /// Three bytes per pixel.
    pub pixels: Vec<u8>,
}

impl Image {
    pub fn new(width: usize, height: usize, background: RGB8) -> Self {
        let RGB8 { r, g, b } = background;
        Self {
            width,
            height,
            pixels: [r, g, b].repeat(width * height),
        }
    }

    pub fn rectangle(&mut self, left: usize, top: usize, width: usize, height: usize, color: RGB8) {
        for y in top..(top + height).min(self.height) {
            for x in left..(left + width).min(self.width) {
                let at = (y * self.width + x) * 3;
                self.pixels[at..at + 3].copy_from_slice(&[color.r, color.g, color.b]);
            }
        }
    }

    /// `pitch` is the number of pixels per unit of the layout.
    /// Where LEDs share a pixel, the brightest one wins.
    pub fn leds(&mut self, left: usize, top: usize, pitch: f32, layout: &Layout, leds: &[RGB8]) {
        let stamp = Stamp::new(pitch, layout.dot());
        for (i, led) in leds.iter().enumerate() {
            let [x, y] = layout.position(i).map(|at| {
                (((at + 0.5) * pitch - stamp.size as f32 / 2.0).round()).max(0.0) as usize
            });
            for (row, coverage) in stamp.coverage.chunks(stamp.size).enumerate() {
                let y = top + y + row;
                let start = (y * self.width + left + x) * 3;
                let Some(pixels) = self.pixels.get_mut(start..start + stamp.size * 3) else {
                    continue;
                };
                for (pixel, &coverage) in pixels.as_chunks_mut::<3>().0.iter_mut().zip(coverage) {
                    for (channel, value) in pixel.iter_mut().zip([led.r, led.g, led.b]) {
                        *channel = (*channel).max((value as u16 * coverage / 255) as u8);
                    }
                }
            }
        }
    }
}

struct Stamp {
    size: usize,
    /// 0 to 255 per pixel.
    coverage: Vec<u16>,
}

impl Stamp {
    fn new(pitch: f32, dot: f32) -> Self {
        if pitch < MIN_CIRCLE_PITCH {
            let size = pitch.ceil() as usize;
            return Self {
                size,
                coverage: vec![255; size * size],
            };
        }
        let diameter = (pitch * dot).max(1.0);
        let size = diameter.ceil() as usize;
        let from_center = |pixel: usize| pixel as f32 + 0.5 - size as f32 / 2.0;
        let coverage = (0..size * size)
            .map(|i| {
                let distance = from_center(i % size).hypot(from_center(i / size));
                ((diameter / 2.0 - distance + 0.5).clamp(0.0, 1.0) * 255.0) as u16
            })
            .collect();
        Self { size, coverage }
    }
}
