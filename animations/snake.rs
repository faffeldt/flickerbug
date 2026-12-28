use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 10000;
const GRASS_COLOR: Color = hex(0x04200a);
const APPLE_COLOR: Color = hex(0xff1810);
const APPLE_SPACING: i32 = 45;
const SNAKE_FACE: Color = hex(0xffffa0);
const SNAKE_SKIN: Color = hex(0x60ff20);

/// One wire that goes back and forth.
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
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        // The snake grows on its way and leaves the wire before the loop ends.
        let head = (progress * (count + 80) as f32) as i32;
        let size = 12.0 + 60.0 * progress;

        // Layer: grass in the wind
        let wind_time = 2.0 + 2.0 * sin(progress * TAU);
        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            leds[i] = GRASS_COLOR * (0.4 + noise(x * 0.2, y * 0.2, wind_time));
        }

        // Layer: apples, one somewhere in each stretch of wire until the snake eats it
        for stretch in 0..count / APPLE_SPACING {
            let place = 0.3 + 0.5 * random(stretch as f32, 1.0, 1.0);
            let apple = ((stretch as f32 + place) * APPLE_SPACING as f32) as i32;
            if head < apple {
                for i in apple - 1..=apple + 1 {
                    leds[i as usize] = APPLE_COLOR;
                }
            }
        }

        // Layer: snake, from the head to the tail
        for behind in 0..=size as i32 {
            let i = head - behind;
            if i < 0 || i >= count {
                continue;
            }
            let stripe = if i % 6 < 3 { 1.0 } else { 0.45 };
            let fade = 1.0 - 0.7 * behind as f32 / size;
            leds[i as usize] = if behind < 3 { SNAKE_FACE } else { SNAKE_SKIN * (stripe * fade) };
        }
        leds.show();
    }
}
