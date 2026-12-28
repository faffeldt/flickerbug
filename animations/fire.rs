use flickerbug::*;

const LOOP_MS: u32 = 4000;
const CORE: Color = hex(0xffe080);
const FLAME: Color = hex(0xff3800);
const HEIGHT_SCALE: f32 = 1.5;
const SPEED: f32 = 3.0;

fn main() {
    let mut leds = panel!(16, 16);
    let height = leds.height as f32;
    loop {
        let ms = millis() % LOOP_MS;
        let t = ms as f32 / 1000.0;
        let progress = ms as f32 / LOOP_MS as f32;

        for row in 0..leds.height {
            for column in 0..leds.width {
                let x = column as f32;
                let y = row as f32;
                let color = {
                    // This is written for the chip: the same picture as two calls of `noise`, but with less work per
                    // LED.
                    // Two copies of the noise, 4 seconds apart, fade into each other, so the loop has no jump.
                    // `main` is the stronger one. Where it already decides the colour, the other one is skipped.
                    let late = progress > 0.5;
                    let main_age = if late { 4.0 } else { 0.0 };
                    let other_age = 4.0 - main_age;
                    let main_weight = 0.9 * if late { progress } else { 1.0 - progress };
                    let other_weight = 0.9 - main_weight;

                    // Each copy blends random values at the 8 corners around the LED: left and right, top and bottom,
                    // from and to.
                    let second = floor(t);
                    let passed = smoothstep(0.0, 1.0, t - second);
                    let main_to = main_weight * passed;
                    let main_from = main_weight - main_to;
                    let other_to = other_weight * passed;
                    let other_from = other_weight - other_to;
                    let left = floor(x * 0.4);
                    let right = left + 1.0;
                    let across = x * 0.4 - left;
                    let blend_across = across * across * (3.0 - (across + across));

                    // Layer: heat from below, with the main noise
                    let gain = HEIGHT_SCALE / height;
                    let main = y * gain + (gain - 0.9) + {
                        let row = y * 0.35 + (t - main_age) * SPEED;
                        let top = floor(row);
                        let bottom = top + 1.0;
                        let down = row - top;
                        let blend_down = down * down * (3.0 - (down + down));
                        let from = second - main_age;
                        let to = from + 1.0;
                        let left_side = lerp(
                            random(left, top, from) * main_from + random(left, top, to) * main_to,
                            random(left, bottom, from) * main_from + random(left, bottom, to) * main_to,
                            blend_down,
                        );
                        // Every fifth column lies exactly on the corners and needs no right side.
                        if across > 0.0 {
                            let right_side = lerp(
                                random(right, top, from) * main_from + random(right, top, to) * main_to,
                                random(right, bottom, from) * main_from + random(right, bottom, to) * main_to,
                                blend_down,
                            );
                            lerp(left_side, right_side, blend_across)
                        } else {
                            left_side
                        }
                    };

                    if main >= 1.0 {
                        CORE
                    } else if main <= -other_weight {
                        rgb(0.0, 0.0, 0.0)
                    } else {
                        // Layer: the other noise
                        let heat = main + {
                            let row = y * 0.35 + (t - other_age) * SPEED;
                            let top = floor(row);
                            let bottom = top + 1.0;
                            let down = row - top;
                            let blend_down = down * down * (3.0 - (down + down));
                            let from = second - other_age;
                            let to = from + 1.0;
                            let left_side = lerp(
                                random(left, top, from) * other_from + random(left, top, to) * other_to,
                                random(left, bottom, from) * other_from + random(left, bottom, to) * other_to,
                                blend_down,
                            );
                            if across > 0.0 {
                                let right_side = lerp(
                                    random(right, top, from) * other_from + random(right, top, to) * other_to,
                                    random(right, bottom, from) * other_from + random(right, bottom, to) * other_to,
                                    blend_down,
                                );
                                lerp(left_side, right_side, blend_across)
                            } else {
                                left_side
                            }
                        };

                        // Layer: colour of the heat
                        if heat >= 1.0 {
                            CORE
                        } else if heat > 0.6 {
                            mix(FLAME, CORE, heat * (1.0 / 0.4) - 1.5)
                        } else if heat > 0.0 {
                            FLAME * (heat * (1.0 / 0.6))
                        } else {
                            rgb(0.0, 0.0, 0.0)
                        }
                    }
                };
                leds.set(column, row, color);
            }
        }
        leds.show();
    }
}
