//! A snake that crawls along a wire, eats apples and grows.
//!
//! Shows how to
//! - use a strip that is laid in rows,
//! - mix effects along the wire with effects across the picture,
//! - draw in layers.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 10000;
const GRASS_COLOR: Color = hex(0x04200a);
const APPLE_COLOR: Color = hex(0xff1810);
const APPLE_SPACING: i32 = 45;
const SNAKE_FACE: Color = hex(0xffffa0);
const SNAKE_SKIN: Color = hex(0x60ff20);

/// One wire that goes back and forth. Each point is a corner, the LEDs are spread evenly along the lines between them.
#[rustfmt::skip]
const MEADOW: Strip = Strip {
    leds: 334,
    path: &[
        [0.0, 0.0], [39.0, 0.0],
        [39.0, 3.0], [0.0, 3.0],
        [0.0, 6.0], [39.0, 6.0],
        [39.0, 9.0], [0.0, 9.0],
        [0.0, 12.0], [39.0, 12.0],
        [39.0, 15.0], [0.0, 15.0],
        [0.0, 18.0], [39.0, 18.0],
        [39.0, 21.0], [0.0, 21.0],
    ],
};

fn main() {
    let mut leds = strips!(40, 22, [MEADOW]);
    let count = leds.len() as i32;
    loop {
        // Goes from 0 to 1 and starts again. Everything below depends only on this, so it always takes LOOP_MS,
        // however many frames the chip manages in that time.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        // The snake grows on its way. 80 LEDs more than there are let it leave the wire before the loop ends, because
        // it is never longer than that.
        let head = (progress * (count + 80) as f32) as i32;
        let size = 12.0 + 60.0 * progress;

        // Layers are drawn from back to front, and each one covers the ones before.
        // Layer: grass in the wind. It uses the place of each LED in the picture, so the wind blows across all rows.
        let wind_time = 2.0 + 2.0 * sin(progress * TAU);
        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            leds[i] = GRASS_COLOR * (0.4 + noise(x * 0.2, y * 0.2, wind_time));
        }

        // Layer: apples, one somewhere in each stretch of wire until the snake eats it.
        // `random` always returns the same number for the same stretch, so they do not jump around.
        // Apples and the snake use the number of the LED instead of its place: they follow the wire.
        for stretch in 0..count / APPLE_SPACING {
            let place = 0.3 + 0.5 * random(stretch as f32, 1.0, 1.0);
            let apple = ((stretch as f32 + place) * APPLE_SPACING as f32) as i32;
            // Eaten as soon as the head gets there.
            if head < apple {
                for i in apple - 1..=apple + 1 {
                    leds[i as usize] = APPLE_COLOR;
                }
            }
        }

        // Layer: snake, from the head to the tail
        for behind in 0..=size as i32 {
            let i = head - behind;
            // Parts of the snake can be before the start or behind the end of the wire.
            if i < 0 || i >= count {
                continue;
            }
            // The stripes belong to the wire and not to the snake, so they stand still and it seems to slide over them.
            let stripe = if i % 6 < 3 { 1.0 } else { 0.45 };
            let fade = 1.0 - 0.7 * behind as f32 / size;
            leds[i as usize] = if behind < 3 { SNAKE_FACE } else { SNAKE_SKIN * (stripe * fade) };
        }
        leds.show();
    }
}
