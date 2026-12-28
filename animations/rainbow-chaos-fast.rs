//! `rainbow-chaos` for the chip: a smaller window into the same chaos, fast enough for 30 fps on an ESP32-C3.
//!
//! Shows how to
//! - replace slow functions like `sin`, `atan2` and `noise` with something that looks almost the same,
//! - compute things once per frame or once per row instead of once per LED.
//!
//! The Profile tab shows how much of the time each line takes. Start with that before making anything faster.

use flickerbug::*;

const LOOP_MS: u32 = 14000;
const WIDTH: i32 = 40;
const HEIGHT: i32 = 27;
/// How far things move before they come again, so there is room between them.
const LAP: f32 = 128.0;
const TEXT_COLOR: Color = hex(0x60ffb0);
const WHITE_FUR: Color = hex(0xf0f0ff);
const GOLD_FUR: Color = hex(0xff9800);
const GRAY_FUR: Color = rgb(0.52, 0.52, 0.58);
const VORTEX_SIZE: f32 = 16.0;

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    loop {
        // Goes from 0 to 1 and starts again. All speeds are whole rounds per loop, so there is no visible jump.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;

        // From back to front, like painting: each step covers what was there before.
        backdrop(&mut leds, progress);
        knot(&mut leds, progress);
        far_unicorn(&mut leds, progress);
        nyan_cat(&mut leds, progress);
        near_unicorn(&mut leds, progress);
        slogans(&mut leds, progress);
        winke_winke(&mut leds, progress);
        winkekatze(&mut leds, progress);
        sparkle(&mut leds, progress);
        tv_glitch(&mut leds, progress);
        leds.show();
    }
}

/// Waves of colour with a spinning vortex, which sends out shock waves.
fn backdrop(leds: &mut Leds, progress: f32) {
    let vortex_x = WIDTH as f32 * (0.1 + 0.8 * sway(progress * 2.0));
    let vortex_y = HEIGHT as f32 * (0.2 + 0.6 * sway(progress * 3.0));
    let shock_age = fract(progress * 12.0);
    let shock_radius = 2.0 + shock_age * 40.0;
    let shock_squared = shock_radius * shock_radius;
    let shock_sharpness = 0.2 / shock_radius;
    let shock_color = hex(0xffc0e0) * (1.4 * (1.0 - shock_age));

    let drift = progress * 3.0;
    let slanted_drift = progress * 4.0;

    // This chip has no hardware for decimal numbers: `+` takes 80 cycles, `/` even 130. With 1080 LEDs and 30 fps there
    // are fewer than 5000 cycles for each LED, so every step counts. What is the same for a whole frame is computed
    // above, what is the same for a whole row here, and only the rest for each LED.
    for row in 0..HEIGHT {
        let y = row as f32;
        let from_y = y - vortex_y;
        let row_bend = from_y * 0.0016;
        let row_phase = y * 0.05 + drift;
        let row_squared = from_y * from_y;
        for column in 0..WIDTH {
            let x = column as f32;
            let from_x = x - vortex_x;
            let mut color = vortex(from_x, from_y, progress).unwrap_or_else(|| {
                let bend = from_x * row_bend;
                let slanted = wave(x * 0.022 + bend - slanted_drift);
                let crossing = wave(row_phase - bend);
                hsv(bend + slanted * 0.22 + drift, 1.0, 0.45 * (slanted + crossing))
            });

            // The distance would need a root, which is slow. If the square of the distance is close to the square of
            // the radius, the distance is close to the radius as well.
            let from_ring = abs(from_x * from_x + row_squared - shock_squared) * shock_sharpness;
            if from_ring < 1.0 {
                color += shock_color * (1.0 - from_ring);
            }
            leds.set(column, row, color);
        }
    }

    // Twinkling stars
    for star in 0..16 {
        let luck = |seed: f32| random(star as f32, seed, 3.0);
        let twinkle = 1.0 - zigzag(progress * 14.0 + luck(3.0));
        let (x, y) = (luck(1.0) * WIDTH as f32, luck(2.0) * HEIGHT as f32);
        leds.set(x as i32, y as i32, rgb(1.0, 0.95, 0.8) * twinkle);
    }
}

/// Rainbow arms around a middle that is this far away, `None` between them.
fn vortex(from_x: f32, from_y: f32, progress: f32) -> Option<Color> {
    // Real distances and angles need `hypot` and `atan2`, thousands of cycles for each LED. These go around a diamond
    // instead of a circle. The arms get corners, but nobody notices while they spin.
    let distance = abs(from_x) + abs(from_y) + 0.01;
    if distance > VORTEX_SIZE {
        return None;
    }
    // Only what is inside gets here, so the slower part runs for few LEDs.
    let quarter = 0.25 * from_y / distance;
    let angle = if from_x < 0.0 { 0.5 - quarter } else { quarter };
    let is_arm = fract(angle * 3.0 + distance * 0.075 - progress * 14.0) < 0.55;
    is_arm.then(|| hsv(angle + distance * 0.03 - progress * 7.0, 1.0, 0.9))
}

/// The Chaosknoten of the Chaos Computer Club.
fn knot(leds: &mut Leds, progress: f32) {
    let left = WIDTH - lap(progress * 2.0 + 0.7);
    let top = (4.0 * zigzag(progress * 5.0)) as i32;
    draw(leds, KNOT, left, top, false, |_, x, _| hsv(x * 0.03 - progress * 14.0, 1.0, 1.0));
}

fn far_unicorn(leds: &mut Leds, progress: f32) {
    let left = WIDTH - lap(progress * 2.0 + 0.4);
    let stride = fract(progress * 28.0);
    let top = (8.0 * stride * (1.0 - stride)) as i32 - 1;
    unicorn(leds, left, top, stride, true, rgb(0.5, 0.43, 0.72), 0.72, progress);
}

fn near_unicorn(leds: &mut Leds, progress: f32) {
    let left = lap(progress * 4.0) - 34;
    let stride = fract(progress * 33.0);
    let top = 3 - (16.0 * stride * (1.0 - stride)) as i32;
    unicorn(leds, left, top, stride, false, rgb(0.95, 0.95, 1.0), 1.0, progress);
}

/// `stride` goes from 0 to 1 with each leap. Two pictures are enough to make it gallop: legs together, legs apart.
fn unicorn(
    leds: &mut Leds,
    left: i32,
    top: i32,
    stride: f32,
    is_mirrored: bool,
    coat: Color,
    light: f32,
    progress: f32,
) {
    let pose = if stride < 0.5 { UNICORN_GATHERED } else { UNICORN_STRETCHED };
    draw(leds, pose, left, top, is_mirrored, |pixel, x, y| match pixel {
        b'm' => hsv(y * 0.07 - x * 0.03 - progress * 28.0, 1.0, light),
        b'h' => rgb(1.0, 0.7, 0.0) * light,
        b'p' => rgb(1.0, 0.3, 0.55) * light,
        b'w' => coat,
        _ => BLACK,
    });
}

fn nyan_cat(leds: &mut Leds, progress: f32) {
    const RAINBOW_HUES: [f32; 6] = [0.0, 0.09, 0.18, 0.27, 0.6, 0.73];
    // Moves in visible steps instead of smoothly, like the original.
    let step = (progress * 84.0) as i32;
    let left = lap(progress * 6.0) - 39;
    let top = (6.0 * sway(progress * 5.0)) as i32 + step % 2;

    for (stripe, hue) in (0..).zip(RAINBOW_HUES) {
        let color = hsv(hue, 1.0, 1.0);
        // Compute the colour once and not again for each LED of the stripe.
        for x in -48..12 {
            let ripple = ((x + 48) / 6 + step) % 2;
            for y in (stripe * 5 + 1) / 2..(stripe * 5 + 6) / 2 {
                leds.set(left + x, top + 1 - ripple + y, color);
            }
        }
    }

    let colors = |pixel, _, _| match pixel {
        b'p' => rgb(1.0, 0.42, 0.75),
        b'r' => rgb(0.75, 0.0, 0.25),
        b'o' => rgb(1.0, 0.62, 0.25),
        b'g' => GRAY_FUR,
        b'w' => WHITE,
        _ => BLACK,
    };
    let body = if step % 4 < 2 { NYAN_TAIL_UP } else { NYAN_TAIL_DOWN };
    draw(leds, body, left, top, false, colors);
    draw(leds, NYAN_HEAD, left + 21 + step / 2 % 2, top + 5 - (step + 1) / 2 % 2, false, colors);
}

/// Hopping letters along the bottom.
fn slogans(leds: &mut Leds, progress: f32) {
    let left = WIDTH - (progress * 416.0) as i32;
    for (text, start) in [("ALL YOUR LEDS ARE BELONG TO US", 0), ("BE EXCELLENT TO EACH OTHER", 220)] {
        ribbon(leds, text, left + start, HEIGHT - 10, |number| {
            let is_up = fract(number * 0.15 + progress * 14.0) < 0.5;
            (HEIGHT - if is_up { 9 } else { 8 }, TEXT_COLOR)
        });
    }
}

/// Rainbow letters that fly the other way along the top.
fn winke_winke(leds: &mut Leds, progress: f32) {
    let left = (fract(progress * 2.0) * 296.0) as i32 - 66;
    ribbon(leds, "WINKE WINKE", left, 0, |number| {
        let hop = 3.0 * wave(number * 0.18 - progress * 21.0);
        (1 + hop as i32, hsv(number * 0.18 - progress * 14.0, 1.0, 1.0))
    });
}

/// A lucky cat that waves and hops.
fn winkekatze(leds: &mut Leds, progress: f32) {
    let left = WIDTH - (fract(progress * 3.0) * 80.0) as i32;
    // Hops at the start of each beat and rests in between: a parabola, cut off where it goes below 0.
    let beat = fract(progress * 21.0) - 0.5;
    let top = 4 - (4.0 * max(0.0, 1.0 - 9.0 * beat * beat)) as i32;
    let is_paw_up = fract(progress * 28.0) < 0.5;
    let fur = if (progress * 3.0) as i32 % 2 == 0 { WHITE_FUR } else { GOLD_FUR };
    let pose = if is_paw_up { KATZE_PAW_UP } else { KATZE_PAW_DOWN };
    draw(leds, pose, left, top, false, |pixel, x, y| match pixel {
        b'f' => fur,
        b'r' => rgb(0.9, 0.0, 0.05),
        b'g' => rgb(1.0, 0.68, 0.0) * (0.5 + 0.5 * wave(progress * 28.0 - (x + y) * 0.06)),
        b'p' => rgb(1.0, 0.35, 0.45),
        _ => BLACK,
    });
}

/// A small cross that flashes somewhere else each time.
fn sparkle(leds: &mut Leds, progress: f32) {
    let flash = progress * 84.0;
    // Each flash is a new number, and with it `random` returns another place and another colour.
    let burst = floor(flash);
    let x = 2 + (random(burst, 1.0, 11.0) * (WIDTH - 5) as f32) as i32;
    let y = 2 + (random(burst, 2.0, 12.0) * (HEIGHT - 5) as f32) as i32;
    let color = hsv(random(burst, 3.0, 13.0), 0.4, 1.0);
    let size = 3 - (3.0 * fract(flash)) as i32;
    for away in 0..size {
        for (x, y) in [(x - away, y), (x + away, y), (x, y - away), (x, y + away)] {
            leds.set(x, y, color);
        }
    }
}

/// Now and then the picture slips like on an old tube: a tear rolls down, drags the lines around it sideways
/// and leaves static.
fn tv_glitch(leds: &mut Leds, progress: f32) {
    let second = progress * 14.0;
    // Each second has its own luck. The tear needs only a part of the second, the rest is a pause.
    let slip = fract(second) * 1.4;
    if slip > 1.0 || random(floor(second), 1.0, 136.0) > 0.4 {
        return;
    }
    let tear = slip * (HEIGHT as f32 + 16.0) - 8.0;
    let tick = floor(progress * 420.0);
    for y in 0..HEIGHT {
        // How strong it is in this line: 1 at the tear, 0 from 8 lines on.
        let torn = 1.0 - abs(y as f32 - tear) / 8.0;
        if torn <= 0.0 {
            continue;
        }
        let shift = (torn * torn * 16.0 + random(y as f32, tick, 2.0) * 4.0 - 2.0) as i32;
        // A copy, because the line gets overwritten while it is read.
        let line: [Color; WIDTH as usize] = core::array::from_fn(|x| leds.get((x as i32 + shift).rem_euclid(WIDTH), y));
        for x in 0..WIDTH {
            let grain = random(x as f32, y as f32, tick);
            let is_snow = y % 2 == 1 || grain < torn * 0.4;
            leds.set(x, y, if is_snow { WHITE * (torn * grain * 0.6) } else { line[x as usize] });
        }
    }
}

// Helpers

/// Goes from 1 to 0 and back while `phase` goes up by 1.
fn zigzag(phase: f32) -> f32 {
    abs(2.0 * fract(phase) - 1.0)
}

/// Like `zigzag`, but turns around softly.
fn sway(phase: f32) -> f32 {
    smoothstep(0.0, 1.0, zigzag(phase))
}

/// Goes from 0 to 1 and back while `phase` goes up by 1. A cheap replacement for a sine, which takes 1600 cycles:
/// this parabola has a sharp dent where it starts again, but that does not matter for a backdrop.
fn wave(phase: f32) -> f32 {
    let along = fract(phase);
    4.0 * along * (1.0 - along)
}

/// How far something moved on its way around, if it did that many laps.
fn lap(laps: f32) -> i32 {
    (fract(laps) * LAP) as i32
}

/// Draws a picture in which each character stands for a colour, and a dot for nothing.
/// `color` gets the character and its place in the picture.
fn draw(leds: &mut Leds, rows: &[&str], left: i32, top: i32, is_mirrored: bool, color: impl Fn(u8, f32, f32) -> Color) {
    for (y, row) in (0..).zip(rows) {
        for (x, pixel) in (0..).zip(row.bytes()) {
            if pixel != b'.' {
                let column = if is_mirrored { row.len() as i32 - 1 - x } else { x };
                leds.set(left + column, top + y, color(pixel, x as f32, y as f32));
            }
        }
    }
}

/// Writes a text of which each letter has its own height and colour, and darkens what is behind it to make it readable.
/// `style` gets the number of the letter.
fn ribbon(leds: &mut Leds, text: &str, left: i32, top: i32, style: impl Fn(f32) -> (i32, Color)) {
    for y in top..top + 11 {
        for x in left..left + text_width(BIG, text) {
            leds.set(x, y, leds.get(x, y) * 0.3);
        }
    }
    let mut x = left;
    for (number, letter) in text.split_inclusive(|_| true).enumerate() {
        let (y, color) = style(number as f32);
        leds.text(BIG, letter, x, y, color);
        x += text_width(BIG, letter) + 1;
    }
}

// Pictures. Each character is a colour, the functions above say which one:
// m mane, h horn, w white, p pink, r red, o crust, g gray or gold, f fur, # black outline, . nothing

const UNICORN_GATHERED: &[&str] = &[
    "................................#.",
    "..............................##h#",
    "......................##..#..#hh#.",
    "....................##mm##w##hh#..",
    "...................#mmmmmww#hh#...",
    "..................#mmmmmwwwwh#....",
    ".................#mmmmmwwwwww#....",
    "...###...........#mmmmwwww#www#...",
    "..#mmm##........#mmmmmwwww#wwww#..",
    ".#mmmmmm#.......#mmmmwwwwwwwwwww#.",
    "#mmmmmmmm#######mmmmmwwwwwwwwppp#.",
    "#mmmm#mmmwwwwwwwmmmmwwwwwwwwwppp#.",
    "#mmm#.#wwwwwwwwwwmmmwwwww##wwww#..",
    "#mmm#.#wwwwwwwwwwwmmwwwww#.####...",
    "#mmmm##wwwwwwwwwwwwwwwwww#........",
    ".#mmmm#wwwwwwwwwwwwwwwwww#........",
    "..#mmm#wwwwwwwwwwwwwwwww#.........",
    "...#mm#wwwwwwwwwwwwwwww##.........",
    "...####wwwwww####wwwwwwww#........",
    "....#..#wwwwwww#.#wwwwwww#........",
    "........#wwwwwww#wwwwwww#.........",
    ".........#www#wwpwwwwww#..........",
    ".........#www##pppwwww#...........",
    "..........#wwpp#ppww##............",
    "...........#ppp##ppp#.............",
    "............###..###..............",
];

const UNICORN_STRETCHED: &[&str] = &[
    "................................#.",
    "..............................##h#",
    "......................##..#..#hh#.",
    "....................##mm##w##hh#..",
    "...................#mmmmmww#hh#...",
    "..................#mmmmmwwwwh#....",
    ".................#mmmmmwwwwww#....",
    "...###...........#mmmmwwww#www#...",
    "..#mmm##........#mmmmmwwww#wwww#..",
    ".#mmmmmm#.......#mmmmwwwwwwwwwww#.",
    "#mmmmmmmm#######mmmmmwwwwwwwwppp#.",
    "#mmmm#mmmwwwwwwwmmmmwwwwwwwwwppp#.",
    "#mmm#.#wwwwwwwwwwmmmwwwww##wwww#..",
    "#mmm#.#wwwwwwwwwwwmmwwwww#.####...",
    "#mmmm##wwwwwwwwwwwwwwwwww#........",
    ".#mmmm#wwwwwwwwwwwwwwwwww#........",
    "..#mmm#wwwwwwwwwwwwwwwww#.........",
    "...#mm#wwwwwwwwwwwwwwww####.......",
    "...#ww#wwwwww####wwwwwwwwww##.....",
    "..#www#wwww##....#####wwwwwww##...",
    ".#www#wwww#...........#wwww#wwp#..",
    "#pww#www##.............##www#pp#..",
    "#pp#www#.................#wwp##...",
    ".##ppw#..................#ppp#....",
    "..#pp#....................###.....",
    "...##.............................",
];

const NYAN_TAIL_UP: &[&str] = &[
    "...........#################.............",
    "..........#ooooooooooooooooo#............",
    ".........#ooopppppppppppppooo#...........",
    "........#ooopppppprpprpppppooo#..........",
    "........#oopprppppppppppppppoo#..........",
    "..##....#ooppppppppppppppprpoo#..........",
    ".#gg#...#ooppppppprpppppppppoo#..........",
    ".#ggg#..#oopppprppppppppppppoo#..........",
    "..#ggg#.#ooppppppppppprpppppoo#..........",
    "...#ggg##oopppppppppppppppppoo#..........",
    "....#ggg#ooprppppprpppppppppoo#..........",
    ".....#gg#oopppppppppppppppppoo#..........",
    "......###oopppprppppppppppppoo#..........",
    "........#oooprpppppprppppppooo#..........",
    ".........#ooopppppppppppppooo#...........",
    ".........##ooooooooooooooooo#............",
    "........#gg#################.###.........",
    ".......#ggg#.#ggg#.....#ggg##ggg#........",
    ".......#gg#..#gg#.......#gg#.#gg#........",
    "........##....##.........##...##.........",
];

const NYAN_TAIL_DOWN: &[&str] = &[
    "...........#################.............",
    "..........#ooooooooooooooooo#............",
    ".........#ooopppppppppppppooo#...........",
    "........#ooopppppprpprpppppooo#..........",
    "........#oopprppppppppppppppoo#..........",
    "........#ooppppppppppppppprpoo#..........",
    "........#ooppppppprpppppppppoo#..........",
    "........#oopppprppppppppppppoo#..........",
    "........#ooppppppppppprpppppoo#..........",
    ".....####oopppppppppppppppppoo#..........",
    "...##ggg#ooprppppprpppppppppoo#..........",
    "..#ggggg#oopppppppppppppppppoo#..........",
    ".#gggg###oopppprppppppppppppoo#..........",
    ".#gg##..#oooprpppppprppppppooo#..........",
    "..##.....#ooopppppppppppppooo#...........",
    "..........#ooooooooooooooooo#............",
    ".........#g##################..###.......",
    ".........#ggg#.#ggg#.....#ggg##ggg#......",
    ".........#gg#..#gg#......#gg#.#gg#.......",
    "..........##....##........##...##........",
];

const NYAN_HEAD: &[&str] = &[
    "..##........##..",
    ".#gg#......#gg#.",
    ".#ggg#....#ggg#.",
    ".#gggg####gggg#.",
    ".#gggggggggggg#.",
    "#gggggggggggggg#",
    "#ggw#gggggw#ggg#",
    "#gg##ggg#g##ggg#",
    "#grrgggggggggrr#",
    "#grrg#gg#gg#grr#",
    ".#ggg#######gg#.",
    "..#gggggggggg#..",
    "...##########...",
];

const KATZE_PAW_UP: &[&str] = &[
    "..##............##..###.....",
    ".#ff#..........#ff######....",
    ".#frf#........#frf##fff##...",
    ".#frrf########frrf#fffff##..",
    ".#frrffffffffffrrf#f#f#f##..",
    ".#ffffffffffffffff#fffff##..",
    "#fffffffffffffffff#fffff##..",
    "#ffff##ffffff##fff#fffff##..",
    "#fff#ff#ffff#ff#fff#fff##...",
    "#ffffffffffffffffff#fff##...",
    "#f##fffffrrfffff##f#fff##...",
    "#fppfff#f##f#fffpp#ffff##...",
    ".#ffffff#ff#ffffff#ffff##...",
    "..#ffffffffffffff#fffff##...",
    "...#rrrrrrrrrrrr#fffff##....",
    "..#ffrrrrggrrrrfffffff#.....",
    ".#fffffffggffffffffff#......",
    ".#ffff######ffffffff#.......",
    "#ffff#gggggg#ffffff#........",
    "#fff#gggggggg#fffff#........",
    "#fff#ggg##ggg#fffff#........",
    "#fff#ggg##ggg#fffff#........",
    "#fff#ggg##ggg#fffff#........",
    "#fff#gggggggg#fffff#........",
    "#ffff#gggggg#ffffff#........",
    ".#f#f#######ff#f#f#.........",
    "..################..........",
];

const KATZE_PAW_DOWN: &[&str] = &[
    "..##............##..........",
    ".#ff#..........#ff#.........",
    ".#frf#........#frf#.........",
    ".#frrf########frrf#.........",
    ".#frrffffffffffrrf#.........",
    ".#ffffffffffffffff#.........",
    "#ffffffffffffffffff#..####..",
    "#ffff##ffffff##ffff#.######.",
    "#fff#ff#ffff#ff#fff###ffff##",
    "#ffffffffffffffffff##ffffff#",
    "#f##fffffrrfffff##f##ffff#f#",
    "#fppfff#f##f#fffppf##ffffff#",
    ".#ffffff#ff#ffffff##fffff#f#",
    "..#ffffffffffffff##fffffff##",
    "...#rrrrrrrrrrrr##fffffff##.",
    "..#ffrrrrggrrrrfffffffff#...",
    ".#fffffffggfffffffffff##....",
    ".#ffff######ffffffff##......",
    "#ffff#gggggg#ffffff#........",
    "#fff#gggggggg#fffff#........",
    "#fff#ggg##ggg#fffff#........",
    "#fff#ggg##ggg#fffff#........",
    "#fff#ggg##ggg#fffff#........",
    "#fff#gggggggg#fffff#........",
    "#ffff#gggggg#ffffff#........",
    ".#f#f#######ff#f#f#.........",
    "..################..........",
];

const KNOT: &[&str] = &[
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
