use flickerbug::*;

const LOOP_MS: u32 = 4000;
const BRIGHTNESS: f32 = 0.5;
const HUE: f32 = 0.55;
const RUNNER_COLOR: Color = hex(0xffb060);
const RUNNER_COUNT: f32 = 5.0;
const RUNNER_SHARPNESS: f32 = 14.0;

fn main() {
    let mut leds = strips!(
        60,
        24,
        [
            Strip { leds: 150, path: &[[0.0, 23.0], [0.0, 8.0], [8.0, 0.0], [51.0, 0.0], [59.0, 8.0], [59.0, 23.0]] },
            Strip { leds: 60, path: &[[12.0, 18.0], [21.0, 9.0], [30.0, 18.0], [39.0, 9.0], [48.0, 18.0]] },
        ]
    );
    let led_count = leds.len() as f32;
    loop {
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;

        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            let index = i as f32;
            leds[i] = {
                // Layer: runners
                // They follow the wire, not the picture. Whole runners per loop, so the end meets the start.
                let behind = fract(progress * 2.0 - index * (floor(RUNNER_COUNT) / led_count));

                // The tail is pow(1.0 - behind, RUNNER_SHARPNESS), which is too slow to compute for each LED.
                // So compute its square root at 0, 1, 2 and 3 thirds of the visible part, once per frame: 1.0, near,
                // far and 0.0.
                // Then draw a cubic through these and square it. A tail that is almost straight fits better without the
                // root.
                // The pows only run once per frame if they come before the noise.
                let is_straight = RUNNER_SHARPNESS < 2.0;
                let exponent = if is_straight { RUNNER_SHARPNESS } else { RUNNER_SHARPNESS / 2.0 };
                let visible = min(1.0, 5.0 / RUNNER_SHARPNESS);
                let near = pow(1.0 - visible / 3.0, exponent);
                let far = pow(1.0 - visible / 1.5, exponent);
                let c = (near - far) / 2.0 - 1.0 / 6.0;
                let b = (far - 2.0 * near + 1.0) / 2.0 - 3.0 * c;
                let a = near - 1.0 - b - c;
                let thirds = 3.0 / visible;

                // Layer: glow
                // `swing` is sin(progress * 6.2832) as a polynomial. With that, and with an `abs` around a
                // value that is never negative anyway, the compiler can compute the part of the noise that depends on
                // time once per frame.
                let bend = progress * (1.0 - progress);
                let swing = (1.0 - 2.0 * progress) * bend * (6.2832 + bend * (18.117 + bend * 28.064));
                let wave = noise(x * 0.12, y * 0.12, abs(swing + 1.0));

                // hsv(hue + wave * 0.35, 1.0, light) by hand, in sixths of the colour wheel.
                // One channel is light, one is 0.0 and only one is in between.
                let light = BRIGHTNESS * wave;
                let start = HUE * 6.0;
                let turn = wave * 2.1;
                let glow = if turn < 4.0 - start {
                    if turn < 1.0 - start {
                        rgb(light, light * (turn + start), 0.0)
                    } else if turn < 2.0 - start {
                        rgb(light * ((2.0 - start) - turn), light, 0.0)
                    } else if turn < 3.0 - start {
                        rgb(0.0, light, light * (turn - (2.0 - start)))
                    } else {
                        rgb(0.0, light * ((4.0 - start) - turn), light)
                    }
                } else if turn < 6.0 - start {
                    if turn < 5.0 - start {
                        rgb(light * (turn - (4.0 - start)), 0.0, light)
                    } else {
                        rgb(light, 0.0, light * ((6.0 - start) - turn))
                    }
                } else {
                    if turn < 7.0 - start {
                        rgb(light, light * (turn - (6.0 - start)), 0.0)
                    } else if turn < 8.0 - start {
                        rgb(light * ((8.0 - start) - turn), light, 0.0)
                    } else {
                        rgb(0.0, light, light * (turn - (8.0 - start)))
                    }
                };

                if behind < visible {
                    let along = behind * thirds;
                    let root = 1.0 + along * (a + along * (b + along * c));
                    glow + RUNNER_COLOR * (if is_straight { root } else { root * root })
                } else {
                    glow
                }
            };
        }
        leds.show();
    }
}
