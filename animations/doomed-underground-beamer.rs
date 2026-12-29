//! A cut through the ground: walkers hunt above, and a frog hacks in a cosy bunker of 40C3 below, for a projector.
//! Loops without a jump.
//!
//! Shows how to
//! - run text through an LED display,
//! - walk on three legs, with feet that stay where they stand,
//! - let one thing react to another: the frog looks up and dust falls when a walker is above.

use core::{array::from_fn, f32::consts::TAU, ops::RangeInclusive};

use flickerbug::*;

const WIDTH: i32 = 160;
const HEIGHT: i32 = 90;
/// Match it to the music. The loop always has 80 beats, so it stays seamless.
const BEATS_PER_MINUTE: u32 = 75;
const BEATS: f32 = 80.0;
const LOOP_MS: u32 = BEATS as u32 * 60_000 / BEATS_PER_MINUTE;

const NOTE: &str = "AI SLOPINATED";
const TICKER_TEXT: &str = "WE ARE DOOMED      *      ";
/// How far it runs until it starts again. Longer than the text, so the end of the text is a pause.
const TICKER_PERIOD: i32 = 160;
/// Whole turns in each loop. At 10 it moves by one LED every two frames, which looks smooth.
const TICKER_TURNS: f32 = 10.0;

/// Almost off, so outlines look like gaps between the lit LEDs.
const INK: Color = hex(0x0a0614);

// The colours of 40C3, from https://events.ccc.de/congress/2026/infos/styleguide
const DARK: Color = hex(0x031202);
const PAPER: Color = hex(0xdfeed5);
const GREEN: Color = hex(0x75b54b);
const TEAL: Color = hex(0x13aea3);
const LILAC: Color = hex(0x999fcd);
const PINK: Color = hex(0xeb5d9d);
const ORANGE: Color = hex(0xf28931);
const YELLOW: Color = hex(0xfab93e);

const SKIN: Color = hex(0x62b83c);
const LID: Color = hex(0x3c8430);
const LIPS: Color = hex(0xb4553a);
const HOODIE: Color = hex(0x3a62c8);
const TICKER_LIGHT: Color = hex(0xff0008);
const TICKER_CORE: Color = hex(0xff4a38);
const EYE: Color = hex(0xff2818);
const WOOD: Color = hex(0x9a5a3c);
const METAL: Color = hex(0x6a7090);

const GROUND: i32 = 32;
const ROOM_TOP: i32 = 39;
const ROOM_BOTTOM: i32 = 81;
const ROOM_LEFT: i32 = 12;
const ROOM_RIGHT: i32 = 148;

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    let leds = &mut leds;
    loop {
        // Goes from 0 to 1 and starts again. Everything moves in whole turns per loop, so nobody sees where it starts.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        let walkers = [0.0, 0.5].map(|start| Walker::at(progress, start));
        let danger = walkers.iter().map(Walker::danger).fold(0.0, max);

        // Layer: surface
        sky(leds, 0, GROUND, hex(0x401878), hex(0xff7090));
        fill(leds, &Path::ellipse([76.0, 8.0], 8.0, 8.0), hex(0xffb060));
        glow(leds, [76.0, 8.0], 18.0, hex(0x804020));
        skyline(leds, 0, WIDTH, 14, hex(0x9c3878), 6.0, progress);
        skyline(leds, 0, WIDTH, 21, hex(0x481858), 7.0, progress);
        drone(leds, 3, 2.0, 0.1, progress);
        drone(leds, 9, -3.0, 0.45, progress);
        billboard(leds, 89, 4, progress);
        for walker in &walkers {
            walker.draw(leds);
        }
        drone(leds, 5, 4.0, 0.8, progress);

        // Layer: below the ground
        earth(leds);
        room(leds);
        bed(leds, 34, 58);
        desk(leds);
        small_frog(leds, 66, 50, danger, progress);
        rack(leds, 122, 57, 12, 22, progress);
        shelf(leds);

        // Layer: light, first what falls on things and then what shines itself
        let lamps =
            [([90.0, 48.0], 44.0, hex(0xff3038)), ([42.0, 64.0], 24.0, hex(0xffa050)), ([92.0, 66.0], 20.0, TEAL)];
        light(leds, hex(0x8c84ac), &lamps);
        screens(leds, progress);
        dust(leds, danger, progress);
        ticker(leds, 36, 142, 39, progress);
        leds.text(SMALL, NOTE, 107, 84, PAPER * 0.8);
        leds.show();
    }
}

// The surface

fn sky(leds: &mut Leds, top: i32, bottom: i32, above: Color, below: Color) {
    for y in top..bottom {
        let down = (y - top) as f32 / (bottom - top) as f32;
        rect(leds, 0, y, WIDTH, 1, mix(above, below, down * down));
    }
}

/// Data centres, as far as the eye can see.
fn skyline(leds: &mut Leds, left: i32, right: i32, top: i32, color: Color, seed: f32, progress: f32) {
    let mut x = left - 2;
    let mut number = 0.0;
    while x < right {
        let luck = |other: f32| random(number, seed, other);
        let width = 5 + (luck(1.0) * 7.0) as i32;
        let roof = top + (luck(2.0) * 9.0) as i32;
        rect(leds, x, roof, width, GROUND - roof, color);
        if luck(3.0) > 0.6 {
            rect(leds, x + width / 2, roof - 4, 1, 4, color);
            let is_on = fract(progress * 32.0 + luck(5.0)) < 0.5;
            leds.set(x + width / 2, roof - 5, if is_on { EYE } else { EYE * 0.3 });
        }
        for y in (roof + 2..GROUND).step_by(2) {
            for light_x in (x + 1..x + width - 1).step_by(2) {
                let luck = |other: f32| random(light_x as f32, y as f32, seed + other);
                // Everything here runs through the night, but not all of it at once.
                if luck(0.0) > 0.6 && fract(progress * 3.0 + luck(20.0)) < 0.7 {
                    leds.set(light_x, y, if luck(40.0) > 0.5 { EYE } else { hex(0xffb850) } * 0.75);
                }
            }
        }
        x += width + (luck(4.0) * 2.0) as i32;
        number += 1.0;
    }
}

fn billboard(leds: &mut Leds, x: i32, y: i32, progress: f32) {
    rect(leds, x + 16, y + 15, 3, GROUND - y - 15, INK);
    rect(leds, x - 1, y - 1, 37, 17, INK);
    rect(leds, x, y, 35, 15, hex(0x103858));
    // A bright line runs down the picture, and now and then the picture tears.
    rect(leds, x, y + (fract(progress * 20.0) * 15.0) as i32, 35, 1, hex(0x1c5478));
    let clock = fract(progress * 5.0);
    let tear = if (0.6..0.605).contains(&clock) || (0.615..0.625).contains(&clock) { 2 } else { 0 };
    leds.text(SMALL, "MODEL", x + 8 + tear, y + 1, hex(0xa0f0ff));
    leds.text(SMALL, "CITIZEN", x + 5 - tear, y + 8, hex(0xa0f0ff));
}

/// Flies from one side to the other and back to the start while nobody sees it. `turns` below 0 go to the left.
fn drone(leds: &mut Leds, y: i32, turns: f32, start: f32, progress: f32) {
    let x = (fract(progress * turns + start) * (WIDTH + 14) as f32) as i32 - 7;
    let y = y + whole(1.4 * sin((progress * 12.0 + start) * TAU)) as i32;
    leds.draw(DRONE, x, y, INK);
    let is_on = fract(progress * 64.0 + start) < 0.6;
    leds.set(x + 3, y + 2, if is_on { EYE } else { EYE * 0.4 });
    leds.add(x + 3, y + 3, if is_on { EYE * 0.5 } else { BLACK });
}

/// How far a walker goes in one loop, so it is out of sight when it starts again.
const WALK: f32 = 220.0;
const STEPS: f32 = 11.0;
/// The share of a step that a foot stays on the ground.
const STAND: f32 = 0.7;

struct Walker {
    x: f32,
    /// Counts the steps.
    clock: f32,
}

impl Walker {
    fn at(progress: f32, start: f32) -> Self {
        let way = fract(progress + start);
        Walker { x: 190.0 - way * WALK, clock: way * STEPS }
    }

    /// 1 if the light of the walker is at the hatch.
    fn danger(&self) -> f32 {
        smoothstep(56.0, 50.0, self.x) * smoothstep(24.0, 30.0, self.x)
    }

    fn draw(&self, leds: &mut Leds) {
        let x = whole(self.x);
        let y = 11.0 + whole(0.7 * sin(self.clock * 3.0 * TAU));
        // Its light searches the ground.
        let sweep = 4.0 * sin(self.clock * TAU / 2.0);
        let ground = GROUND as f32;
        let beam = [[x - 1.0, y + 2.0], [x - 21.0 + sweep, ground], [x - 9.0 + sweep, ground]];
        fill(leds, &Path::polygon(&beam), hex(0xff7868));

        for (leg, hip) in [(0.0, 8.0), (1.0, 0.0), (2.0, 4.0)] {
            let step = fract(self.clock + leg / 3.0);
            let reach = WALK / STEPS * STAND / 2.0;
            // On the ground the foot goes back as fast as the body goes ahead, then it swings to the front.
            let (forward, lift) = if step < STAND {
                (lerp(-reach, reach, step / STAND), 0.0)
            } else {
                let swing = (step - STAND) / (1.0 - STAND);
                (lerp(reach, -reach, smoothstep(0.0, 1.0, swing)), 5.0 * sin(swing * TAU / 2.0))
            };
            let foot = [self.x + 4.0 + (hip - 4.0) * 0.8 + forward, ground - lift];
            let knee = [(x + hip + foot[0]) / 2.0 + if hip > 2.0 { 4.0 } else { -4.0 }, y + 10.0 - lift * 0.6];
            line(leds, [x + hip, y + 4.0], knee, 3.0, hex(0x201030));
            line(leds, knee, foot, 2.0, hex(0x201030));
        }

        shape(leds, &Path::ellipse([x + 3.0, y], 9.0, 6.0), hex(0x584878));
        let (left, top) = (x as i32, y as i32);
        rect(leds, left - 3, top - 4, 10, 1, hex(0xc080a0));
        rect(leds, left - 5, top - 1, 9, 4, INK);
        rect(leds, left - 3 + whole(sweep / 3.0) as i32, top, 3, 2, EYE);
        glow(leds, [x - 1.0, y + 1.0], 8.0, EYE * 0.6);
        line(leds, [x + 8.0, y - 5.0], [x + 11.0, y - 9.0], 1.0, INK);
    }
}

// Below the ground

fn earth(leds: &mut Leds) {
    for y in 30..HEIGHT {
        for x in 0..WIDTH {
            let surface = 31 + (noise(x as f32 * 0.12, 0.0, 2.0) * 2.0) as i32;
            if y >= surface {
                let stone = random(floor(x as f32 / 2.0), y as f32, 3.0) > 0.93;
                let color = if y == surface { hex(0x6c4058) } else { hex(0x3c2438) };
                leds.set(x, y, if stone { hex(0x583850) } else { color });
            }
        }
    }
    // What the machines were made from.
    leds.draw(SKULL, 149, 58, hex(0xb69d93));
    leds.draw(BONE, 2, 64, hex(0xb69d93));
}

fn room(leds: &mut Leds) {
    rect(leds, ROOM_LEFT - 4, ROOM_TOP - 4, ROOM_RIGHT - ROOM_LEFT + 8, ROOM_BOTTOM - ROOM_TOP + 7, INK);
    rect(leds, ROOM_LEFT - 3, ROOM_TOP - 3, ROOM_RIGHT - ROOM_LEFT + 6, ROOM_BOTTOM - ROOM_TOP + 5, hex(0x74789c));
    rect(leds, 16, 28, 16, 14, INK);
    rect(leds, 17, 29, 14, 13, hex(0x74789c));
    for y in ROOM_TOP..ROOM_BOTTOM {
        for x in ROOM_LEFT..ROOM_RIGHT {
            let is_joint = (y - ROOM_TOP) % 10 == 9 || (x + (y - ROOM_TOP) / 10 * 9) % 18 == 0;
            leds.set(x, y, if is_joint { hex(0x3c3458) } else { hex(0x4c4470) });
        }
    }
    rect(leds, 20, 31, 8, 11, hex(0x2c2444));
    rect(leds, 15, 27, 18, 2, METAL);
    rect(leds, 22, 25, 4, 2, INK);
    ladder(leds, 20, 31, ROOM_BOTTOM);
    rect(leds, ROOM_LEFT, ROOM_BOTTOM - 2, ROOM_RIGHT - ROOM_LEFT, 2, hex(0x70506c));
}

fn ladder(leds: &mut Leds, x: i32, top: i32, bottom: i32) {
    for y in (top + 1..bottom - 2).step_by(4) {
        rect(leds, x, y, 8, 1, LILAC);
    }
    rect(leds, x, top, 1, bottom - top - 2, LILAC);
    rect(leds, x + 7, top, 1, bottom - top - 2, LILAC);
}

fn bed(leds: &mut Leds, x: i32, y: i32) {
    for left in [x, x + 25] {
        rect(leds, left, y - 3, 2, 24, METAL);
    }
    for (top, blanket) in [(y + 2, PINK), (y + 14, TEAL)] {
        rect(leds, x + 2, top, 23, 2, PAPER);
        rect(leds, x + 10, top - 2, 15, 4, blanket);
        rect(leds, x + 3, top - 2, 5, 2, PAPER);
        rect(leds, x + 2, top + 2, 23, 1, METAL);
    }
}

fn desk(leds: &mut Leds) {
    rect(leds, 86, 69, 33, 2, WOOD * 1.2);
    rect(leds, 88, 71, 2, 8, WOOD * 0.7);
    rect(leds, 115, 71, 2, 8, WOOD * 0.7);
    crt(leds, 90, 56, 21, 13);
    crt(leds, 109, 58, 10, 11);
}

fn crt(leds: &mut Leds, x: i32, y: i32, width: i32, height: i32) {
    rect(leds, x - 1, y - 1, width + 2, height + 2, INK);
    rect(leds, x, y, width, height, hex(0xb0a898));
    rect(leds, x, y + height - 2, width, 2, hex(0x787084));
    rect(leds, x + 2, y + 2, width - 4, height - 6, DARK * 2.0);
    leds.set(x + width - 3, y + height - 2, GREEN);
}

fn rack(leds: &mut Leds, x: i32, y: i32, width: i32, height: i32, progress: f32) {
    rect(leds, x - 1, y - 1, width + 2, height + 1, INK);
    rect(leds, x, y, width, height, hex(0x505880));
    for row in (y + 1..y + height - 2).step_by(4) {
        rect(leds, x + 1, row, width - 2, 3, hex(0x1c1c34));
        for light_x in (x + 2..x + width - 2).step_by(2) {
            let luck = random(light_x as f32, row as f32, 2.0);
            let blinks = 30.0 + floor(random(light_x as f32, row as f32, 3.0) * 60.0);
            if luck > 0.4 && fract(progress * blinks + luck * 7.0) < 0.65 {
                leds.set(light_x, row + 1, if luck > 0.85 { ORANGE } else { GREEN });
            }
        }
    }
}

fn shelf(leds: &mut Leds) {
    rect(leds, 135, 60, 12, 1, WOOD);
    rect(leds, 135, 69, 12, 1, WOOD);
    for (i, color) in [GREEN, ORANGE, GREEN, TEAL].into_iter().enumerate() {
        rect(leds, 136 + i as i32 * 3, 56, 2, 4, color);
        rect(leds, 136 + i as i32 * 3, 65, 2, 4, [PINK, YELLOW, LILAC, ORANGE][i]);
        rect(leds, 136 + i as i32 * 3, 72, 2, 7, hex(0xc87828));
        rect(leds, 136 + i as i32 * 3, 71, 2, 1, PAPER);
    }
}

/// `danger` is 1 if a walker is above: the frog stops typing and looks up.
fn small_frog(leds: &mut Leds, x: i32, y: i32, danger: f32, progress: f32) {
    let is_afraid = danger > 0.5;
    let ms = (progress * LOOP_MS as f32) as u32;
    // Blinks at uneven times, because a regular blink looks like a machine.
    let is_blinking = [1_900, 6_300, 12_800, 13_300, 21_700, 27_000, 35_600, 41_100, 46_900, 53_800, 54_300, 61_000]
        .into_iter()
        .any(|start| (start..start + 160).contains(&ms));
    // The chair
    rect(leds, x - 3, y + 11, 3, 13, hex(0x282440));
    rect(leds, x - 2, y + 22, 15, 2, hex(0x282440));
    rect(leds, x + 5, y + 24, 2, 4, METAL);
    rect(leds, x, y + 28, 12, 1, METAL);
    let (left, top) = (x as f32, y as f32);
    // Legs, body and arm
    line(leds, [left + 7.0, top + 20.0], [left + 17.0, top + 20.5], 4.0, hex(0x443c70));
    line(leds, [left + 17.0, top + 20.5], [left + 17.0, top + 27.0], 3.5, hex(0x443c70));
    rect(leds, x + 16, y + 27, 6, 2, PAPER);
    let body = [[1.0, 11.0], [12.0, 11.0], [15.0, 17.0], [12.0, 22.0], [1.0, 22.0], [-1.0, 16.0]];
    shape(leds, &Path::polygon(&body).map(|[dx, dy]| [left + dx, top + dy]), HOODIE);
    line(leds, [left + 7.0, top + 14.0], [left + 13.0, top + 18.0], 4.6, INK);
    line(leds, [left + 7.0, top + 14.0], [left + 13.0, top + 18.0], 3.0, HOODIE * 1.3);
    line(leds, [left + 13.0, top + 18.0], [left + 21.0, top + 17.5], 2.5, HOODIE * 1.3);
    // Types in bursts, because even a frog has to think.
    let is_typing = !is_afraid && noise(30.0 * sin(progress * TAU), 30.0 * cos(progress * TAU), 0.0) > 0.35;
    let is_down = !is_typing || fract(progress * 400.0) < 0.5;
    rect(leds, x + 21, y + 15 + is_down as i32, 3, 2, SKIN);
    let nod = !is_afraid && fract(progress * BEATS) < 0.4;
    for (row, pixels) in SMALL_FROG.iter().enumerate() {
        let pixels = match row {
            3..6 if is_blinking => SMALL_FROG_BLINK[row - 3],
            3..6 if is_afraid => SMALL_FROG_AFRAID[row - 3],
            _ => pixels,
        };
        for (column, pixel) in pixels.bytes().enumerate() {
            let color = match pixel {
                b'g' => SKIN,
                b'd' => LID,
                b'w' => WHITE,
                b'k' => INK,
                b'r' => LIPS,
                b'y' => YELLOW,
                _ => continue,
            };
            leds.set(x + column as i32, y + row as i32 + nod as i32, color);
        }
    }
}

// Light

/// Dims everything below the ground, and adds coloured light: position, size and colour.
fn light(leds: &mut Leds, base: Color, lamps: &[(Position, f32, Color)]) {
    for i in 0..leds.len() {
        let [x, y] = leds.position(i);
        if y < GROUND as f32 - 1.0 {
            continue;
        }
        let light = lamps.iter().fold(base, |light, &([lamp_x, lamp_y], size, color)| {
            let (from_x, from_y) = ((x - lamp_x) / size, (y - lamp_y) / (size * 0.6));
            light + color * (0.7 / (1.0 + 2.0 * (from_x * from_x + from_y * from_y)))
        });
        let color = leds[i];
        leds[i] = rgb(color.r * light.r, color.g * light.g, color.b * light.b);
    }
}

fn screens(leds: &mut Leds, progress: f32) {
    let flicker = 0.85 + 0.3 * noise(20.0 * sin(progress * TAU), 20.0 * cos(progress * TAU), 0.0);
    glow(leds, [96.0, 62.0], 13.0, GREEN * (0.4 * flicker));
    rect(leds, 92, 58, 16, 7, DARK);
    leds.text(SMALL, "40C3", 93, 59, GREEN);
    // A prompt that fills up, on the small screen
    rect(leds, 111, 60, 6, 5, DARK * 2.0);
    let typed = (fract(progress * 20.0) * 12.0) as i32;
    rect(leds, 111, 61, min(typed as f32, 6.0) as i32, 1, PINK);
    rect(leds, 111, 63, max(typed as f32 - 6.0, 0.0) as i32, 1, PINK);
}

/// Falls from the ceiling while something heavy walks above.
fn dust(leds: &mut Leds, danger: f32, progress: f32) {
    for grain in 0..22 {
        let luck = |seed: f32| random(grain as f32, seed, 8.0);
        let falls = 16.0 + floor(luck(1.0) * 10.0);
        let fall = fract(progress * falls + luck(2.0));
        let x = ROOM_LEFT + 2 + (luck(3.0) * 100.0) as i32;
        let y = ROOM_TOP + (fall * (ROOM_BOTTOM - ROOM_TOP - 3) as f32) as i32;
        leds.add(x, y, hex(0xc0a8b0) * (0.6 * danger * (1.0 - fall)));
    }
}

// The ticker

/// The LED display that hangs in the bunker. `left` and `right` are its first LED and the one after its last.
fn ticker(leds: &mut Leds, left: i32, right: i32, top: i32, progress: f32) {
    rect(leds, left - 2, top - 2, right - left + 4, 13, INK);
    rect(leds, left - 1, top - 1, right - left + 2, 11, METAL * 0.6);
    rect(leds, left, top, right - left, 9, hex(0x260408));
    // A quarter ahead, because rounding would let it stumble if a step fell exactly on a frame.
    let shift = (progress * TICKER_TURNS * TICKER_PERIOD as f32 + 0.25) as i32 % TICKER_PERIOD;
    // The light around the letters comes first, so it never covers them.
    for is_letter in [false, true] {
        for start in [left - shift, left - shift + TICKER_PERIOD] {
            let mut x = start;
            for letter in TICKER_TEXT.bytes() {
                let rows = ticker_letter(letter);
                for (row, pixels) in rows.iter().enumerate() {
                    for (column, _) in pixels.bytes().enumerate().filter(|&(_, pixel)| pixel == b'#') {
                        let (x, y) = (x + column as i32, top + row as i32);
                        if !(left..right).contains(&x) {
                            continue;
                        }
                        if is_letter {
                            leds.set(x, y, TICKER_CORE);
                        } else {
                            redden(leds, x, y);
                        }
                    }
                }
                x += rows.first().map_or(4, |row| row.len() as i32 + 2);
            }
        }
    }
}

fn ticker_letter(letter: u8) -> &'static [&'static str] {
    match letter {
        b'W' => &["#.....#", "#.....#", "#.....#", "#..#..#", "#..#..#", "#..#..#", "#..#..#", "#..#..#", ".##.##."],
        b'E' => &["#####", "#....", "#....", "#....", "####.", "#....", "#....", "#....", "#####"],
        b'A' => &[".####.", "#....#", "#....#", "#....#", "######", "#....#", "#....#", "#....#", "#....#"],
        b'R' => &["#####.", "#....#", "#....#", "#....#", "#####.", "#.#...", "#..#..", "#...#.", "#....#"],
        b'D' => &["####..", "#...#.", "#....#", "#....#", "#....#", "#....#", "#....#", "#...#.", "####.."],
        b'O' => &[".####.", "#....#", "#....#", "#....#", "#....#", "#....#", "#....#", "#....#", ".####."],
        b'M' => &["#.....#", "##...##", "#.#.#.#", "#..#..#", "#..#..#", "#.....#", "#.....#", "#.....#", "#.....#"],
        // A skull
        b'*' => &[
            ".#######.",
            "#########",
            "#..###..#",
            "#..###..#",
            "####.####",
            ".#######.",
            "..#####..",
            "..#.#.#..",
            "..#.#.#..",
        ],
        _ => &[],
    }
}

/// Mixes instead of adding, because red light on a blue wall would turn pink.
fn redden(leds: &mut Leds, x: i32, y: i32) {
    for near_y in y - 7..=y + 7 {
        for near_x in x - 7..=x + 7 {
            let distance = hypot((near_x - x) as f32, (near_y - y) as f32) / 7.0;
            let strength = max(0.0, 1.0 - distance);
            leds.set(near_x, near_y, mix(leds.get(near_x, near_y), TICKER_LIGHT * 0.5, 0.1 * strength * strength));
        }
    }
}

// Drawing. An LED belongs to a shape if its middle does, without soft edges. On a matrix those only look blurred.

const MAX_POINTS: usize = 128;

/// The edge of a shape, as many short lines.
struct Path {
    points: [Position; MAX_POINTS],
    len: usize,
}

impl Path {
    fn polygon(corners: &[Position]) -> Self {
        let mut points = [[0.0; 2]; MAX_POINTS];
        points[..corners.len()].copy_from_slice(corners);
        Path { points, len: corners.len() }
    }

    fn ellipse([x, y]: Position, radius_x: f32, radius_y: f32) -> Self {
        let points: [Position; 32] = from_fn(|i| {
            let angle = i as f32 / 32.0 * TAU;
            [x + radius_x * cos(angle), y + radius_y * sin(angle)]
        });
        Self::polygon(&points)
    }

    fn map(mut self, change: impl Fn(Position) -> Position) -> Self {
        for point in &mut self.points[..self.len] {
            *point = change(*point);
        }
        self
    }

    fn points(&self) -> &[Position] {
        &self.points[..self.len]
    }
}

fn rect(leds: &mut Leds, left: i32, top: i32, width: i32, height: i32, color: Color) {
    for y in top..top + height {
        for x in left..left + width {
            leds.set(x, y, color);
        }
    }
}

fn fill(leds: &mut Leds, path: &Path, color: Color) {
    for y in rows(path.points(), 0.0) {
        for x in columns(path.points(), 0.0) {
            let (middle_x, middle_y) = (x as f32 + 0.5, y as f32 + 0.5);
            // Walks to the left and counts the edges on the way. An odd number means that it started inside.
            let mut is_inside = false;
            let mut from = path.points[path.len - 1];
            for &to in path.points() {
                let is_crossed = (from[1] <= middle_y) != (to[1] <= middle_y);
                if is_crossed && from[0] + (to[0] - from[0]) * (middle_y - from[1]) / (to[1] - from[1]) < middle_x {
                    is_inside = !is_inside;
                }
                from = to;
            }
            if is_inside {
                leds.set(x, y, color);
            }
        }
    }
}

/// Filled, with a dark line around it that sets it apart from what is behind.
fn shape(leds: &mut Leds, path: &Path, color: Color) {
    let mut from = path.points[path.len - 1];
    for &to in path.points() {
        line(leds, from, to, 2.4, INK);
        from = to;
    }
    fill(leds, path, color);
}

fn line(leds: &mut Leds, from: Position, to: Position, width: f32, color: Color) {
    let (along_x, along_y) = (to[0] - from[0], to[1] - from[1]);
    let squared_length = max(along_x * along_x + along_y * along_y, 0.0001);
    for y in rows(&[from, to], width) {
        for x in columns(&[from, to], width) {
            let (from_x, from_y) = (x as f32 + 0.5 - from[0], y as f32 + 0.5 - from[1]);
            let along = clamp((from_x * along_x + from_y * along_y) / squared_length, 0.0, 1.0);
            if hypot(from_x - along * along_x, from_y - along * along_y) <= width / 2.0 {
                leds.set(x, y, color);
            }
        }
    }
}

/// Adds light that gets weaker to all sides.
fn glow(leds: &mut Leds, center: Position, radius: f32, color: Color) {
    for y in rows(&[center], radius) {
        for x in columns(&[center], radius) {
            let (from_x, from_y) = (x as f32 + 0.5 - center[0], y as f32 + 0.5 - center[1]);
            let light = max(0.0, 1.0 - (from_x * from_x + from_y * from_y) / (radius * radius));
            leds.add(x, y, color * (light * light));
        }
    }
}

fn columns(points: &[Position], margin: f32) -> RangeInclusive<i32> {
    span(points, 0, margin)
}

fn rows(points: &[Position], margin: f32) -> RangeInclusive<i32> {
    span(points, 1, margin)
}

/// The LEDs that something with these points can touch.
fn span(points: &[Position], axis: usize, margin: f32) -> RangeInclusive<i32> {
    let along = points.iter().map(|point| point[axis]);
    let (first, last) = (along.clone().fold(f32::MAX, min), along.fold(f32::MIN, max));
    floor(first - margin) as i32..=floor(last + margin) as i32
}

fn whole(value: f32) -> f32 {
    floor(value + 0.5)
}

// Pictures

const DRONE: &[&str] = &["###.###", ".#...#.", ".#####.", "..###.."];

const SKULL: &[&str] = &[".######.", "########", "#..##..#", "#..##..#", "###..###", ".######.", ".#.##.#."];

const BONE: &[&str] = &["#...#", "#####", "#...#"];

const SMALL_FROG: &[&str] = &[
    "...yyyyyyyy.....",
    "..ykkkkkkkkkkk..",
    ".ykgggggkgggggk.",
    ".ygggdddddgddddk",
    "yyygdwwkkdgwwkkk",
    "yyyggwwkkggwwkkk",
    "yyyggggggggggggk",
    "yyyggggggggggggk",
    "kgggrrrrrrrrrrrk",
    "kggrkkkkkkkkkkkk",
    ".kggrrrrrrrrrrk.",
    "..kkgggggggggk..",
    "....kkkkkkkkk...",
];

const SMALL_FROG_BLINK: [&str; 3] = [".ygggdddddgddddk", "yyygdddddggddddk", "yyyggkkkkggkkkkk"];

const SMALL_FROG_AFRAID: [&str; 3] = [".ygggwkkwggwkkwk", "yyyggwkkwggwkkwk", "yyyggwwwwggwwwwk"];
