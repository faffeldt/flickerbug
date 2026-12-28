//! Sparks that run along the outline of a snowflake, with rings of light behind them.
//!
//! Shows how to
//! - send many things with a tail along a wire,
//! - save time on the chip by skipping what nobody can see.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 8000;
const BRIGHT: Color = hex(0x40b0ff);
const DEEP: Color = hex(0x100840);
/// How many rings of light are visible at the same time.
const RINGS: f32 = 2.0;
const SPARKS: f32 = 6.0;
const SPARK_COLOR: Color = WHITE;
/// Higher values make shorter tails.
const SPARK_SHARPNESS: f32 = 12.0;

fn main() {
    let mut leds = strips!(55, 64, [Strip { leds: 384, path: SNOWFLAKE }]);
    let count = leds.len() as f32;
    loop {
        // Goes from 0 to 1 and starts again. Everything below depends only on this, so it always takes LOOP_MS,
        // however many frames the chip manages in that time.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;

        for i in 0..leds.len() {
            // Layer: ice. A cosine of the distance from the centre makes rings, and time moves them outwards.
            // Three whole rings per loop, so the end fits to the start.
            let [x, y] = leds.position(i);
            let distance = hypot(x - 27.0, y - 31.5) / 27.5;
            let wave = 0.5 + 0.5 * cos((distance * RINGS - progress * 3.0 - 0.25) * TAU);
            // The square makes the bright rings narrower.
            leds[i] = mix(DEEP, BRIGHT, wave * wave);

            // Layer: sparks along the outline. This is how far the LED is behind the closest spark, from 0 to 1.
            // `fract` drops the whole number, and that is what makes many sparks out of one.
            let behind = fract(progress - i as f32 * SPARKS / count);
            // `pow` turns the straight way from 1 to 0 into a bright head with a tail that fades out.
            // It is slow, so skip the part of the tail that is too dark to see.
            if behind < 0.4 {
                leds[i] += SPARK_COLOR * pow(1.0 - behind, SPARK_SHARPNESS);
            }
        }
        leds.show();
    }
}

#[rustfmt::skip]
const SNOWFLAKE: &[[f32; 2]] = &[
    [0.0, 15.59], [2.0, 15.59], [3.0, 13.86], [4.0, 15.59], [6.0, 15.59], [7.0, 13.86], [6.0, 12.12],
    [8.0, 12.12], [9.0, 10.39], [10.0, 12.12], [12.0, 12.12], [11.0, 13.86], [12.0, 15.59], [14.0, 15.59],
    [15.0, 13.86], [16.0, 15.59], [18.0, 15.59], [19.0, 13.86], [18.0, 12.12], [20.0, 12.12], [21.0, 10.39],
    [20.0, 8.66], [18.0, 8.66], [19.0, 6.93], [18.0, 5.2], [20.0, 5.2], [21.0, 3.46], [22.0, 5.2],
    [24.0, 5.2], [25.0, 3.46], [24.0, 1.73], [26.0, 1.73], [27.0, 0.0], [28.0, 1.73], [30.0, 1.73],
    [29.0, 3.46], [30.0, 5.2], [32.0, 5.2], [33.0, 3.46], [34.0, 5.2], [36.0, 5.2], [35.0, 6.93],
    [36.0, 8.66], [34.0, 8.66], [33.0, 10.39], [34.0, 12.12], [36.0, 12.12], [35.0, 13.86], [36.0, 15.59],
    [38.0, 15.59], [39.0, 13.86], [40.0, 15.59], [42.0, 15.59], [43.0, 13.86], [42.0, 12.12], [44.0, 12.12],
    [45.0, 10.39], [46.0, 12.12], [48.0, 12.12], [47.0, 13.86], [48.0, 15.59], [50.0, 15.59], [51.0, 13.86],
    [52.0, 15.59], [54.0, 15.59], [53.0, 17.32], [54.0, 19.05], [52.0, 19.05], [51.0, 20.78], [52.0, 22.52],
    [54.0, 22.52], [53.0, 24.25], [54.0, 25.98], [52.0, 25.98], [51.0, 27.71], [50.0, 25.98], [48.0, 25.98],
    [47.0, 27.71], [48.0, 29.44], [46.0, 29.44], [45.0, 31.18], [46.0, 32.91], [48.0, 32.91], [47.0, 34.64],
    [48.0, 36.37], [50.0, 36.37], [51.0, 34.64], [52.0, 36.37], [54.0, 36.37], [53.0, 38.11], [54.0, 39.84],
    [52.0, 39.84], [51.0, 41.57], [52.0, 43.3], [54.0, 43.3], [53.0, 45.03], [54.0, 46.77], [52.0, 46.77],
    [51.0, 48.5], [50.0, 46.77], [48.0, 46.77], [47.0, 48.5], [48.0, 50.23], [46.0, 50.23], [45.0, 51.96],
    [44.0, 50.23], [42.0, 50.23], [43.0, 48.5], [42.0, 46.77], [40.0, 46.77], [39.0, 48.5], [38.0, 46.77],
    [36.0, 46.77], [35.0, 48.5], [36.0, 50.23], [34.0, 50.23], [33.0, 51.96], [34.0, 53.69], [36.0, 53.69],
    [35.0, 55.43], [36.0, 57.16], [34.0, 57.16], [33.0, 58.89], [32.0, 57.16], [30.0, 57.16], [29.0, 58.89],
    [30.0, 60.62], [28.0, 60.62], [27.0, 62.35], [26.0, 60.62], [24.0, 60.62], [25.0, 58.89], [24.0, 57.16],
    [22.0, 57.16], [21.0, 58.89], [20.0, 57.16], [18.0, 57.16], [19.0, 55.43], [18.0, 53.69], [20.0, 53.69],
    [21.0, 51.96], [20.0, 50.23], [18.0, 50.23], [19.0, 48.5], [18.0, 46.77], [16.0, 46.77], [15.0, 48.5],
    [14.0, 46.77], [12.0, 46.77], [11.0, 48.5], [12.0, 50.23], [10.0, 50.23], [9.0, 51.96], [8.0, 50.23],
    [6.0, 50.23], [7.0, 48.5], [6.0, 46.77], [4.0, 46.77], [3.0, 48.5], [2.0, 46.77], [0.0, 46.77],
    [1.0, 45.03], [0.0, 43.3], [2.0, 43.3], [3.0, 41.57], [2.0, 39.84], [0.0, 39.84], [1.0, 38.11],
    [0.0, 36.37], [2.0, 36.37], [3.0, 34.64], [4.0, 36.37], [6.0, 36.37], [7.0, 34.64], [6.0, 32.91],
    [8.0, 32.91], [9.0, 31.18], [8.0, 29.44], [6.0, 29.44], [7.0, 27.71], [6.0, 25.98], [4.0, 25.98],
    [3.0, 27.71], [2.0, 25.98], [0.0, 25.98], [1.0, 24.25], [0.0, 22.52], [2.0, 22.52], [3.0, 20.78],
    [2.0, 19.05], [0.0, 19.05], [1.0, 17.32], [0.5, 16.45],
];
