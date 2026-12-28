use flickerbug::*;

const LOOP_MS: u32 = 14000;
const CHAOS: f32 = 0.5;
const PLASMA_BRIGHTNESS: f32 = 0.9;
const VORTEX_BRIGHTNESS: f32 = 0.9;
const SHOCK_BRIGHTNESS: f32 = 1.4;
const UNICORN_COUNT: f32 = 2.0;
const UNICORN_SPEED: f32 = 1.0;
const GALLOPS: f32 = 28.0;
const NYAN_COUNT: f32 = 2.0;
const NYAN_SPEED: f32 = 3.0;
const CAT_COUNT: f32 = 3.0;
const WAVES: f32 = 28.0;
const WHITE_FUR: Color = hex(0xf0f0ff);
const GOLD_FUR: Color = hex(0xff9800);
const TEXT_SPEED: f32 = 1.0;
const TEXT_COLOR: Color = hex(0x60ffb0);
const SPARKLE_DENSITY: f32 = 0.35;

fn main() {
    let mut leds = panel!(256, 32);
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
                    // Layer: tv glitch, first part. Now and then the picture slips like on an old tube: a tear rolls
                    // down and drags the lines around it sideways, for everything that follows. The static comes at the
                    // end.
                    let second = progress * 14.0;
                    let slip = fract(second) * 1.4;
                    let is_slipping = slip < 1.0 && random(floor(second), 1.0, 136.0) < CHAOS * 0.8;
                    let tear = if is_slipping { slip * (height + 20.0) - 10.0 } else { -100.0 };
                    let torn = max(0.0, 1.0 - abs(y - tear) * 0.1);
                    let tick = floor(progress * 420.0);
                    let column = if torn > 0.0 {
                        let jitter = (random(y, tick, 2.0) - 0.5) * 8.0 * torn;
                        x + floor(torn * torn * torn * 30.0 + jitter)
                    } else {
                        x
                    };

                    // Layer: plasma, noise that bends waves of colour. The chip is faster at sines within one turn,
                    // hence the fract.
                    let plasma = {
                        let there = abs(2.0 * progress - 1.0);
                        let across = abs(2.0 * fract(progress + 0.25) - 1.0);
                        let cloud = noise(column * 0.045 + 7.0 * there, y * 0.09, 7.0 * across);
                        let bend = cloud * (0.6 + 1.3 * CHAOS);
                        let slanted = sin(fract(column * 0.022 + bend - progress * 4.0) * 6.2832);
                        let crossing = sin(fract(y * 0.05 - column * 0.012 + bend + progress * 3.0) * 6.2832);
                        let crest = 0.6 + 0.2 * (slanted + crossing);
                        let hue = cloud * 1.6 + slanted * 0.12 + progress * 3.0;
                        hsv(hue, 1.0, crest * crest * PLASMA_BRIGHTNESS)
                    };

                    // Layer: vortices, spinning stars of rainbow arms
                    let vortices = {
                        let spacing = floor(width / 3.0);
                        let vortex = floor(column / spacing);
                        let sway = abs(2.0 * fract(progress * 2.0 + vortex * 0.33) - 1.0);
                        let drop = abs(2.0 * fract(progress * 3.0 + vortex * 0.27) - 1.0);
                        let from_x = column - (vortex + 0.3 + 0.4 * sway * sway * (3.0 - 2.0 * sway)) * spacing;
                        let from_y = y - height * (0.2 + 0.6 * drop * drop * (3.0 - 2.0 * drop));
                        let squared = from_x * from_x + from_y * from_y;
                        if squared < 576.0 {
                            let distance = sqrt(squared);
                            let angle = atan2(from_y, from_x) / 6.2832;
                            let way = if vortex % 2.0 == 1.0 { -1.0 } else { 1.0 };
                            let arms =
                                0.5 + 0.5 * sin(fract(angle * 3.0 * way + distance * 0.06 - progress * 14.0) * 6.2832);
                            let fade = 1.0 - distance / 24.0;
                            plasma * (1.0 - fade)
                                + hsv(angle + distance * 0.03 - progress * 7.0, 1.0, arms * fade * VORTEX_BRIGHTNESS)
                        } else {
                            plasma
                        }
                    };

                    // Layer: twinkling stars, one per cell at most
                    let stars = {
                        let cell_x = floor(column / 8.0);
                        let cell_y = floor(y / 8.0);
                        if random(cell_x, cell_y, 3.0) < 0.45 {
                            let away_x = abs(column - cell_x * 8.0 - 1.0 - floor(random(cell_x, cell_y, 4.0) * 6.0));
                            let away_y = abs(y - cell_y * 8.0 - 1.0 - floor(random(cell_x, cell_y, 5.0) * 6.0));
                            if away_x + away_y < 1.5 {
                                let speed = 5.0 + floor(random(cell_x, cell_y, 6.0) * 12.0);
                                let twinkle = pow(
                                    0.5 + 0.5 * sin(fract(progress * speed + random(cell_x, cell_y, 7.0)) * 6.2832),
                                    4.0,
                                );
                                let point = if away_x + away_y < 0.5 { 1.0 } else { 0.35 };
                                vortices + rgb(1.0, 0.95, 0.8) * (twinkle * point)
                            } else {
                                vortices
                            }
                        } else {
                            vortices
                        }
                    };

                    // Layer: shock waves, a new centre for each one
                    let shock = {
                        let spacing = width / 4.0;
                        let place = floor(column / spacing);
                        let clock = progress * 12.0 + place * 0.27;
                        let age = fract(clock);
                        let wave = floor(clock) % 12.0;
                        let from_x = column - (place + 0.3 + 0.4 * random(place, wave, 8.0)) * spacing;
                        let from_y = y - height * random(place, wave, 9.0);
                        let off = hypot(from_x, from_y) - age * 34.0;
                        if abs(off) < 5.0 {
                            let ring = exp(-off * off * 0.22) * (1.0 - age);
                            stars + hsv(age * 2.0 + place * 0.3, 0.7, ring * SHOCK_BRIGHTNESS)
                        } else {
                            stars
                        }
                    };

                    // Layer: knot, the Chaosknoten of the Chaos Computer Club floating behind the animals
                    let knots = {
                        let spacing = floor(width / 2.0);
                        let moved = column + floor(progress * spacing * 2.0);
                        let knot = floor((moved + 0.5) * (1.0 / spacing));
                        let knot_x = moved - knot * spacing - 40.0;
                        let drift = abs(2.0 * fract(progress * 5.0 + knot * 0.5) - 1.0);
                        let knot_y = y - floor(8.0 * drift * drift * (3.0 - 2.0 * drift));
                        if knot_x >= 0.0 && knot_x < 32.0 && knot_y >= 0.0 && knot_y < 24.0 {
                            if bitmap_at(KNOT_WIRE, knot_x, knot_y) > 0.5 {
                                hsv(knot_x * 0.02 - progress * 9.0, 0.45, 0.7)
                            } else {
                                shock * 0.12
                            }
                        } else {
                            shock
                        }
                    };

                    // Layer: herd, unicorns that run to the left, further away
                    let herd = {
                        let count = floor(UNICORN_COUNT);
                        let spacing = floor(width / count);
                        let moved = column + floor(progress * floor(UNICORN_SPEED) * spacing * count) + 60.0;
                        let tile = floor((moved + 0.5) * (1.0 / spacing));
                        let unicorn = tile - count * floor(tile / count);
                        let stride = progress * floor(GALLOPS) + unicorn * 0.37;
                        let leap = fract(stride) * (1.0 - fract(stride));
                        let unicorn_x = 33.0 - (moved - tile * spacing);
                        let unicorn_y = y - 1.0 - floor(16.0 * leap);
                        if unicorn_x >= 0.0 && unicorn_y >= 0.0 && unicorn_y < 26.0 {
                            let gathered = fract(stride) < 0.5;
                            let covered = if gathered {
                                bitmap_at(UNICORN_GATHERED, unicorn_x, unicorn_y)
                            } else {
                                bitmap_at(UNICORN_STRETCHED, unicorn_x, unicorn_y)
                            };
                            if covered < 0.5 {
                                knots
                            } else if bitmap_at(UNICORN_MANE, unicorn_x, unicorn_y) > 0.5 {
                                hsv(unicorn_y * 0.07 + unicorn_x * 0.03 + progress * 21.0, 1.0, 0.75)
                            } else if bitmap_at(UNICORN_HORN, unicorn_x, unicorn_y) > 0.5 {
                                rgb(0.8, 0.5, 0.0)
                            } else {
                                let coat = if gathered {
                                    bitmap_at(UNICORN_GATHERED_COAT, unicorn_x, unicorn_y)
                                } else {
                                    bitmap_at(UNICORN_STRETCHED_COAT, unicorn_x, unicorn_y)
                                };
                                let pink = if gathered {
                                    bitmap_at(UNICORN_GATHERED_PINK, unicorn_x, unicorn_y)
                                } else {
                                    bitmap_at(UNICORN_STRETCHED_PINK, unicorn_x, unicorn_y)
                                };
                                rgb(0.5, 0.42, 0.75) * coat + rgb(0.7, 0.2, 0.4) * pink
                            }
                        } else {
                            knots
                        }
                    };

                    // Layer: nyan cats, each pulls a rainbow of 75 LEDs and wanders within its part of the panel
                    let nyan = {
                        let count = floor(NYAN_COUNT);
                        let spacing = floor(width / count);
                        let moved = column - floor(progress * floor(NYAN_SPEED) * spacing * count);
                        let tile = floor((moved + 0.5) * (1.0 / spacing));
                        let cat = tile - count * floor(tile / count);
                        let roam = abs(2.0 * fract(progress * 3.0 + cat * 0.3) - 1.0);
                        let start = floor((spacing - 41.0) * (1.0 - 0.24 * roam * roam * (3.0 - 2.0 * roam)));
                        let nyan_x = moved - tile * spacing - start;
                        let step = floor(progress * 84.0) + cat;
                        let climb = abs(2.0 * fract(progress * 4.0 + cat * 0.4) - 1.0);
                        let nyan_y = y - floor(11.0 * climb * climb * (3.0 - 2.0 * climb)) - step % 2.0;
                        if nyan_x < 41.0 && nyan_y >= -2.0 && nyan_y < 22.0 {
                            let head_x = nyan_x - 21.0 - floor(step / 2.0) % 2.0;
                            let head_y = nyan_y - 5.0 + floor((step + 1.0) / 2.0) % 2.0;
                            let tail_up = step % 4.0 < 2.0;
                            let body = if nyan_x < 0.0 {
                                0.0
                            } else if tail_up {
                                bitmap_at(NYAN_TAIL_UP, nyan_x, nyan_y)
                            } else {
                                bitmap_at(NYAN_TAIL_DOWN, nyan_x, nyan_y)
                            };
                            if bitmap_at(NYAN_HEAD, head_x, head_y) > 0.5 {
                                if bitmap_at(NYAN_FACE, head_x, head_y) > 0.5 {
                                    rgb(0.52, 0.52, 0.58)
                                } else {
                                    rgb(1.0, 0.25, 0.25) * bitmap_at(NYAN_CHEEKS, head_x, head_y)
                                        + rgb(1.0, 1.0, 1.0) * bitmap_at(NYAN_EYES, head_x, head_y)
                                }
                            } else if body > 0.5 {
                                if bitmap_at(NYAN_FROSTING, nyan_x, nyan_y) > 0.5 {
                                    rgb(1.0, 0.42, 0.75)
                                } else if bitmap_at(NYAN_SPRINKLES, nyan_x, nyan_y) > 0.5 {
                                    rgb(0.75, 0.0, 0.25)
                                } else if bitmap_at(NYAN_CRUST, nyan_x, nyan_y) > 0.5 {
                                    rgb(1.0, 0.62, 0.25)
                                } else {
                                    let fur = if tail_up {
                                        bitmap_at(NYAN_UP_FUR, nyan_x, nyan_y)
                                    } else {
                                        bitmap_at(NYAN_DOWN_FUR, nyan_x, nyan_y)
                                    };
                                    rgb(0.52, 0.52, 0.58) * fur
                                }
                            } else if nyan_x < 12.0 && nyan_x > -64.0 {
                                let ripple = (floor(nyan_x / 6.0) + 30.0 + step) % 2.0;
                                let stripe = floor((nyan_y - 1.0 + ripple) / 2.5);
                                if stripe >= 0.0 && stripe < 6.0 {
                                    let hue = if stripe < 4.0 { stripe * 0.09 } else { stripe * 0.13 + 0.08 };
                                    hsv(hue, 1.0, 1.0)
                                } else {
                                    herd * 0.3
                                }
                            } else {
                                herd
                            }
                        } else {
                            herd
                        }
                    };

                    // Layer: unicorns, galloping to the right in front of the herd
                    let unicorns = {
                        let count = floor(UNICORN_COUNT);
                        let spacing = floor(width / count);
                        let moved = column - floor(progress * floor(UNICORN_SPEED + 1.0) * spacing * count);
                        let tile = floor((moved + 0.5) * (1.0 / spacing));
                        let unicorn = tile - count * floor(tile / count);
                        let stride = progress * floor(GALLOPS + 5.0) + unicorn * 0.61;
                        let leap = fract(stride) * (1.0 - fract(stride));
                        let roam = abs(2.0 * fract(progress * 2.0 + unicorn * 0.38) - 1.0);
                        let start = floor((spacing - 34.0) * roam * roam * (3.0 - 2.0 * roam));
                        let unicorn_x = moved - tile * spacing - start;
                        let unicorn_y = y - 6.0 + floor(24.0 * leap);
                        if unicorn_x >= 0.0 && unicorn_x < 34.0 && unicorn_y >= 0.0 && unicorn_y < 26.0 {
                            let gathered = fract(stride) < 0.5;
                            let covered = if gathered {
                                bitmap_at(UNICORN_GATHERED, unicorn_x, unicorn_y)
                            } else {
                                bitmap_at(UNICORN_STRETCHED, unicorn_x, unicorn_y)
                            };
                            if covered < 0.5 {
                                nyan
                            } else if bitmap_at(UNICORN_MANE, unicorn_x, unicorn_y) > 0.5 {
                                hsv(unicorn_y * 0.07 - unicorn_x * 0.03 - progress * 28.0, 1.0, 1.0)
                            } else if bitmap_at(UNICORN_HORN, unicorn_x, unicorn_y) > 0.5 {
                                rgb(1.0, 0.7, 0.0)
                            } else {
                                let coat = if gathered {
                                    bitmap_at(UNICORN_GATHERED_COAT, unicorn_x, unicorn_y)
                                } else {
                                    bitmap_at(UNICORN_STRETCHED_COAT, unicorn_x, unicorn_y)
                                };
                                let pink = if gathered {
                                    bitmap_at(UNICORN_GATHERED_PINK, unicorn_x, unicorn_y)
                                } else {
                                    bitmap_at(UNICORN_STRETCHED_PINK, unicorn_x, unicorn_y)
                                };
                                rgb(0.95, 0.95, 1.0) * coat + rgb(1.0, 0.3, 0.55) * pink
                            }
                        } else {
                            nyan
                        }
                    };

                    // Layer: slogans, a ribbon of hopping letters along the bottom that dims what is behind it
                    let slogans = {
                        let ribbon = 420.0;
                        let along = column + progress * floor(TEXT_SPEED) * ribbon;
                        let text_x = floor(along - ribbon * floor(along / ribbon));
                        let letter = floor(text_x / 6.0);
                        let on_all_your = text_x < 180.0;
                        let on_excellent = text_x >= 220.0 && text_x < 376.0;
                        if y >= height - 11.0 && (on_all_your || on_excellent) {
                            let text_y = y - height
                                + 9.0
                                + floor(1.2 * sin(fract(letter * 0.15 + progress * 14.0) * 6.2832) + 0.5);
                            let lit = if on_all_your {
                                bitmap_at(ALL_YOUR_LEDS, text_x, text_y)
                            } else {
                                bitmap_at(BE_EXCELLENT, text_x - 220.0, text_y)
                            };
                            mix(unicorns * 0.35, TEXT_COLOR, lit)
                        } else {
                            unicorns
                        }
                    };

                    // Layer: winke winke, rainbow letters that fly the other way along the top
                    let winke = {
                        let ribbon = width + 40.0;
                        let along = column - progress * floor(TEXT_SPEED + 1.0) * ribbon;
                        let text_x = floor(along - ribbon * floor(along / ribbon));
                        if text_x < 66.0 && y < 11.0 {
                            let text_y = y
                                - 1.0
                                - floor(1.5 + 1.5 * sin(fract(floor(text_x / 6.0) * 0.18 - progress * 21.0) * 6.2832));
                            let hue = text_x * 0.03 - progress * 14.0;
                            mix(slogans * 0.3, hsv(hue, 0.55, 1.0), bitmap_at(WINKE_WINKE, text_x, text_y))
                        } else {
                            slogans
                        }
                    };

                    // Layer: winkekatzen, lucky cats that wave out of step and hop to their own beat
                    let winkekatzen = {
                        let count = floor(CAT_COUNT);
                        let spacing = floor(width / count);
                        let moved = column + floor(progress * spacing * count);
                        let tile = floor((moved + 0.5) * (1.0 / spacing));
                        let cat = tile - count * floor(tile / count);
                        let cat_x = moved - tile * spacing - floor((spacing - 28.0) * 0.5);
                        let beat = fract(progress * (9.0 + 2.0 * cat) + cat * 0.3) - 0.5;
                        let cat_y = y - 5.0 + floor(4.0 * max(0.0, 1.0 - 9.0 * beat * beat));
                        if cat_x >= 0.0 && cat_x < 28.0 && cat_y >= 0.0 && cat_y < 27.0 {
                            let paw_up = fract(progress * floor(WAVES) + cat * 0.31) < 0.5;
                            let covered = if paw_up {
                                bitmap_at(KATZE_PAW_UP, cat_x, cat_y)
                            } else {
                                bitmap_at(KATZE_PAW_DOWN, cat_x, cat_y)
                            };
                            if covered < 0.5 {
                                winke
                            } else if bitmap_at(KATZE_RED, cat_x, cat_y) > 0.5 {
                                rgb(0.9, 0.0, 0.05)
                            } else if bitmap_at(KATZE_GOLD, cat_x, cat_y) > 0.5 {
                                let gleam = 0.75 + 0.25 * sin(fract(progress * 28.0 - (cat_x + cat_y) * 0.06) * 6.2832);
                                rgb(1.0, 0.68, 0.0) * gleam
                            } else {
                                let fur = if paw_up {
                                    bitmap_at(KATZE_UP_FUR, cat_x, cat_y)
                                } else {
                                    bitmap_at(KATZE_DOWN_FUR, cat_x, cat_y)
                                };
                                let coat = if cat % 2.0 == 0.0 { WHITE_FUR } else { GOLD_FUR };
                                coat * fur + rgb(1.0, 0.35, 0.45) * bitmap_at(KATZE_BLUSH, cat_x, cat_y)
                            }
                        } else {
                            winke
                        }
                    };

                    // Layer: sparkles, small strobing crosses in front of everything
                    let sparkles = {
                        let cell_x = floor(column / 12.0);
                        let cell_y = floor(y / 11.0);
                        let flash = progress * 42.0 + random(cell_x, cell_y, 10.0);
                        let burst = floor(flash) % 42.0;
                        if random(cell_x, cell_y, burst) < SPARKLE_DENSITY * CHAOS {
                            let away_x = abs(column - cell_x * 12.0 - 2.0 - floor(random(cell_x, burst, 11.0) * 8.0));
                            let away_y = abs(y - cell_y * 11.0 - 2.0 - floor(random(cell_y, burst, 12.0) * 7.0));
                            let cross = max(0.0, 1.0 - away_x * away_y - (away_x + away_y) * 0.3);
                            let strobe = exp(-fract(flash) * 3.0);
                            winkekatzen + hsv(random(cell_x, cell_y, burst + 50.0), 0.4, 1.4 * cross * strobe)
                        } else {
                            winkekatzen
                        }
                    };

                    // Layer: tv glitch, second part. Streaks of static, and stripes of red, green and blue phosphor on
                    // every other line.
                    if torn > 0.0 {
                        let grain = random(floor((x + 5.0 * random(y, tick, 3.0)) / 3.0), y, tick);
                        let snow = if grain < torn * 0.6 { torn * (0.3 + grain) } else { 0.0 };
                        let stripe = x % 3.0;
                        let phosphor = if stripe == 0.0 {
                            rgb(1.0, 0.1, 0.2)
                        } else if stripe == 1.0 {
                            rgb(0.1, 1.0, 0.3)
                        } else {
                            rgb(0.2, 0.3, 1.0)
                        };
                        let line = if y % 2.0 == 0.0 { 1.0 } else { 0.35 };
                        sparkles * (1.0 - torn * (1.0 - line))
                            + phosphor * (torn * line * 0.35)
                            + rgb(0.9, 1.0, 1.0) * snow
                    } else {
                        sparkles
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
