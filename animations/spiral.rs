//! A galaxy with a comet on a strip that is laid as a spiral.
//!
//! Shows how to
//! - make patterns that turn around a centre,
//! - send something along a wire of any shape.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 6000;
const ARMS: f32 = 3.0;
const BRIGHTNESS: f32 = 0.6;
const HUE: f32 = 0.55;
/// How much the arms bend, in turns from the centre to the edge.
const TWIST: f32 = 1.2;
const COMET_COLOR: Color = hex(0xffe0a0);
const COMET_TAIL: f32 = 50.0;

fn main() {
    let mut leds = strips!(41, 41, [Strip { leds: 346, path: SPIRAL }]);
    let count = leds.len() as f32;
    loop {
        // Goes from 0 to 1 and starts again. Everything below depends only on this, so it always takes LOOP_MS,
        // however many frames the chip manages in that time.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        // It leaves the wire completely before the loop starts again.
        let comet = progress * (count + COMET_TAIL);

        for i in 0..leds.len() {
            // Layer: galaxy. It uses the direction and the distance from the centre instead of x and y.
            // Dividing by TAU turns the angle into turns, so one round is 1.
            let [x, y] = leds.position(i);
            let direction = atan2(y - 20.0, x - 20.0) / TAU;
            let distance = hypot(x - 20.0, y - 20.0) / 20.0;
            // A cosine around the centre makes ARMS bright and dark parts. Adding the distance bends them, and
            // subtracting time turns them. Two whole steps per loop bring them back to where they started.
            let arm = 0.5 + 0.5 * cos((direction * ARMS + distance * TWIST - progress * 2.0) * TAU);
            // The square makes the arms narrower and the gaps darker.
            leds[i] = hsv(HUE + distance * 0.4, 1.0, BRIGHTNESS * arm * arm);

            // Layer: comet. It uses the number of the LED, so it follows the wire from the centre to its end.
            // `+=` adds its light to the galaxy, `=` would cut it out.
            let behind = comet - i as f32;
            if behind >= 0.0 && behind < COMET_TAIL {
                let glow = 1.0 - behind / COMET_TAIL;
                leds[i] += COMET_COLOR * (glow * glow);
            }
        }
        leds.show();
    }
}

#[rustfmt::skip]
const SPIRAL: &[[f32; 2]] = &[
    [22.0, 20.0], [22.08, 20.56], [21.99, 21.15], [21.73, 21.73], [21.3, 22.25], [20.71, 22.66], [20.0, 22.9],
    [19.21, 22.95], [18.4, 22.77], [17.63, 22.37], [16.97, 21.75], [16.47, 20.94], [16.2, 20.0],
    [16.18, 18.98], [16.45, 17.95], [16.99, 16.99], [17.8, 16.19], [18.82, 15.61], [20.0, 15.3],
    [21.26, 15.32], [22.5, 15.67], [23.64, 16.36], [24.59, 17.35], [25.26, 18.59], [25.6, 20.0],
    [25.55, 21.49], [25.11, 22.95], [24.28, 24.28], [23.1, 25.37], [21.64, 26.13], [20.0, 26.5],
    [18.28, 26.42], [16.6, 25.89], [15.09, 24.91], [13.85, 23.55], [13.0, 21.88], [12.6, 20.0],
    [12.71, 18.05], [13.33, 16.15], [14.45, 14.45], [16.0, 13.07], [17.89, 12.13], [20.0, 11.7],
    [22.19, 11.84], [24.3, 12.55], [26.19, 13.81], [27.71, 15.55], [28.74, 17.66], [29.2, 20.0],
    [29.03, 22.42], [28.23, 24.75], [26.82, 26.82], [24.9, 28.49], [22.58, 29.61], [20.0, 30.1],
    [17.35, 29.9], [14.8, 29.01], [12.54, 27.46], [10.73, 25.35], [9.52, 22.81], [9.0, 20.0], [9.23, 17.11],
    [10.21, 14.35], [11.9, 11.9], [14.2, 9.95], [16.96, 8.65], [20.0, 8.1], [23.12, 8.36], [26.1, 9.43],
    [28.73, 11.27], [30.83, 13.75], [32.22, 16.73], [32.8, 20.0], [32.51, 23.35], [31.34, 26.55],
    [29.37, 29.37], [26.7, 31.6], [23.51, 33.09], [20.0, 33.7], [16.42, 33.38], [13.0, 32.12], [9.99, 30.01],
    [7.62, 27.15], [6.04, 23.74], [5.4, 20.0], [5.75, 16.18], [7.1, 12.55], [9.36, 9.36], [12.4, 6.84],
    [16.03, 5.17], [20.0, 4.5], [24.05, 4.88], [27.9, 6.32], [31.28, 8.72], [33.94, 11.95], [35.7, 15.79],
    [36.4, 20.0], [35.99, 24.28], [34.46, 28.35], [31.91, 31.91], [28.5, 34.72], [24.44, 36.57], [20.0, 37.3],
    [15.48, 36.86], [11.2, 35.24], [7.45, 32.55], [4.5, 28.95], [2.57, 24.67], [1.8, 20.0], [2.28, 15.25],
    [3.98, 10.75], [6.81, 6.81], [10.6, 3.72], [15.1, 1.7], [20.0, 0.9], [24.98, 1.41], [29.7, 3.2],
    [33.82, 6.18], [37.06, 10.15], [39.17, 14.86], [40.0, 20.0],
];
