use flickerbug::*;

const LOOP_MS: u32 = 14000;
const CHAOS: f32 = 0.5;
const PLASMA_BRIGHTNESS: f32 = 0.9;
const VORTEX_BRIGHTNESS: f32 = 0.9;
const VORTEX_SIZE: f32 = 16.0;
const SHOCK_BRIGHTNESS: f32 = 1.4;
const SHOCK_COLOR: Color = hex(0xffc0e0);
const UNICORNS: f32 = 4.0;
const HERD: f32 = 2.0;
const GALLOPS: f32 = 28.0;
const NYANS: f32 = 6.0;
const CATS: f32 = 3.0;
const WAVES: f32 = 28.0;
const WHITE_FUR: Color = hex(0xf0f0ff);
const GOLD_FUR: Color = hex(0xff9800);
const TEXT_SPEED: f32 = 1.0;
const TEXT_COLOR: Color = hex(0x60ffb0);

fn main() {
    let mut leds = panel!(40, 27);
    let width = leds.width as f32;
    let height = leds.height as f32;
    loop {
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;

        for row in 0..leds.height {
            for column in 0..leds.width {
                let x = column as f32;
                let y = row as f32;
                let color = {
                    // This is rainbow-chaos, written for the chip. The data line alone needs 30 us per LED, so the
                    // original could never get past 4 fps. This is a window of 1080 LEDs into the same chaos, and the
                    // time to send them is all there is to draw.
                    // It goes from front to back and draws only what is seen. Of each kind of animal at most one is in
                    // the window, so where it is only depends on the time, and the compiler moves that out of the loop
                    // over the LEDs.
                    // It cannot do that with `floor` and `fract`, which contain branches, but with `% 1.0`, which cuts
                    // off the same.
                    // `sin` is slow too, so waves are parabolas.

                    // Layer: tv glitch. Now and then a tear rolls down, drags the lines around it sideways and leaves
                    // static.
                    let second = progress * 14.0;
                    let slip = second % 1.0 * 1.4;
                    let is_slipping = slip < 1.0 && random(second - second % 1.0, 1.0, 136.0) < CHAOS * 0.8;
                    let tear = slip * (height + 16.0) - 8.0;
                    let is_torn = is_slipping && y > tear - 8.0 && y < tear + 8.0;
                    let torn = if is_torn { 1.0 - abs(y - tear) * 0.125 } else { 0.0 };
                    let tick = progress * 420.0 - progress * 420.0 % 1.0;
                    let grain = if is_torn { random(x, y, tick) } else { 1.0 };
                    let is_snow = is_torn && (grain < torn * 0.4 || fract(y * 0.5) > 0.0);
                    let column = if is_torn && !is_snow {
                        x + floor(torn * torn * 16.0 + random(y, tick, 2.0) * 4.0 - 2.0)
                    } else {
                        x
                    };

                    // Layer: sparkle, a small strobing cross in front of everything
                    let flash = progress * 84.0;
                    let burst = flash - flash % 1.0;
                    let sparkle_x = 2.0 + random(burst, 1.0, 11.0) * (width - 5.0);
                    let sparkle_y = 2.0 + random(burst, 2.0, 12.0) * (height - 5.0);
                    let sparkle_left = sparkle_x - sparkle_x % 1.0;
                    let sparkle_top = sparkle_y - sparkle_y % 1.0;
                    let sparkle_size = 3.0 - 3.0 * (flash % 1.0);
                    let is_sparkle = !is_snow && y >= sparkle_top - 2.0 && y < sparkle_top + 3.0 && {
                        let from_sparkle_x = abs(column - sparkle_left);
                        let from_sparkle_y = abs(y - sparkle_top);
                        (from_sparkle_x == 0.0 || from_sparkle_y == 0.0)
                            && from_sparkle_x + from_sparkle_y < sparkle_size
                    };
                    let is_front = is_snow || is_sparkle;

                    // Layer: winkekatze, lucky cats that wave and hop
                    let cat_way = progress * (CATS - CATS % 1.0);
                    let cat = cat_way - cat_way % 1.0;
                    let cat_moved = cat_way % 1.0 * 80.0;
                    let cat_left = width - (cat_moved - cat_moved % 1.0);
                    let cat_beat = progress * 21.0 % 1.0 - 0.5;
                    let cat_leap = if abs(cat_beat) < 0.3333 { 4.0 - 36.0 * cat_beat * cat_beat } else { 0.0 };
                    let cat_top = 4.0 - (cat_leap - cat_leap % 1.0);
                    let paw_up = progress * (WAVES - WAVES % 1.0) % 1.0 < 0.5;
                    let is_cat = !is_front
                        && column >= cat_left
                        && column < cat_left + 28.0
                        && y >= cat_top
                        && if paw_up {
                            bitmap_at(KATZE_PAW_UP, column - cat_left, y - cat_top) > 0.5
                        } else {
                            bitmap_at(KATZE_PAW_DOWN, column - cat_left, y - cat_top) > 0.5
                        };
                    let behind_cat = !is_front && !is_cat;

                    // Layer: winke winke, rainbow letters that fly along the top. Like the slogans they dim what is
                    // behind them.
                    let speed = TEXT_SPEED - TEXT_SPEED % 1.0;
                    let winke_moved = progress * (speed + 1.0) % 1.0 * 296.0;
                    let winke_left = winke_moved - winke_moved % 1.0 - 66.0;
                    let in_winke = behind_cat && y < 10.0 && column >= winke_left && column < winke_left + 65.0;
                    let is_winke = in_winke && {
                        let turn = fract(floor((column - winke_left) * (1.0 / 6.0)) * 0.18 - progress * 21.0) - 0.5;
                        bitmap_at(
                            WINKE_WINKE,
                            column - winke_left,
                            y - 1.0 - floor(1.5 + turn * (12.0 - 24.0 * abs(turn))),
                        ) > 0.5
                    };

                    // Layer: slogans, a ribbon of hopping letters along the bottom
                    let slogan_moved = progress * speed % 1.0 * 416.0;
                    let slogan_shift = slogan_moved - slogan_moved % 1.0 - width;
                    let in_slogans = behind_cat && y >= height - 10.0 && {
                        let along = column + slogan_shift;
                        along >= 0.0 && along < 376.0 && (along < 180.0 || along >= 220.0)
                    };
                    let is_slogan = in_slogans && {
                        let along = column + slogan_shift;
                        let is_up = fract(floor(along * (1.0 / 6.0)) * 0.15 + progress * 14.0) < 0.5;
                        let text_y = if is_up { y - (height - 9.0) } else { y - (height - 8.0) };
                        if along < 180.0 {
                            bitmap_at(ALL_YOUR_LEDS, along, text_y) > 0.5
                        } else {
                            bitmap_at(BE_EXCELLENT, along - 220.0, text_y) > 0.5
                        }
                    };
                    let behind_text = behind_cat && !is_winke && !is_slogan;

                    // Layer: unicorns, galloping to the right
                    let unicorn_moved = progress * (UNICORNS - UNICORNS % 1.0) % 1.0 * 128.0;
                    let unicorn_left = unicorn_moved - unicorn_moved % 1.0 - 34.0;
                    let strides = progress * (GALLOPS - GALLOPS % 1.0);
                    let stride = (strides + progress * 5.0) % 1.0;
                    let gathered = stride < 0.5;
                    let unicorn_leap = 16.0 * stride * (1.0 - stride);
                    let unicorn_top = 3.0 - (unicorn_leap - unicorn_leap % 1.0);
                    let is_unicorn = behind_text
                        && column >= unicorn_left
                        && column < unicorn_left + 34.0
                        && y >= unicorn_top
                        && if gathered {
                            bitmap_at(UNICORN_GATHERED, column - unicorn_left, y - unicorn_top) > 0.5
                        } else {
                            bitmap_at(UNICORN_STRETCHED, column - unicorn_left, y - unicorn_top) > 0.5
                        };
                    let behind_unicorn = behind_text && !is_unicorn;

                    // Layer: nyan cats, each pulls a rainbow
                    let nyan_moved = progress * (NYANS - NYANS % 1.0) % 1.0 * 128.0;
                    let nyan_left = nyan_moved - nyan_moved % 1.0 - 39.0;
                    let step = burst;
                    let climb = abs(2.0 * (progress * 5.0 % 1.0) - 1.0);
                    let nyan_height = 6.0 * climb * climb * (3.0 - 2.0 * climb);
                    let nyan_top = nyan_height - nyan_height % 1.0 + step % 2.0;
                    let tail_up = step % 4.0 < 2.0;
                    let head_left = nyan_left + 21.0 + if step % 4.0 < 2.0 { 0.0 } else { 1.0 };
                    let head_top = nyan_top + 5.0 - if (step + 1.0) % 4.0 < 2.0 { 0.0 } else { 1.0 };
                    let in_nyan = behind_unicorn
                        && column < nyan_left + 39.0
                        && column >= nyan_left - 48.0
                        && y >= nyan_top - 1.0
                        && y < nyan_top + 20.0;
                    let is_nyan_head =
                        in_nyan && column >= head_left && bitmap_at(NYAN_HEAD, column - head_left, y - head_top) > 0.5;
                    let is_nyan_body = in_nyan
                        && !is_nyan_head
                        && column >= nyan_left
                        && if tail_up {
                            bitmap_at(NYAN_TAIL_UP, column - nyan_left, y - nyan_top) > 0.5
                        } else {
                            bitmap_at(NYAN_TAIL_DOWN, column - nyan_left, y - nyan_top) > 0.5
                        };
                    let stripe = if in_nyan && !is_nyan_head && !is_nyan_body && column < nyan_left + 12.0 {
                        let ripple =
                            if fract((column - nyan_left + step * 6.0) * (1.0 / 12.0)) < 0.5 { 0.0 } else { 1.0 };
                        floor((y - nyan_top - 1.0 + ripple) * 0.4)
                    } else {
                        -1.0
                    };
                    let is_trail = stripe >= 0.0 && stripe < 6.0;
                    let behind_nyan = behind_unicorn && !is_nyan_head && !is_nyan_body && !is_trail;

                    // Layer: herd, a unicorn that runs to the left, further away
                    let herd_moved = (progress * (HERD - HERD % 1.0) + 0.4) % 1.0 * 128.0;
                    let herd_right = width + 33.0 - (herd_moved - herd_moved % 1.0);
                    let herd_stride = strides % 1.0;
                    let herd_gathered = herd_stride < 0.5;
                    let herd_leap = 8.0 * herd_stride * (1.0 - herd_stride);
                    let herd_top = herd_leap - herd_leap % 1.0 - 1.0;
                    let is_herd = behind_nyan
                        && column <= herd_right
                        && column > herd_right - 34.0
                        && if herd_gathered {
                            bitmap_at(UNICORN_GATHERED, herd_right - column, y - herd_top) > 0.5
                        } else {
                            bitmap_at(UNICORN_STRETCHED, herd_right - column, y - herd_top) > 0.5
                        };
                    let behind_herd = behind_nyan && !is_herd;
                    let is_mane = is_unicorn && bitmap_at(UNICORN_MANE, column - unicorn_left, y - unicorn_top) > 0.5
                        || is_herd && bitmap_at(UNICORN_MANE, herd_right - column, y - herd_top) > 0.5;

                    // Layer: knot, the Chaosknoten of the Chaos Computer Club floating behind the animals
                    let knot_moved = (progress * 2.0 + 0.7) % 1.0 * 128.0;
                    let knot_left = width - (knot_moved - knot_moved % 1.0);
                    let knot_height = 4.0 * climb;
                    let knot_top = knot_height - knot_height % 1.0;
                    let is_knot = behind_herd
                        && column >= knot_left
                        && column < knot_left + 32.0
                        && bitmap_at(KNOT_WIRE, column - knot_left, y - knot_top) > 0.5;

                    // Layer: stars, single LEDs that twinkle
                    let luck = if behind_herd && !is_knot { random(column, y, 3.0) } else { 1.0 };
                    let is_star = luck < 0.015;

                    // The ribbons are dark where nothing else is.
                    let is_backdrop = behind_herd && !is_knot && !is_star && !in_winke && !in_slogans;

                    // Layer: vortex, spinning rainbow arms. `spin` goes once around like an angle, but along a diamond
                    // instead of a circle.
                    let sway = abs(2.0 * (progress * 2.0 % 1.0) - 1.0);
                    let drop = abs(2.0 * (progress * 3.0 % 1.0) - 1.0);
                    let vortex_x = width * (0.1 + 0.8 * sway * sway * (3.0 - 2.0 * sway));
                    let vortex_y = height * (0.2 + 0.6 * drop * drop * (3.0 - 2.0 * drop));
                    let from_vortex_x = if is_backdrop { column - vortex_x } else { 0.0 };
                    let from_vortex_y = if is_backdrop { y - vortex_y } else { 0.0 };
                    let vortex_far = abs(from_vortex_x) + abs(from_vortex_y);
                    let in_vortex = is_backdrop && vortex_far < VORTEX_SIZE;
                    let spin = if in_vortex {
                        let quarter = 0.25 * from_vortex_y / (vortex_far + 0.01);
                        if from_vortex_x < 0.0 { 0.5 - quarter } else { quarter }
                    } else {
                        0.0
                    };
                    let is_arm = in_vortex
                        && fract(spin * 3.0 + vortex_far * (0.05 + 0.4 / VORTEX_SIZE) - progress * 14.0) < 0.55;

                    // Layer: plasma, waves of colour that the vortex bends. Each wave is a row of parabolas.
                    let is_plasma = is_backdrop && !is_arm;
                    let bend = if is_plasma { from_vortex_x * from_vortex_y * (0.0008 + 0.0016 * CHAOS) } else { 0.0 };
                    let slanted = if is_plasma {
                        let along = fract(column * 0.022 + bend - progress * 4.0);
                        along * (2.0 * PLASMA_BRIGHTNESS - 2.0 * PLASMA_BRIGHTNESS * along)
                    } else {
                        0.0
                    };
                    let plasma_light = if is_plasma {
                        let along = fract(y * 0.05 - bend + progress * 3.0);
                        slanted + along * (2.0 * PLASMA_BRIGHTNESS - 2.0 * PLASMA_BRIGHTNESS * along)
                    } else {
                        0.0
                    };

                    // Everything in the colours of the rainbow has a hue. This is `hsv` for a saturation of 1.0, but
                    // with a branch for each of its six parts, as one channel is always full and one always dark.
                    let has_hue = is_backdrop || is_winke || is_trail || is_knot || is_mane;
                    let hue = if is_arm {
                        spin + vortex_far * 0.03 - progress * 7.0
                    } else if is_backdrop {
                        bend + slanted * 0.5 + progress * 3.0
                    } else if is_trail {
                        if stripe < 4.0 { stripe * 0.09 } else { stripe * 0.13 + 0.08 }
                    } else {
                        column * 0.03 - progress * 14.0
                    };
                    let light = if is_arm {
                        VORTEX_BRIGHTNESS
                    } else if is_backdrop {
                        plasma_light
                    } else if is_herd {
                        0.6
                    } else {
                        1.0
                    };
                    let rainbow = if has_hue {
                        let sixth = fract(hue) * 6.0;
                        if sixth < 2.0 {
                            if sixth < 1.0 {
                                rgb(light, light * sixth, 0.0)
                            } else {
                                rgb(light * (2.0 - sixth), light, 0.0)
                            }
                        } else if sixth < 4.0 {
                            if sixth < 3.0 {
                                rgb(0.0, light, light * (sixth - 2.0))
                            } else {
                                rgb(0.0, light * (4.0 - sixth), light)
                            }
                        } else {
                            if sixth < 5.0 {
                                rgb(light * (sixth - 4.0), 0.0, light)
                            } else {
                                rgb(light, 0.0, light * (6.0 - sixth))
                            }
                        }
                    } else {
                        rgb(0.0, 0.0, 0.0)
                    };

                    // Layer: shock waves that the vortex sends out. Compares squares, because roots are slow.
                    let shock_age = progress * 12.0 % 1.0;
                    let shock_radius = 2.0 + shock_age * 40.0;
                    let shock_reach = if is_backdrop && shock_age < 0.8 {
                        let squared = from_vortex_x * from_vortex_x + from_vortex_y * from_vortex_y;
                        if squared > shock_radius * (shock_radius - 5.0)
                            && squared < shock_radius * (shock_radius + 5.0)
                        {
                            1.0 - abs(squared * (0.2 / shock_radius) - 0.2 * shock_radius)
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };

                    // The colours of what is in front
                    if is_snow {
                        let snow = torn * grain * 0.6;
                        rgb(snow, snow, snow)
                    } else if is_sparkle {
                        hsv(random(burst, 3.0, 13.0), 0.4, 1.0)
                    } else if is_cat {
                        let cat_x = column - cat_left;
                        let cat_y = y - cat_top;
                        if bitmap_at(KATZE_RED, cat_x, cat_y) > 0.5 {
                            rgb(0.9, 0.0, 0.05)
                        } else if bitmap_at(KATZE_GOLD, cat_x, cat_y) > 0.5 {
                            let turn = fract(progress * 28.0 - (cat_x + cat_y) * 0.06) - 0.5;
                            let gleam = 0.75 + turn * (2.0 - 4.0 * abs(turn));
                            rgb(gleam, 0.68 * gleam, 0.0)
                        } else if bitmap_at(KATZE_BLUSH, cat_x, cat_y) > 0.5 {
                            rgb(1.0, 0.35, 0.45)
                        } else if if paw_up {
                            bitmap_at(KATZE_UP_FUR, cat_x, cat_y) > 0.5
                        } else {
                            bitmap_at(KATZE_DOWN_FUR, cat_x, cat_y) > 0.5
                        } {
                            if cat % 2.0 == 0.0 { WHITE_FUR } else { GOLD_FUR }
                        } else {
                            rgb(0.0, 0.0, 0.0)
                        }
                    } else if is_slogan {
                        TEXT_COLOR
                    } else if is_winke {
                        rainbow
                    } else if is_backdrop {
                        if shock_reach > 0.0 {
                            rainbow + SHOCK_COLOR * (shock_reach * SHOCK_BRIGHTNESS * (1.0 - shock_age))
                        } else {
                            rainbow
                        }
                    } else {
                        let behind = if (is_unicorn || is_herd) && !is_mane {
                            let unicorn_x = if is_unicorn { column - unicorn_left } else { herd_right - column };
                            let unicorn_y = if is_unicorn { y - unicorn_top } else { y - herd_top };
                            let is_together = if is_unicorn { gathered } else { herd_gathered };
                            if bitmap_at(UNICORN_HORN, unicorn_x, unicorn_y) > 0.5 {
                                rgb(1.0, 0.7, 0.0)
                            } else if if is_together {
                                bitmap_at(UNICORN_GATHERED_COAT, unicorn_x, unicorn_y) > 0.5
                            } else {
                                bitmap_at(UNICORN_STRETCHED_COAT, unicorn_x, unicorn_y) > 0.5
                            } {
                                if is_unicorn { rgb(0.95, 0.95, 1.0) } else { rgb(0.5, 0.42, 0.75) }
                            } else if if is_together {
                                bitmap_at(UNICORN_GATHERED_PINK, unicorn_x, unicorn_y) > 0.5
                            } else {
                                bitmap_at(UNICORN_STRETCHED_PINK, unicorn_x, unicorn_y) > 0.5
                            } {
                                rgb(1.0, 0.3, 0.55)
                            } else {
                                rgb(0.0, 0.0, 0.0)
                            }
                        } else if is_nyan_head {
                            let head_x = column - head_left;
                            let head_y = y - head_top;
                            if bitmap_at(NYAN_FACE, head_x, head_y) > 0.5 {
                                rgb(0.52, 0.52, 0.58)
                            } else if bitmap_at(NYAN_CHEEKS, head_x, head_y) > 0.5 {
                                rgb(1.0, 0.25, 0.25)
                            } else if bitmap_at(NYAN_EYES, head_x, head_y) > 0.5 {
                                rgb(1.0, 1.0, 1.0)
                            } else {
                                rgb(0.0, 0.0, 0.0)
                            }
                        } else if is_nyan_body {
                            let nyan_x = column - nyan_left;
                            let nyan_y = y - nyan_top;
                            if bitmap_at(NYAN_FROSTING, nyan_x, nyan_y) > 0.5 {
                                rgb(1.0, 0.42, 0.75)
                            } else if bitmap_at(NYAN_SPRINKLES, nyan_x, nyan_y) > 0.5 {
                                rgb(0.75, 0.0, 0.25)
                            } else if bitmap_at(NYAN_CRUST, nyan_x, nyan_y) > 0.5 {
                                rgb(1.0, 0.62, 0.25)
                            } else if if tail_up {
                                bitmap_at(NYAN_UP_FUR, nyan_x, nyan_y) > 0.5
                            } else {
                                bitmap_at(NYAN_DOWN_FUR, nyan_x, nyan_y) > 0.5
                            } {
                                rgb(0.52, 0.52, 0.58)
                            } else {
                                rgb(0.0, 0.0, 0.0)
                            }
                        } else if is_star {
                            let turn = fract(progress * 14.0 + luck * 2000.0) - 0.5;
                            let twinkle = 1.0 - 2.0 * abs(turn);
                            rgb(twinkle, 0.95 * twinkle, 0.8 * twinkle)
                        } else {
                            rainbow
                        };
                        if in_winke || in_slogans { behind * 0.3 } else { behind }
                    }
                };
                leds.set(column, row, color);
            }
        }
        leds.show();
    }
}

const ALL_YOUR_LEDS: &[&str] = &[
    ".###..#.....#...........#...#..###..#...#.####........#.....#####.####...####........###..####..#####.......####..#####.#......###..#...#..####.......#####..###........#...#..####",
    "#...#.#.....#...........#...#.#...#.#...#.#...#.......#.....#.....#...#.#...........#...#.#...#.#...........#...#.#.....#.....#...#.##..#.#.............#...#...#.......#...#.#....",
    "#...#.#.....#............#.#..#...#.#...#.#...#.......#.....#.....#...#.#...........#...#.#...#.#...........#...#.#.....#.....#...#.##..#.#.............#...#...#.......#...#.#....",
    "#####.#.....#.............#...#...#.#...#.####........#.....####..#...#..###........#####.####..####........####..####..#.....#...#.#.#.#.#.###.........#...#...#.......#...#..###.",
    "#...#.#.....#.............#...#...#.#...#.#.#.........#.....#.....#...#.....#.......#...#.#.#...#...........#...#.#.....#.....#...#.#..##.#...#.........#...#...#.......#...#.....#",
    "#...#.#.....#.............#...#...#.#...#.#..#........#.....#.....#...#.....#.......#...#.#..#..#...........#...#.#.....#.....#...#.#..##.#...#.........#...#...#.......#...#.....#",
    "#...#.#####.#####.........#....###...###..#...#.......#####.#####.####..####........#...#.#...#.#####.......####..#####.#####..###..#...#..###..........#....###.........###..####.",
];

const BE_EXCELLENT: &[&str] = &[
    "####..#####.......#####.#...#..####.#####.#.....#.....#####.#...#.#####.......#####..###........#####..###...####.#...#........###..#####.#...#.#####.####.",
    "#...#.#...........#.....#...#.#.....#.....#.....#.....#.....##..#...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#...#",
    "#...#.#...........#......#.#..#.....#.....#.....#.....#.....##..#...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#...#",
    "####..####........####....#...#.....####..#.....#.....####..#.#.#...#...........#...#...#.......####..#####.#.....#####.......#...#...#...#####.####..####.",
    "#...#.#...........#......#.#..#.....#.....#.....#.....#.....#..##...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#.#..",
    "#...#.#...........#.....#...#.#.....#.....#.....#.....#.....#..##...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#..#.",
    "####..#####.......#####.#...#..####.#####.#####.#####.#####.#...#...#...........#....###........#####.#...#..####.#...#........###....#...#...#.#####.#...#",
];

const KATZE_BLUSH: &[&str] = &[
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "..##............##..........",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
];

const KATZE_DOWN_FUR: &[&str] = &[
    "............................",
    "..##............##..........",
    "..#.#..........#.#..........",
    "..#..#........#..#..........",
    "..#..##########..#..........",
    "..################..........",
    ".##################.........",
    ".####..######..####.........",
    ".###.##.####.##.###...####..",
    ".##################..######.",
    ".#..#####..#####..#..####.#.",
    ".#..###.#..#.###..#..######.",
    "..######.##.######..#####.#.",
    "...##############..#######..",
    "..................#######...",
    "...##..........#########....",
    "..#######..###########......",
    "..####......########........",
    ".####........######.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".####........######.........",
    "..#.#.......##.#.#..........",
    "............................",
];

const KATZE_GOLD: &[&str] = &[
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    ".........##.................",
    ".........##.................",
    "............................",
    "......######................",
    ".....########...............",
    ".....###..###...............",
    ".....###..###...............",
    ".....###..###...............",
    ".....########...............",
    "......######................",
    "............................",
    "............................",
];

const KATZE_PAW_DOWN: &[&str] = &[
    "..##............##..........",
    ".####..........####.........",
    ".#####........#####.........",
    ".##################.........",
    ".##################.........",
    ".##################.........",
    "####################..####..",
    "####################.######.",
    "############################",
    "############################",
    "############################",
    "############################",
    ".###########################",
    "..##########################",
    "...########################.",
    "..#######################...",
    ".#######################....",
    ".#####################......",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    ".##################.........",
    "..################..........",
];

const KATZE_PAW_UP: &[&str] = &[
    "..##............##..###.....",
    ".####..........#########....",
    ".#####........###########...",
    ".#########################..",
    ".#########################..",
    ".#########################..",
    "##########################..",
    "##########################..",
    "#########################...",
    "#########################...",
    "#########################...",
    "#########################...",
    ".########################...",
    "..#######################...",
    "...#####################....",
    "..#####################.....",
    ".#####################......",
    ".####################.......",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    ".##################.........",
    "..################..........",
];

const KATZE_RED: &[&str] = &[
    "............................",
    "............................",
    "...#............#...........",
    "...##..........##...........",
    "...##..........##...........",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    ".........##.................",
    "............................",
    "............................",
    "............................",
    "....############............",
    ".....####..####.............",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
];

const KATZE_UP_FUR: &[&str] = &[
    "............................",
    "..##............##..........",
    "..#.#..........#.#..###.....",
    "..#..#........#..#.#####....",
    "..#..##########..#.#.#.#....",
    "..################.#####....",
    ".#################.#####....",
    ".####..######..###.#####....",
    ".###.##.####.##.###.###.....",
    ".##################.###.....",
    ".#..#####..#####..#.###.....",
    ".#..###.#..#.###...####.....",
    "..######.##.######.####.....",
    "...##############.#####.....",
    ".................#####......",
    "...##..........#######......",
    "..#######..##########.......",
    "..####......########........",
    ".####........######.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".####........######.........",
    "..#.#.......##.#.#..........",
    "............................",
];

const KNOT_WIRE: &[&str] = &[
    "................................",
    "..###############...............",
    ".##.............##..............",
    ".#..#....#.......#....#..#......",
    ".#...#...#............##..##....",
    ".#....#..##############.#..##...",
    ".#.....#...............#.#..##..",
    ".#......###############.##.###..",
    ".#.....................#.###.#..",
    ".#......###############.##..##..",
    ".#.....#...............#.###.#..",
    ".#....#..##############.##..##..",
    ".#...#...#...........##..###....",
    ".#..#....#.......#...#.##.......",
    ".##.............##....##..#.....",
    "..###############.....#..#......",
    "....................##...##.....",
    "...................##..#..##..#.",
    "...................#...##..####.",
    "..................##...##..#....",
    "..................#...##..##....",
    ".....................##..##.....",
    ".....................#..........",
    "................................",
];

const NYAN_CHEEKS: &[&str] = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..##.........##.",
    "..##.........##.",
    "................",
    "................",
    "................",
];

const NYAN_CRUST: &[&str] = &[
    ".......................................",
    "...........#################...........",
    "..........###.............###..........",
    ".........###...............###.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........###...............###.........",
    "..........###.............###..........",
    "...........#################...........",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
];

const NYAN_DOWN_FUR: &[&str] = &[
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".....###...............................",
    "...#####...............................",
    "..####.................................",
    "..##...................................",
    ".......................................",
    ".......................................",
    "..........#............................",
    "..........###...###.......###..###.....",
    "..........##....##........##...##......",
    ".......................................",
];

const NYAN_EYES: &[&str] = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...#......#.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const NYAN_FACE: &[&str] = &[
    "................",
    "..##........##..",
    "..###......###..",
    "..####....####..",
    "..############..",
    ".##############.",
    ".##..#####..###.",
    ".##..###.#..###.",
    ".#..#########...",
    ".#..#.##.##.#...",
    "..###.......##..",
    "...##########...",
    "................",
];

const NYAN_FROSTING: &[&str] = &[
    ".......................................",
    ".......................................",
    ".............#############.............",
    "............######.##.#####............",
    "...........##.##############...........",
    "...........###############.#...........",
    "...........#######.#########...........",
    "...........####.############...........",
    "...........###########.#####...........",
    "...........#################...........",
    "...........#.#####.#########...........",
    "...........#################...........",
    "...........####.############...........",
    "............#.######.######............",
    ".............#############.............",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
];

const NYAN_HEAD: &[&str] = &[
    "..##........##..",
    ".####......####.",
    ".#####....#####.",
    ".##############.",
    ".##############.",
    "################",
    "################",
    "################",
    "################",
    "################",
    ".##############.",
    "..############..",
    "...##########...",
];

const NYAN_SPRINKLES: &[&str] = &[
    ".......................................",
    ".......................................",
    ".......................................",
    "..................#..#.................",
    ".............#.........................",
    "..........................#............",
    "..................#....................",
    "...............#.......................",
    "......................#................",
    ".......................................",
    "............#.....#....................",
    ".......................................",
    "...............#.......................",
    ".............#......#..................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
];

const NYAN_TAIL_DOWN: &[&str] = &[
    "...........#################.............",
    "..........###################............",
    ".........#####################...........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    ".....##########################..........",
    "...############################..........",
    "..#############################..........",
    ".##############################..........",
    ".#####..#######################..........",
    "..##.....#####################...........",
    "..........###################............",
    ".........####################..###.......",
    ".........#####.#####.....##########......",
    ".........####..####......####.####.......",
    "..........##....##........##...##........",
];

const NYAN_TAIL_UP: &[&str] = &[
    "...........#################.............",
    "..........###################............",
    ".........#####################...........",
    "........#######################..........",
    "........#######################..........",
    "..##....#######################..........",
    ".####...#######################..........",
    ".#####..#######################..........",
    "..#####.#######################..........",
    "...############################..........",
    "....###########################..........",
    ".....##########################..........",
    "......#########################..........",
    "........#######################..........",
    ".........#####################...........",
    ".........####################............",
    "........####################.###.........",
    ".......#####.#####.....##########........",
    ".......####..####.......####.####........",
    "........##....##.........##...##.........",
];

const NYAN_UP_FUR: &[&str] = &[
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    "..##...................................",
    "..###..................................",
    "...###.................................",
    "....###................................",
    ".....###...............................",
    "......##...............................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".........##............................",
    "........###...###.......###..###.......",
    "........##....##.........##...##.......",
    ".......................................",
];

const UNICORN_GATHERED: &[&str] = &[
    "................................#.",
    "..............................####",
    "......................##..#..####.",
    "....................############..",
    "...................############...",
    "..................############....",
    ".................#############....",
    "...###...........##############...",
    "..######........################..",
    ".########.......#################.",
    "#################################.",
    "#################################.",
    "#####.##########################..",
    "#####.####################.####...",
    "##########################........",
    ".#########################........",
    "..#######################.........",
    "...######################.........",
    "...#######################........",
    "....#..#########.#########........",
    "........#################.........",
    ".........###############..........",
    ".........##############...........",
    "..........############............",
    "...........##########.............",
    "............###..###..............",
];

const UNICORN_GATHERED_COAT: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..........................#.......",
    ".........................##.......",
    "........................####......",
    ".......................######.....",
    "......................####.###....",
    "......................####.####...",
    ".....................###########..",
    ".....................########.....",
    ".........#######....#########.....",
    ".......##########...#####..####...",
    ".......###########..#####.........",
    ".......##################.........",
    ".......##################.........",
    ".......#################..........",
    ".......################...........",
    ".......######....########.........",
    "........#######...#######.........",
    ".........#######.#######..........",
    "..........###.##.######...........",
    "..........###.....####............",
    "...........##.....##..............",
    "..................................",
    "..................................",
];

const UNICORN_GATHERED_PINK: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    ".............................###..",
    ".............................###..",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "................#.................",
    "...............###................",
    ".............##.##................",
    "............###..###..............",
    "..................................",
];

const UNICORN_HORN: &[&str] = &[
    "..................................",
    "................................#.",
    "..............................##..",
    ".............................##...",
    "............................##....",
    "............................#.....",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
];

const UNICORN_MANE: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "......................##..........",
    "....................#####.........",
    "...................#####..........",
    "..................#####...........",
    "..................####............",
    "...###...........#####............",
    "..######.........####.............",
    ".########.......#####.............",
    ".####.###.......####..............",
    ".###.............###..............",
    ".###..............##..............",
    ".####.............................",
    "..####............................",
    "...###............................",
    "....##............................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
];

const UNICORN_STRETCHED: &[&str] = &[
    "................................#.",
    "..............................####",
    "......................##..#..####.",
    "....................############..",
    "...................############...",
    "..................############....",
    ".................#############....",
    "...###...........##############...",
    "..######........################..",
    ".########.......#################.",
    "#################################.",
    "#################################.",
    "#####.##########################..",
    "#####.####################.####...",
    "##########################........",
    ".#########################........",
    "..#######################.........",
    "...########################.......",
    "...##########################.....",
    "..###########....##############...",
    ".##########...........##########..",
    "##########.............#########..",
    "########.................######...",
    ".######..................#####....",
    "..####....................###.....",
    "...##.............................",
];

const UNICORN_STRETCHED_COAT: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..........................#.......",
    ".........................##.......",
    "........................####......",
    ".......................######.....",
    "......................####.###....",
    "......................####.####...",
    ".....................###########..",
    ".....................########.....",
    ".........#######....#########.....",
    ".......##########...#####..####...",
    ".......###########..#####.........",
    ".......##################.........",
    ".......##################.........",
    ".......#################..........",
    ".......################...........",
    "....##.######....##########.......",
    "...###.####...........#######.....",
    "..###.####.............####.##....",
    "..##.###.................###......",
    "....###...................##......",
    ".....#............................",
    "..................................",
    "..................................",
];

const UNICORN_STRETCHED_PINK: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    ".............................###..",
    ".............................###..",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..............................#...",
    ".#...........................##...",
    ".##.........................#.....",
    "...##.....................###.....",
    "...##.............................",
    "..................................",
];

const WINKE_WINKE: &[&str] = &[
    "#...#.#####.#...#.#...#.#####.......#...#.#####.#...#.#...#.#####",
    "#...#...#...##..#.#..#..#...........#...#...#...##..#.#..#..#....",
    "#...#...#...##..#.#.#...#...........#...#...#...##..#.#.#...#....",
    "#.#.#...#...#.#.#.##....####........#.#.#...#...#.#.#.##....####.",
    "#.#.#...#...#..##.#.#...#...........#.#.#...#...#..##.#.#...#....",
    "##.##...#...#..##.#..#..#...........##.##...#...#..##.#..#..#....",
    "#...#.#####.#...#.#...#.#####.......#...#.#####.#...#.#...#.#####",
];
