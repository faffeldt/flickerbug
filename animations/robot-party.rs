//! Robots that dance in the snow below a running text.
//!
//! Shows how to
//! - animate a character with two pictures and a mirror image,
//! - make snow without remembering a single flake,
//! - keep text readable in front of a busy background.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 12000;
const MESSAGE: &str = "HELLO FROM FLICKERBUG";
const TEXT_COLOR: Color = hex(0x60f0ff);
const ROBOTS: i32 = 5;
/// Steps of the dance per loop. A multiple of 4, because the dance has 4 steps.
const BEATS: f32 = 24.0;
/// How often the robots go through the rainbow per loop. Whole, so the colours fit at the end.
const COLOR_CYCLES: f32 = 3.0;

fn main() {
    let mut leds = panel!(160, 24);
    loop {
        // Goes from 0 to 1 and starts again. Everything below depends only on this, so it always takes LOOP_MS,
        // however many frames the chip manages in that time.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        leds.clear();

        // From back to front. Snow behind and in front of the robots gives depth: far flakes are small, dark and slow,
        // close ones are large, bright and fast.
        snow(&mut leds, progress, Snow { spacing: 5.0, size: 0.6, speed: 3.0, sway: 0.5, color: hex(0x732b4f) });
        robots(&mut leds, progress);
        snow(&mut leds, progress, Snow { spacing: 9.0, size: 1.1, speed: 5.0, sway: 1.0, color: hex(0xff2090) });
        text(&mut leds, progress);
        leds.show();
    }
}

struct Snow {
    /// LEDs from one flake to the next.
    spacing: f32,
    size: f32,
    /// How often a flake falls per loop, some fall once or twice more.
    speed: f32,
    sway: f32,
    color: Color,
}

fn snow(leds: &mut Leds, progress: f32, snow: Snow) {
    // Further away a flake is too dark to see, so do not go through the whole panel for each one.
    let reach = (snow.size * 4.0) as i32 + 1;
    let flakes = (leds.width as f32 / snow.spacing) as i32 + 1;
    for flake in 0..flakes {
        // Each flake gets its own numbers from `random`, always the same ones. So nothing has to be remembered.
        let flake = flake as f32;
        let phase = random(flake, 1.0, snow.spacing);
        // Whole numbers of falls per loop, so each flake ends where it started.
        let speed = snow.speed + floor(random(flake, 2.0, snow.spacing) * 3.0);
        let place = flake + 0.3 + 0.4 * random(flake, 3.0, snow.spacing);

        // They start 4 LEDs above the panel and end 4 below it, so they never pop up or vanish while visible.
        // On the way they sway from side to side.
        let x = place * snow.spacing + snow.sway * sin((progress * 6.0 + phase) * TAU);
        let y = fract(progress * speed + phase) * (leds.height as f32 + 8.0) - 4.0;
        for row in y as i32 - reach..=y as i32 + reach {
            for column in x as i32 - reach..=x as i32 + reach {
                let distance = hypot(column as f32 - x, row as f32 - y) / snow.size;
                // A bright core plus a wide, weak halo looks like something that glows.
                let light = exp(-distance * distance) + 0.25 * exp(-distance);
                // `add`, because the light of flakes that are close to each other adds up.
                leds.add(column, row, snow.color * light);
            }
        }
    }
}

fn robots(leds: &mut Leds, progress: f32) {
    let spacing = leds.width / ROBOTS;
    for robot in 0..ROBOTS {
        let x = robot * spacing + (spacing - 11) / 2;
        let y = leds.height - 14;
        let color = hsv(progress * COLOR_CYCLES + robot as f32 / ROBOTS as f32, 1.0, 1.0);
        // Left, jump, right, jump. Neighbours are one beat apart.
        match ((progress * BEATS) as i32 + robot) % 4 {
            0 => draw_robot(leds, &LEAN, x, y, color, false),
            2 => draw_robot(leds, &LEAN, x, y, color, true),
            _ => draw_robot(leds, &JUMP, x, y - 1, color, false),
        }
    }
}

fn draw_robot(leds: &mut Leds, rows: &[&str], x: i32, y: i32, color: Color, is_mirrored: bool) {
    for (row, pixels) in (0..).zip(rows) {
        for (column, pixel) in (0..).zip(pixels.bytes()) {
            // The robot is 11 wide, so 10 minus the column flips it. One picture is enough for both sides.
            let column = if is_mirrored { 10 - column } else { column };
            match pixel {
                // A bit darker with each row, as if lit from above.
                b'#' => leds.set(x + column, y + row, color * (1.0 - 0.05 * row as f32)),
                b'o' => leds.set(x + column, y + row, WHITE),
                _ => {}
            }
        }
    }
}

/// Runs to the right along the top and shines in waves. What is behind it gets darker, otherwise it would be hard to
/// read in front of snow.
fn text(leds: &mut Leds, progress: f32) {
    let width = text_width(BIG, MESSAGE);
    let left = (progress * (leds.width + width) as f32) as i32 - width;
    for x in 0..leds.width {
        let shine = 0.75 + 0.25 * sin((x as f32 / 24.0 - progress * 12.0) * TAU);
        // `leds.text` writes in one colour. Here each column has its own light, so ask for each LED if it is lit.
        for y in 0..8 {
            let is_lit = text_at(BIG, MESSAGE, (x - left) as f32, (y - 1) as f32) > 0.0;
            let color = if is_lit { TEXT_COLOR * shine } else { leds.get(x, y) * 0.4 };
            leds.set(x, y, color);
        }
    }
}

const JUMP: [&str; 13] = [
    ".....#.....",
    "...#####...",
    "...#o#o#...",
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

const LEAN: [&str; 14] = [
    ".....#.....",
    "...#####...",
    "...#o#o#...",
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
