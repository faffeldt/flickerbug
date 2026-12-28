//! Everything at once: unicorns, nyan cats, lucky cats, slogans and a broken tv in front of a sea of colours.
//!
//! Shows how to
//! - build a crowded scene out of small functions, one for each thing,
//! - draw pictures with many colours,
//! - give each of many things its own behaviour with `random`,
//! - change the finished picture, like the tv glitch does.
//!
//! It has far too many LEDs and slow functions for the chip. See `rainbow-chaos-fast` for what to do about that.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 14000;
const WIDTH: i32 = 256;
const HEIGHT: i32 = 32;
const TEXT_COLOR: Color = hex(0x60ffb0);
const WHITE_FUR: Color = hex(0xf0f0ff);
const GOLD_FUR: Color = hex(0xff9800);
const GRAY_FUR: Color = rgb(0.52, 0.52, 0.58);

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    loop {
        // Goes from 0 to 1 and starts again. All speeds are whole numbers of rounds per loop: whatever makes 1, 2 or 14
        // whole rounds is back at its start when the loop starts again, so there is no visible jump.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;

        // From back to front, like painting: each step covers what was there before.
        // The backdrop fills the whole panel, so it computes a colour for each LED.
        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            leds[i] = plasma(x, y, progress);
            leds[i] = vortex(x, y, progress, leds[i]);
            leds[i] += shock_wave(x, y, progress);
        }

        // The rest covers only parts of it. Drawing just those is faster and simpler than asking for each LED what
        // is on it.
        stars(&mut leds, progress);
        knots(&mut leds, progress);
        far_unicorns(&mut leds, progress);
        nyan_cats(&mut leds, progress);
        near_unicorns(&mut leds, progress);
        slogans(&mut leds, progress);
        winke_winke(&mut leds, progress);
        winkekatzen(&mut leds, progress);
        sparkles(&mut leds, progress);
        tv_glitch(&mut leds, progress);
        leds.show();
    }
}

// Backdrop, computed for each LED

/// Waves of colour, bent by clouds of noise until nobody recognizes them as waves.
fn plasma(x: f32, y: f32, progress: f32) -> Color {
    // Noise never repeats, but zigzags do. Moving through it forth and back makes it loop.
    let cloud = noise(x * 0.045 + 7.0 * zigzag(progress), y * 0.09, 7.0 * zigzag(progress + 0.25));
    let bend = cloud * 1.25;
    let slanted = sin((x * 0.022 + bend - progress * 4.0) * TAU);
    let crossing = sin((y * 0.05 - x * 0.012 + bend + progress * 3.0) * TAU);
    // Two waves in different directions. Where both are high it is bright, where both are low it is almost black.
    let crest = 0.6 + 0.2 * (slanted + crossing);
    hsv(cloud * 1.6 + slanted * 0.12 + progress * 3.0, 1.0, crest * crest * 0.9)
}

/// Three spinning stars of rainbow arms, each wanders within its third of the panel.
fn vortex(x: f32, y: f32, progress: f32, behind: Color) -> Color {
    // Instead of going through all three, find the one whose third this LED is in.
    let spacing = 85.0;
    let number = floor(x / spacing);
    let center_x = (number + 0.3 + 0.4 * sway(progress * 2.0 + number * 0.33)) * spacing;
    let center_y = (0.2 + 0.6 * sway(progress * 3.0 + number * 0.27)) * HEIGHT as f32;
    let distance = hypot(x - center_x, y - center_y);
    if distance > 24.0 {
        return behind;
    }
    let angle = atan2(y - center_y, x - center_x) / TAU;
    let way = if number == 1.0 { -1.0 } else { 1.0 };
    // A sine around the centre makes three arms. The distance bends them into a spiral, time turns them.
    let arms = 0.5 + 0.5 * sin((angle * 3.0 * way + distance * 0.06 - progress * 14.0) * TAU);
    // Strongest in the middle. The backdrop fades in towards the edge, so there is no hard border.
    let fade = 1.0 - distance / 24.0;
    behind * (1.0 - fade) + hsv(angle + distance * 0.03 - progress * 7.0, 1.0, arms * fade * 0.9)
}

/// Rings that grow and fade, in each quarter of the panel with a new centre each time.
fn shock_wave(x: f32, y: f32, progress: f32) -> Color {
    let spacing = 64.0;
    let quarter = floor(x / spacing);
    let clock = progress * 12.0 + quarter * 0.27;
    // The whole part of the clock counts the waves, the rest says how old the current one is.
    let (wave, age) = (floor(clock) % 12.0, fract(clock));
    let center_x = (quarter + 0.3 + 0.4 * random(quarter, wave, 8.0)) * spacing;
    let center_y = random(quarter, wave, 9.0) * HEIGHT as f32;
    let from_ring = hypot(x - center_x, y - center_y) - age * 34.0;
    // Too dark to see from here on, and `exp` is slow.
    if abs(from_ring) > 5.0 {
        return BLACK;
    }
    // A bell curve: bright on the ring and soft to both sides.
    let light = exp(-from_ring * from_ring * 0.22) * (1.0 - age);
    hsv(age * 2.0 + quarter * 0.3, 0.7, light * 1.4)
}

// Everything in front of it, drawn piece by piece

/// Small crosses that twinkle, at most one in each square of 8 LEDs.
fn stars(leds: &mut Leds, progress: f32) {
    for row in 0..HEIGHT / 8 {
        for column in 0..WIDTH / 8 {
            // Each square gets its own numbers from `random`, always the same ones. So nothing has to be remembered.
            // The last argument makes them independent of each other: place, speed and so on.
            let luck = |seed: f32| random(column as f32, row as f32, seed);
            if luck(3.0) > 0.45 {
                continue;
            }
            let x = column * 8 + 1 + (luck(4.0) * 6.0) as i32;
            let y = row * 8 + 1 + (luck(5.0) * 6.0) as i32;
            let speed = 5.0 + floor(luck(6.0) * 12.0);
            // The high power keeps it dark most of the time, with short flashes.
            let twinkle = pow(0.5 + 0.5 * sin((progress * speed + luck(7.0)) * TAU), 4.0);
            let color = rgb(1.0, 0.95, 0.8) * twinkle;
            leds.add(x, y, color);
            for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                leds.add(x, y, color * 0.35);
            }
        }
    }
}

/// The Chaosknoten of the Chaos Computer Club, twice.
fn knots(leds: &mut Leds, progress: f32) {
    for number in 0..2 {
        let left = number * 128 + 40 - round_trip(progress, 1.0);
        let top = (8.0 * sway(progress * 5.0 + number as f32 * 0.5)) as i32;
        // Thin lines would get lost in front of so much colour.
        dim(leds, left, top, 32, 24, 0.12);
        draw(leds, KNOT, left, top, false, |_, x, _| hsv(x * 0.02 - progress * 9.0, 0.45, 0.7));
    }
}

fn far_unicorns(leds: &mut Leds, progress: f32) {
    for number in 0..2 {
        let left = number * 128 - 60 - round_trip(progress, 1.0);
        let stride = fract(progress * 28.0 + number as f32 * 0.37);
        // `stride * (1 - stride)` is a parabola, the way everything flies that jumps.
        let top = 1 + (16.0 * stride * (1.0 - stride)) as i32;
        unicorn(leds, left, top, stride, true, rgb(0.5, 0.43, 0.72), 0.72, progress);
    }
}

fn near_unicorns(leds: &mut Leds, progress: f32) {
    for number in 0..2 {
        let wander = (94.0 * sway(progress * 2.0 + number as f32 * 0.38)) as i32;
        let left = number * 128 + wander + round_trip(progress, 2.0);
        let stride = fract(progress * 33.0 + number as f32 * 0.61);
        let top = 6 - (24.0 * stride * (1.0 - stride)) as i32;
        unicorn(leds, left, top, stride, false, rgb(0.95, 0.95, 1.0), 1.0, progress);
    }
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
        // The hue depends on the place in the picture, so a rainbow runs through the mane.
        b'm' => hsv(y * 0.07 - x * 0.03 - progress * 28.0, 1.0, light),
        b'h' => rgb(1.0, 0.7, 0.0) * light,
        b'p' => rgb(1.0, 0.3, 0.55) * light,
        b'w' => coat,
        _ => BLACK,
    });
}

/// Each pulls a rainbow and wanders within its half of the panel.
fn nyan_cats(leds: &mut Leds, progress: f32) {
    const RAINBOW_HUES: [f32; 6] = [0.0, 0.09, 0.18, 0.27, 0.6, 0.73];
    for number in 0..2 {
        let phase = number as f32;
        // Moves in visible steps instead of smoothly, like the original.
        let step = (progress * 84.0) as i32 + number;
        let wander = (87.0 * (1.0 - 0.24 * sway(progress * 3.0 + phase * 0.3))) as i32;
        let left = number * 128 + wander + round_trip(progress, 3.0);
        let top = (11.0 * sway(progress * 4.0 + phase * 0.4)) as i32 + step % 2;

        dim(leds, left - 63, top - 2, 75, 24, 0.3);
        for x in -63..12 {
            // Every other piece of 6 LEDs is one LED higher, and they swap with each step.
            let ripple = ((x + 72) / 6 + step) % 2;
            // 6 stripes in 15 rows, so 2.5 rows for each.
            for y in 0..15 {
                let hue = RAINBOW_HUES[y as usize * 2 / 5];
                put(leds, left + x, top + 1 - ripple + y, hsv(hue, 1.0, 1.0));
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
        // Head and body are separate pictures that bob at different times. It looks livelier.
        let body = if step % 4 < 2 { NYAN_TAIL_UP } else { NYAN_TAIL_DOWN };
        draw(leds, body, left, top, false, colors);
        draw(leds, NYAN_HEAD, left + 21 + step / 2 % 2, top + 5 - (step + 1) / 2 % 2, false, colors);
    }
}

/// Hopping letters along the bottom.
fn slogans(leds: &mut Leds, progress: f32) {
    let scrolled = (progress * 420.0) as i32;
    for (text, start) in [("ALL YOUR LEDS ARE BELONG TO US", 0), ("BE EXCELLENT TO EACH OTHER", 220)] {
        // The second one is already on its way while the first one leaves.
        for left in [start - scrolled, start - scrolled + 420] {
            ribbon(leds, text, left, HEIGHT - 11, |number| {
                let hop = 1.2 * sin((number * 0.15 + progress * 14.0) * TAU);
                (HEIGHT - 9 - floor(hop + 0.5) as i32, TEXT_COLOR)
            });
        }
    }
}

/// Rainbow letters that fly the other way along the top.
fn winke_winke(leds: &mut Leds, progress: f32) {
    let text = "WINKE WINKE";
    let way = WIDTH + 40;
    let left = (progress * 2.0 * way as f32) as i32 % way;
    for left in [left, left - way] {
        ribbon(leds, text, left, 0, |number| {
            let hop = 1.5 * sin((number * 0.18 - progress * 21.0) * TAU);
            (1 + (1.5 + hop) as i32, hsv(number * 0.18 - progress * 14.0, 0.55, 1.0))
        });
    }
}

/// Lucky cats that wave out of step and hop to their own beat.
fn winkekatzen(leds: &mut Leds, progress: f32) {
    for number in 0..3 {
        let phase = number as f32;
        let left = number * WIDTH / 3 + 28 - round_trip(progress, 1.0);
        // Hops at the start of each beat and rests in between: a parabola, cut off where it goes below 0.
        let beat = fract(progress * (9.0 + 2.0 * phase) + phase * 0.3) - 0.5;
        let top = 5 - (4.0 * max(0.0, 1.0 - 9.0 * beat * beat)) as i32;
        let is_paw_up = fract(progress * 28.0 + phase * 0.31) < 0.5;
        let fur = if number % 2 == 0 { WHITE_FUR } else { GOLD_FUR };
        let pose = if is_paw_up { KATZE_PAW_UP } else { KATZE_PAW_DOWN };
        draw(leds, pose, left, top, false, |pixel, x, y| match pixel {
            b'f' => fur,
            b'r' => rgb(0.9, 0.0, 0.05),
            // Bands of light run across the coin, so it looks like metal.
            b'g' => rgb(1.0, 0.68, 0.0) * (0.75 + 0.25 * sin((progress * 28.0 - (x + y) * 0.06) * TAU)),
            b'p' => rgb(1.0, 0.35, 0.45),
            _ => BLACK,
        });
    }
}

/// Small crosses that flash somewhere in a grid.
fn sparkles(leds: &mut Leds, progress: f32) {
    for row in 0..3 {
        for column in 0..22 {
            let luck = |seed: f32| random(column as f32, row as f32, seed);
            let flash = progress * 42.0 + luck(10.0);
            // Each flash is a new number, and that number is a new input for `random`: another place, another colour.
            // `% 42.0` brings back the first ones at the end of the loop.
            let burst = floor(flash) % 42.0;
            if luck(burst) > 0.175 {
                continue;
            }
            let x = column * 12 + 2 + (luck(burst + 100.0) * 8.0) as i32;
            let y = row * 11 + 2 + (luck(burst + 200.0) * 7.0) as i32;
            let color = hsv(luck(burst + 50.0), 0.4, 1.4 * exp(-fract(flash) * 3.0));
            leds.add(x, y, color);
            for away in 1..=3 {
                for (x, y) in [(x - away, y), (x + away, y), (x, y - away), (x, y + away)] {
                    leds.add(x, y, color * (1.0 - 0.3 * away as f32));
                }
            }
        }
    }
}

/// Now and then the picture slips like on an old tube: a tear rolls down, drags the lines around it sideways
/// and shows static and stripes of phosphor.
fn tv_glitch(leds: &mut Leds, progress: f32) {
    let second = progress * 14.0;
    // Each second has its own luck. The tear needs only a part of the second, the rest is a pause.
    let slip = fract(second) * 1.4;
    if slip > 1.0 || random(floor(second), 1.0, 136.0) > 0.4 {
        return;
    }
    let tear = slip * (HEIGHT as f32 + 20.0) - 10.0;
    // Changes 30 times per second, so the static is new in each frame.
    let tick = floor(progress * 420.0);
    for y in 0..HEIGHT {
        // How strong it is in this line: 1 at the tear, 0 from 10 lines on.
        let torn = 1.0 - abs(y as f32 - tear) * 0.1;
        if torn <= 0.0 {
            continue;
        }
        let jitter = (random(y as f32, tick, 2.0) - 0.5) * 8.0 * torn;
        // To the power of three only the lines close to the tear move far.
        let shift = floor(torn * torn * torn * 30.0 + jitter) as i32;
        // A copy, because the line gets overwritten while it is read.
        let line: [Color; WIDTH as usize] = core::array::from_fn(|x| leds.get((x as i32 + shift).rem_euclid(WIDTH), y));
        let line_light = if y % 2 == 0 { 1.0 } else { 0.35 };
        for x in 0..WIDTH {
            // Old tubes have stripes of red, green and blue. Next to the tear they shine through.
            let phosphor = [rgb(1.0, 0.1, 0.2), rgb(0.1, 1.0, 0.3), rgb(0.2, 0.3, 1.0)][x as usize % 3];
            let grain = random((x / 3) as f32, y as f32, tick);
            let snow = if grain < torn * 0.6 { torn * (0.3 + grain) } else { 0.0 };
            let picture = line[x as usize] * (1.0 - torn * (1.0 - line_light));
            leds.set(x, y, picture + phosphor * (torn * line_light * 0.35) + rgb(0.9, 1.0, 1.0) * snow);
        }
    }
}

// Helpers

/// Goes from 1 to 0 and back while `phase` goes up by 1.
fn zigzag(phase: f32) -> f32 {
    abs(2.0 * fract(phase) - 1.0)
}

/// Like `zigzag`, but slows down before it turns around, like something with weight.
fn sway(phase: f32) -> f32 {
    smoothstep(0.0, 1.0, zigzag(phase))
}

/// How far something moved that goes around the panel that many times per loop.
fn round_trip(progress: f32, rounds: f32) -> i32 {
    (progress * rounds * WIDTH as f32) as i32
}

/// What leaves on one side comes back on the other, so nothing needs a second copy at the edge.
/// `rem_euclid` is `%` that stays positive: -1 becomes the last column.
fn put(leds: &mut Leds, x: i32, y: i32, color: Color) {
    leds.set(x.rem_euclid(WIDTH), y, color);
}

/// Draws a picture in which each character stands for a colour, and a dot for nothing.
/// `color` gets the character and its place in the picture.
fn draw(leds: &mut Leds, rows: &[&str], left: i32, top: i32, is_mirrored: bool, color: impl Fn(u8, f32, f32) -> Color) {
    for (y, row) in (0..).zip(rows) {
        for (x, pixel) in (0..).zip(row.bytes()) {
            if pixel != b'.' {
                let column = if is_mirrored { row.len() as i32 - 1 - x } else { x };
                put(leds, left + column, top + y, color(pixel, x as f32, y as f32));
            }
        }
    }
}

/// Darkens what is already there.
fn dim(leds: &mut Leds, left: i32, top: i32, width: i32, height: i32, light: f32) {
    for y in top..top + height {
        for x in left..left + width {
            put(leds, x, y, leds.get(x.rem_euclid(WIDTH), y) * light);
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
