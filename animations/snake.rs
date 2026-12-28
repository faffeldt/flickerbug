use flickerbug::*;

const LOOP_MS: u32 = 10000;
const GRASS_COLOR: Color = hex(0x04200a);
const APPLE_COLOR: Color = hex(0xff1810);
const APPLE_SPACING: f32 = 45.0;
const SNAKE_FACE: Color = hex(0xffffa0);
const SNAKE_SKIN: Color = hex(0x60ff20);

fn main() {
    let mut leds = strips!(
        40,
        22,
        [Strip {
            leds: 334,
            path: &[
                [0.0, 0.0],
                [39.0, 0.0],
                [39.0, 3.0],
                [0.0, 3.0],
                [0.0, 6.0],
                [39.0, 6.0],
                [39.0, 9.0],
                [0.0, 9.0],
                [0.0, 12.0],
                [39.0, 12.0],
                [39.0, 15.0],
                [0.0, 15.0],
                [0.0, 18.0],
                [39.0, 18.0],
                [39.0, 21.0],
                [0.0, 21.0],
            ],
        },]
    );
    let led_count = leds.len() as f32;
    loop {
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;

        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            let index = i as f32;
            leds[i] = {
                // Layer: motion, the same for all LEDs
                let head = progress * (led_count + 80.0);
                let size = 12.0 + 60.0 * progress;
                // `sin(progress * 6.2832)` as a polynomial: the compiler would compute `sin` again for each LED.
                let phase = 0.5 - progress;
                let square = phase * phase;
                let wave = phase * (1.0 - 4.0 * square) * (6.2832 - square * (16.075 - 14.034 * square));
                // It is never negative. With `abs` the compiler knows, and does this part of `noise` once per frame.
                let gust = abs(wave * 2.0 + 2.0);

                let behind = head - index;
                if behind >= 0.0 && behind <= size {
                    // Layer: snake
                    // It grows on its way and leaves the wire before the loop ends.
                    if behind < 3.0 {
                        SNAKE_FACE
                    } else {
                        let stripe = if fract(index * (1.0 / 6.0)) < 0.5 { 1.0 } else { 0.45 };
                        SNAKE_SKIN * (stripe * (1.0 - behind * (0.7 / size)))
                    }
                } else {
                    // Layer: apples
                    // One apple per stretch of wire, gone once the head has been there.
                    let is_apple = behind < 0.0 && {
                        let stretch = floor(index * (1.0 / APPLE_SPACING));
                        let place = floor((stretch + 0.3 + 0.5 * random(stretch, 1.0, 1.0)) * APPLE_SPACING);
                        abs(index - place) < 1.5 && head < place
                    };
                    if is_apple {
                        APPLE_COLOR
                    } else {
                        // Layer: grass
                        let wind = noise(x * 0.2, y * 0.2, gust);
                        GRASS_COLOR * (0.4 + wind)
                    }
                }
            };
        }
        leds.show();
    }
}
