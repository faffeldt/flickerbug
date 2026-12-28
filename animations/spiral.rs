use flickerbug::*;

const LOOP_MS: u32 = 6000;
const ARMS: f32 = 3.0;
const BRIGHTNESS: f32 = 0.6;
const HUE: f32 = 0.55;
const TWIST: f32 = 1.2;
const COMET_COLOR: Color = hex(0xffe0a0);
const COMET_TAIL: f32 = 50.0;

fn main() {
    let mut leds = strips!(
        41,
        41,
        [Strip {
            leds: 346,
            path: &[
                [22.0, 20.0],
                [22.08, 20.56],
                [21.99, 21.15],
                [21.73, 21.73],
                [21.3, 22.25],
                [20.71, 22.66],
                [20.0, 22.9],
                [19.21, 22.95],
                [18.4, 22.77],
                [17.63, 22.37],
                [16.97, 21.75],
                [16.47, 20.94],
                [16.2, 20.0],
                [16.18, 18.98],
                [16.45, 17.95],
                [16.99, 16.99],
                [17.8, 16.19],
                [18.82, 15.61],
                [20.0, 15.3],
                [21.26, 15.32],
                [22.5, 15.67],
                [23.64, 16.36],
                [24.59, 17.35],
                [25.26, 18.59],
                [25.6, 20.0],
                [25.55, 21.49],
                [25.11, 22.95],
                [24.28, 24.28],
                [23.1, 25.37],
                [21.64, 26.13],
                [20.0, 26.5],
                [18.28, 26.42],
                [16.6, 25.89],
                [15.09, 24.91],
                [13.85, 23.55],
                [13.0, 21.88],
                [12.6, 20.0],
                [12.71, 18.05],
                [13.33, 16.15],
                [14.45, 14.45],
                [16.0, 13.07],
                [17.89, 12.13],
                [20.0, 11.7],
                [22.19, 11.84],
                [24.3, 12.55],
                [26.19, 13.81],
                [27.71, 15.55],
                [28.74, 17.66],
                [29.2, 20.0],
                [29.03, 22.42],
                [28.23, 24.75],
                [26.82, 26.82],
                [24.9, 28.49],
                [22.58, 29.61],
                [20.0, 30.1],
                [17.35, 29.9],
                [14.8, 29.01],
                [12.54, 27.46],
                [10.73, 25.35],
                [9.52, 22.81],
                [9.0, 20.0],
                [9.23, 17.11],
                [10.21, 14.35],
                [11.9, 11.9],
                [14.2, 9.95],
                [16.96, 8.65],
                [20.0, 8.1],
                [23.12, 8.36],
                [26.1, 9.43],
                [28.73, 11.27],
                [30.83, 13.75],
                [32.22, 16.73],
                [32.8, 20.0],
                [32.51, 23.35],
                [31.34, 26.55],
                [29.37, 29.37],
                [26.7, 31.6],
                [23.51, 33.09],
                [20.0, 33.7],
                [16.42, 33.38],
                [13.0, 32.12],
                [9.99, 30.01],
                [7.62, 27.15],
                [6.04, 23.74],
                [5.4, 20.0],
                [5.75, 16.18],
                [7.1, 12.55],
                [9.36, 9.36],
                [12.4, 6.84],
                [16.03, 5.17],
                [20.0, 4.5],
                [24.05, 4.88],
                [27.9, 6.32],
                [31.28, 8.72],
                [33.94, 11.95],
                [35.7, 15.79],
                [36.4, 20.0],
                [35.99, 24.28],
                [34.46, 28.35],
                [31.91, 31.91],
                [28.5, 34.72],
                [24.44, 36.57],
                [20.0, 37.3],
                [15.48, 36.86],
                [11.2, 35.24],
                [7.45, 32.55],
                [4.5, 28.95],
                [2.57, 24.67],
                [1.8, 20.0],
                [2.28, 15.25],
                [3.98, 10.75],
                [6.81, 6.81],
                [10.6, 3.72],
                [15.1, 1.7],
                [20.0, 0.9],
                [24.98, 1.41],
                [29.7, 3.2],
                [33.82, 6.18],
                [37.06, 10.15],
                [39.17, 14.86],
                [40.0, 20.0],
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
                // Layer: galaxy
                // Arms by direction, so they only look connected in the arranged view.
                // Polynomials stand in for atan2 (in turns), hypot and cos, which are too slow to run for every LED.
                let right = x - 20.0;
                let down = y - 20.0;
                let steep = abs(down) > abs(right);
                let long = if steep { abs(down) } else { abs(right) };
                let short = if steep { abs(right) } else { abs(down) };
                let slope = if long > 0.0 { short / long } else { 0.0 };
                let bend = slope * slope;
                let eighth = slope * (0.158416 - bend * (0.045946 - bend * 0.012627));
                let quarter = if steep { 0.25 - eighth } else { eighth };
                let half = if right < 0.0 { 0.5 - quarter } else { quarter };
                let turn = if down < 0.0 { 0.0 - half } else { half };
                let away = long * (0.05 + bend * (0.0248863 - bend * (0.00543985 - bend * 0.0012692)));

                // The arm is brightest half way between two gaps.
                let from_gap = fract(turn * floor(ARMS) + away * TWIST - progress * 2.0) - 0.5;
                let square = from_gap * from_gap;
                let arm = square * (9.801767 - square * (30.766878 - square * 30.291641));
                let light = BRIGHTNESS * arm * arm;

                // Same as hsv(hue + away * 0.4, 1.0, light). Between two pure colours only one channel fades.
                let galaxy = if light > 0.002 {
                    let sector = fract(HUE + away * 0.4) * 6.0;
                    if sector < 3.0 {
                        if sector < 1.0 {
                            rgb(light, light * sector, 0.0)
                        } else if sector < 2.0 {
                            rgb(light * (2.0 - sector), light, 0.0)
                        } else {
                            rgb(0.0, light, light * (sector - 2.0))
                        }
                    } else if sector < 4.0 {
                        rgb(0.0, light * (4.0 - sector), light)
                    } else if sector < 5.0 {
                        rgb(light * (sector - 4.0), 0.0, light)
                    } else {
                        rgb(light, 0.0, light * (6.0 - sector))
                    }
                } else {
                    rgb(0.0, 0.0, 0.0)
                };

                // Layer: comet
                // Along the wire from the centre to the end, dark before the loop starts again.
                let behind = progress * (led_count + COMET_TAIL) - index;
                if behind >= 0.0 && behind < COMET_TAIL {
                    let glow = 1.0 - behind * (1.0 / COMET_TAIL);
                    galaxy + COMET_COLOR * (glow * glow)
                } else {
                    galaxy
                }
            };
        }
        leds.show();
    }
}
