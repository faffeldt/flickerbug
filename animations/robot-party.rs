use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 12000;
const MESSAGE: &str = "HELLO FROM FLICKERBUG";
const TEXT_COLOR: Color = hex(0x60f0ff);
const ROBOTS: i32 = 5;
const BEATS: f32 = 24.0;
const COLOR_CYCLES: f32 = 3.0;

fn main() {
    let mut leds = panel!(160, 24);
    loop {
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        leds.clear();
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
    // Darker than an LED can show from here on.
    let reach = (snow.size * 4.0) as i32 + 1;
    let flakes = (leds.width as f32 / snow.spacing) as i32 + 1;
    for flake in 0..flakes {
        let flake = flake as f32;
        let phase = random(flake, 1.0, snow.spacing);
        let speed = snow.speed + floor(random(flake, 2.0, snow.spacing) * 3.0);
        let place = flake + 0.3 + 0.4 * random(flake, 3.0, snow.spacing);

        // They start above the panel and end below it.
        let x = place * snow.spacing + snow.sway * sin((progress * 6.0 + phase) * TAU);
        let y = fract(progress * speed + phase) * (leds.height as f32 + 8.0) - 4.0;
        for row in y as i32 - reach..=y as i32 + reach {
            for column in x as i32 - reach..=x as i32 + reach {
                let distance = hypot(column as f32 - x, row as f32 - y) / snow.size;
                let light = exp(-distance * distance) + 0.25 * exp(-distance);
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
            let column = if is_mirrored { 10 - column } else { column };
            match pixel {
                b'#' => leds.set(x + column, y + row, color * (1.0 - 0.05 * row as f32)),
                b'o' => leds.set(x + column, y + row, WHITE),
                _ => {}
            }
        }
    }
}

/// Runs to the right along the top and shines in waves. What is behind it gets darker.
fn text(leds: &mut Leds, progress: f32) {
    let width = text_width(BIG, MESSAGE);
    let left = (progress * (leds.width + width) as f32) as i32 - width;
    for x in 0..leds.width {
        let shine = 0.75 + 0.25 * sin((x as f32 / 24.0 - progress * 12.0) * TAU);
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
