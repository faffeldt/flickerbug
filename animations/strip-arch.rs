use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 4000;
const BRIGHTNESS: f32 = 0.5;
const HUE: f32 = 0.55;
const RUNNER_COLOR: Color = hex(0xffb060);
const RUNNER_COUNT: f32 = 5.0;
const RUNNER_SHARPNESS: f32 = 14.0;

const ARCH: Strip =
    Strip { leds: 150, path: &[[0.0, 23.0], [0.0, 8.0], [8.0, 0.0], [51.0, 0.0], [59.0, 8.0], [59.0, 23.0]] };
const ZIGZAG: Strip = Strip { leds: 60, path: &[[12.0, 18.0], [21.0, 9.0], [30.0, 18.0], [39.0, 9.0], [48.0, 18.0]] };

fn main() {
    let mut leds = strips!(60, 24, [ARCH, ZIGZAG]);
    let count = leds.len() as f32;
    loop {
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        let glow_time = 1.0 + sin(progress * TAU);

        for i in 0..leds.len() {
            // Layer: glow, clouds across the whole picture
            let [x, y] = leds.position(i);
            let cloud = noise(x * 0.12, y * 0.12, glow_time);
            leds[i] = hsv(HUE + cloud * 0.35, 1.0, BRIGHTNESS * cloud);

            // Layer: runners with a tail, along the wire
            let behind = fract(progress * 2.0 - i as f32 * RUNNER_COUNT / count);
            leds[i] += RUNNER_COLOR * pow(1.0 - behind, RUNNER_SHARPNESS);
        }
        leds.show();
    }
}
