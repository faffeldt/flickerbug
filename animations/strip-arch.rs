//! An arch and a zigzag made of two strips, with lights that run through both.
//!
//! Shows how to
//! - describe your own arrangement of strips,
//! - combine an effect across the picture with one along the wire.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 4000;
const BRIGHTNESS: f32 = 0.5;
const HUE: f32 = 0.55;
const RUNNER_COLOR: Color = hex(0xffb060);
const RUNNER_COUNT: f32 = 5.0;
/// Higher values make shorter tails.
const RUNNER_SHARPNESS: f32 = 14.0;

/// Each point is a corner, the LEDs are spread evenly along the lines between them.
const ARCH: Strip =
    Strip { leds: 150, path: &[[0.0, 23.0], [0.0, 8.0], [8.0, 0.0], [51.0, 0.0], [59.0, 8.0], [59.0, 23.0]] };
const ZIGZAG: Strip = Strip { leds: 60, path: &[[12.0, 18.0], [21.0, 9.0], [30.0, 18.0], [39.0, 9.0], [48.0, 18.0]] };

fn main() {
    // Both strips are on one data line, so the LEDs of the second one go on counting after the first one.
    let mut leds = strips!(60, 24, [ARCH, ZIGZAG]);
    let count = leds.len() as f32;
    loop {
        // Goes from 0 to 1 and starts again. Everything below depends only on this, so it always takes LOOP_MS,
        // however many frames the chip manages in that time.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        // Noise never repeats, but a sine goes forth and back. So the clouds end the way they started.
        let glow_time = 1.0 + sin(progress * TAU);

        for i in 0..leds.len() {
            // Layer: glow. It uses the place of each LED, so a cloud spreads over both strips.
            // The same noise sets hue and brightness, and each brightness gets its own colour.
            let [x, y] = leds.position(i);
            let cloud = noise(x * 0.12, y * 0.12, glow_time);
            leds[i] = hsv(HUE + cloud * 0.35, 1.0, BRIGHTNESS * cloud);

            // Layer: runners. They use the number of the LED, so they follow the wire.
            // This is how far the LED is behind the closest runner, from 0 to 1. `fract` drops the whole number, and
            // that is what makes many runners out of one.
            let behind = fract(progress * 2.0 - i as f32 * RUNNER_COUNT / count);
            // `pow` turns the straight way from 1 to 0 into a bright head with a tail that fades out.
            leds[i] += RUNNER_COLOR * pow(1.0 - behind, RUNNER_SHARPNESS);
        }
        leds.show();
    }
}
