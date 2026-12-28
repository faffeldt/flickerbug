use flickerbug::*;

const LOOP_MS: u32 = 12000;
const FAR_BRIGHTNESS: f32 = 0.45;
const FAR_COLOR: Color = hex(0xff60b0);
const FAR_SIZE: f32 = 0.6;
const FAR_SPEED: f32 = 3.0;
const FAR_SWAY: f32 = 0.5;
const BEATS: f32 = 24.0;
const COLOR_CYCLES: f32 = 3.0;
const ROBOT_COUNT: f32 = 5.0;
const NEAR_BRIGHTNESS: f32 = 1.0;
const NEAR_COLOR: Color = hex(0xff2090);
const NEAR_SIZE: f32 = 1.1;
const NEAR_SPEED: f32 = 5.0;
const NEAR_SWAY: f32 = 1.0;
const TEXT_COLOR: Color = hex(0x60f0ff);

fn main() {
    let mut leds = panel!(160, 24);
    let width = leds.width as f32;
    let height = leds.height as f32;
    loop {
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;
        let text_position = keyed(ms, &[(0, -125.0, Ease::Linear), (12000, 160.0, Ease::Linear)]);

        for row in 0..leds.height {
            for column in 0..leds.width {
                let x = column as f32;
                let y = row as f32;
                let color = {
                    let black = rgb(0.0, 0.0, 0.0);

                    // Layer: text, dims what is behind it
                    let is_text = y < 8.0 && y >= 1.0 && bitmap_at(MESSAGE, x - text_position, y - 1.0) == 1.0;
                    if is_text {
                        // `arc` is made of two parabolas and looks like a sine, `sin` itself is slow. The snow drifts
                        // the same way.
                        let turn = fract(x * (1.0 / 24.0) - progress * 12.0) - 0.5;
                        let arc = turn * (16.0 * abs(turn) - 8.0);
                        let shine = 0.75 + arc * (0.19375 + 0.05625 * abs(arc));
                        TEXT_COLOR * shine
                    } else {
                        // Both snow layers start above the panel and end below it. `depth` is 0..1 on that way.
                        let fall_height = height + 8.0;
                        let depth = (y + 4.0) * (1.0 / fall_height);

                        // Layer: near snow
                        // One flake per column of cells. Whole falls per loop, so the end meets the start.
                        let near_light = {
                            let cell = floor(x * (1.0 / 9.0));
                            let phase = random(cell, 1.0, 9.0);
                            let luck = random(cell, 2.0, 9.0);
                            let fallen = fract(
                                phase
                                    + if luck < 1.0 / 3.0 {
                                        progress * floor(NEAR_SPEED)
                                    } else if luck < 2.0 / 3.0 {
                                        progress * (floor(NEAR_SPEED) + 1.0)
                                    } else {
                                        progress * (floor(NEAR_SPEED) + 2.0)
                                    },
                            );
                            let from_y = depth - fallen;
                            // Farther away the halo is darker than half a step of an LED.
                            // 3.85 + brightness is just above ln(128 * brightness).
                            let reach = NEAR_SIZE * (3.85 + NEAR_BRIGHTNESS);
                            if abs(from_y) > reach / fall_height {
                                0.0
                            } else {
                                let swing = phase + (fract(progress * 6.0) - 0.5);
                                let turn = if swing < 0.5 { swing } else { swing - 1.0 };
                                let arc = turn * (16.0 * abs(turn) - 8.0);
                                let drift = arc * (0.775 + 0.225 * abs(arc)) * NEAR_SWAY;
                                let from_x = x - (cell + 0.3 + 0.4 * random(cell, 3.0, 9.0)) * 9.0 - drift;
                                let squared = from_x * from_x + from_y * from_y * (fall_height * fall_height);
                                if squared > reach * reach {
                                    0.0
                                } else {
                                    // exp(-4.0 * a) is about (1.0 - 0.966 * a + 0.333 * a * a) to the power of 4, and
                                    // `exp` is slow too.
                                    let a = sqrt(squared) * (0.25 / NEAR_SIZE);
                                    let root = 1.0 - a * (0.966 - 0.333 * a);
                                    let halo = 0.25 * (root * root) * (root * root);
                                    // The same for exp(-8.0 * b), which is black from 6.0 on.
                                    let b = squared * (0.125 / (NEAR_SIZE * NEAR_SIZE));
                                    let glow = if b > 0.75 {
                                        0.0
                                    } else {
                                        let root = 1.0 - b * (0.993 - 0.4217 * b);
                                        let square = root * root;
                                        (square * square) * (square * square)
                                    };
                                    glow + halo
                                }
                            }
                        };

                        // Layer: robots, in front of the far snow
                        let spacing = width / ROBOT_COUNT;
                        let margin = (spacing - 11.0) / 2.0;
                        let is_robot_row = y >= height - 15.0;
                        let robot = if is_robot_row { floor(x * (ROBOT_COUNT / width)) } else { 0.0 };
                        let from_left = if is_robot_row { x - robot * spacing } else { -1.0 };
                        let is_near_robot = from_left >= margin && from_left < margin + 11.0;
                        let column = if is_near_robot { floor(from_left - margin) } else { 0.0 };

                        // Even beats lean to one side, odd beats jump. Neighbours are one beat apart.
                        let step = if is_near_robot { (floor(progress * BEATS) + robot) % 4.0 } else { 0.0 };
                        let jumping = step == 1.0 || step == 3.0;
                        let row = y - if jumping { height - 15.0 } else { height - 14.0 };
                        let body = if !is_near_robot {
                            0.0
                        } else if jumping {
                            bitmap_at(JUMP, column, row)
                        } else if step == 0.0 {
                            bitmap_at(LEAN, column, row)
                        } else {
                            bitmap_at(LEAN, 10.0 - column, row)
                        };

                        let behind = if body == 1.0 {
                            // The same as `hsv` with full saturation, without the parts that are not needed then.
                            let hue = 6.0 * fract(progress * COLOR_CYCLES + robot * (1.0 / ROBOT_COUNT));
                            let red = clamp(abs(hue - 3.0) - 1.0, 0.0, 1.0);
                            let green = clamp(2.0 - abs(hue - 2.0), 0.0, 1.0);
                            let blue = clamp(2.0 - abs(hue - 4.0), 0.0, 1.0);
                            rgb(red, green, blue) * (1.0 - 0.05 * row)
                        } else if is_near_robot && bitmap_at(EYES, column, row) == 1.0 {
                            rgb(1.0, 1.0, 1.0)
                        } else {
                            // Layer: far snow, like the near snow but smaller
                            let far_light = {
                                let cell = floor(x * (1.0 / 5.0));
                                let phase = random(cell, 1.0, 5.0);
                                let luck = random(cell, 2.0, 5.0);
                                let fallen = fract(
                                    phase
                                        + if luck < 1.0 / 3.0 {
                                            progress * floor(FAR_SPEED)
                                        } else if luck < 2.0 / 3.0 {
                                            progress * (floor(FAR_SPEED) + 1.0)
                                        } else {
                                            progress * (floor(FAR_SPEED) + 2.0)
                                        },
                                );
                                let from_y = depth - fallen;
                                let reach = FAR_SIZE * (3.85 + FAR_BRIGHTNESS);
                                if abs(from_y) > reach / fall_height {
                                    0.0
                                } else {
                                    let swing = phase + (fract(progress * 6.0) - 0.5);
                                    let turn = if swing < 0.5 { swing } else { swing - 1.0 };
                                    let arc = turn * (16.0 * abs(turn) - 8.0);
                                    let drift = arc * (0.775 + 0.225 * abs(arc)) * FAR_SWAY;
                                    let from_x = x - (cell + 0.3 + 0.4 * random(cell, 3.0, 5.0)) * 5.0 - drift;
                                    let squared = from_x * from_x + from_y * from_y * (fall_height * fall_height);
                                    if squared > reach * reach {
                                        0.0
                                    } else {
                                        let a = sqrt(squared) * (0.25 / FAR_SIZE);
                                        let root = 1.0 - a * (0.966 - 0.333 * a);
                                        let halo = 0.25 * (root * root) * (root * root);
                                        let b = squared * (0.125 / (FAR_SIZE * FAR_SIZE));
                                        let glow = if b > 0.75 {
                                            0.0
                                        } else {
                                            let root = 1.0 - b * (0.993 - 0.4217 * b);
                                            let square = root * root;
                                            (square * square) * (square * square)
                                        };
                                        glow + halo
                                    }
                                }
                            };
                            if far_light == 0.0 { black } else { (FAR_COLOR * FAR_BRIGHTNESS) * far_light }
                        };

                        let scene = if near_light == 0.0 {
                            behind
                        } else {
                            behind + (NEAR_COLOR * NEAR_BRIGHTNESS) * near_light
                        };
                        if y < 8.0 {
                            scene * 0.4
                        } else if y < 9.0 {
                            scene * 0.7
                        } else {
                            scene
                        }
                    }
                };
                leds.set(column, row, color);
            }
        }
        leds.show();
    }
}

const EYES: &[&str] = &["...........", "...........", "....#.#...."];

const JUMP: &[&str] = &[
    ".....#.....",
    "...#####...",
    "...#.#.#...",
    "...#####...",
    "#....#....#",
    "##.#####.##",
    ".#########.",
    "...#####...",
    "...#####...",
    "...#####...",
    "..##...##..",
    "..#.....#..",
    ".##.....##.",
];

const LEAN: &[&str] = &[
    ".....#.....",
    "...#####...",
    "...#.#.#...",
    "...#####...",
    "#....#.....",
    "##.#####...",
    ".########..",
    "...#####.#.",
    "...#####.##",
    "...#####..#",
    "...#...#...",
    "...#...#...",
    "..##...#...",
    ".......##..",
];

const MESSAGE: &[&str] = &[
    "#...#.#####.#.....#......###........#####.####...###..#...#.......#####.#.....#####..####.#...#.#####.####..####..#...#..####",
    "#...#.#.....#.....#.....#...#.......#.....#...#.#...#.##.##.......#.....#.......#...#.....#..#..#.....#...#.#...#.#...#.#....",
    "#...#.#.....#.....#.....#...#.......#.....#...#.#...#.#.#.#.......#.....#.......#...#.....#.#...#.....#...#.#...#.#...#.#....",
    "#####.####..#.....#.....#...#.......####..####..#...#.#.#.#.......####..#.......#...#.....##....####..####..####..#...#.#.###",
    "#...#.#.....#.....#.....#...#.......#.....#.#...#...#.#...#.......#.....#.......#...#.....#.#...#.....#.#...#...#.#...#.#...#",
    "#...#.#.....#.....#.....#...#.......#.....#..#..#...#.#...#.......#.....#.......#...#.....#..#..#.....#..#..#...#.#...#.#...#",
    "#...#.#####.#####.#####..###........#.....#...#..###..#...#.......#.....#####.#####..####.#...#.#####.#...#.####...###...####",
];
