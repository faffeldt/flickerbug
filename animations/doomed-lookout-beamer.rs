//! A frog hacks in a bunker of 40C3 while a colossus looks for it through the slit, for a projector.
//! Loops without a jump.
//!
//! Shows how to
//! - run text through an LED display,
//! - make LEDs that belong to the picture blink in rainbow colours,
//! - tell a small story with `keyed`: the colossus stares, the frog hides and switches off its lights,
//! - light a room without changing what is outside.

use core::{array::from_fn, f32::consts::TAU, ops::RangeInclusive};

use flickerbug::*;

const WIDTH: i32 = 160;
const HEIGHT: i32 = 90;
/// Match it to the music. The loop always has 80 beats, so it stays seamless.
const BEATS_PER_MINUTE: u32 = 75;
const BEATS: f32 = 80.0;
const LOOP_MS: u32 = BEATS as u32 * 60_000 / BEATS_PER_MINUTE;
/// The times in `Pose` are for a loop this long, another tempo stretches them.
const STORY_MS: f32 = 64_000.0;

const NOTE: &str = "AI SLOPINATED";
const TICKER_TEXT: &str = "WE ARE DOOMED      *      ";
/// How far it runs until it starts again. Longer than the text, so the end of the text is a pause.
const TICKER_PERIOD: i32 = 160;
/// Whole turns in each loop. At 10 it moves by one LED every two frames, which looks smooth.
const TICKER_TURNS: f32 = 10.0;

/// Almost off, so outlines look like gaps between the lit LEDs.
const INK: Color = hex(0x0a0614);

// The colours of 40C3, from https://events.ccc.de/congress/2026/infos/styleguide
const PAPER: Color = hex(0xdfeed5);
const GREEN: Color = hex(0x75b54b);
const TEAL: Color = hex(0x13aea3);
const LILAC: Color = hex(0x999fcd);
const ORANGE: Color = hex(0xf28931);
const YELLOW: Color = hex(0xfab93e);

const SKIN: Color = hex(0x62b83c);
const LID: Color = hex(0x3c8430);
const LIPS: Color = hex(0xb4553a);
const HOODIE: Color = hex(0x2a2a32);
const TICKER_LIGHT: Color = hex(0xff0008);
const TICKER_CORE: Color = hex(0xff4a38);
const EYE: Color = hex(0xff2818);
const WOOD: Color = hex(0x9a5a3c);
const METAL: Color = hex(0x6a7090);

const SLIT_LEFT: i32 = 9;
const SLIT_RIGHT: i32 = 151;
const SLIT_TOP: i32 = 23;
/// Where the slit ends.
const GROUND: i32 = 51;

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    let leds = &mut leds;
    loop {
        // Goes from 0 to 1 and starts again. Everything moves in whole turns per loop, so nobody sees where it starts.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        let pose = Pose::at(progress);

        // Layer: outside
        sky(leds, SLIT_TOP, GROUND, hex(0x8c2068), hex(0xffa040));
        skyline(leds, SLIT_LEFT, SLIT_RIGHT, 34, hex(0xb03c50), 1.0, progress);
        skyline(leds, SLIT_LEFT, SLIT_RIGHT, 40, hex(0x401440), 2.0, progress);
        drone(leds, 27, 2.0, 0.3, progress);
        billboard(leds, 14, 27, progress);
        drone(leds, 30, -3.0, 0.6, progress);
        colossus(leds, &pose, progress);

        // Layer: wall, with a slit in it
        concrete(leds);
        slit(leds);
        pipes(leds);
        rack(leds, 126, 57, 24, 18, progress);
        let outside = Outside::remember(leds);

        // Layer: frog
        frog(leds, &pose);

        // Layer: desk
        table(leds, 73);
        gadgets(leds);
        mug(leds, 41, 74);
        mate(leds, 113, 62);
        mate(leds, 121, 64);
        laptop(leds);

        // Layer: light, first what falls on things and then what shines itself
        let threat = hex(0xff3038) * (0.5 * pose.stare);
        let lamps = [
            ([80.0, 11.0], 70.0, hex(0xff3038)),
            ([22.0, 78.0], 30.0, hex(0xffa050) * pose.power),
            ([80.0, 60.0], 34.0, TEAL * pose.power),
            ([126.0, 45.0], 50.0, threat),
        ];
        light(leds, hex(0x7c78a4), &lamps, &outside);
        screen_light(leds, &pose, progress);
        blinkenlights(leds, pose.power, progress);
        steam(leds, 43, 72, progress);
        ticker(leds, 22, 138, 9, progress);
        note(leds, 107, 1);
        leds.show();
    }
}

/// What everybody does right now.
struct Pose {
    /// 0 is up, 1 is down, once per beat.
    nod: f32,
    /// How far the eyelids are down, 1 is closed.
    lids: f32,
    /// Where the frog looks, from -1 at its lights to 1 at the colossus.
    gaze: f32,
    /// 1 is hidden behind the laptop.
    duck: f32,
    /// Everything that could give the frog away: the screen and its lights.
    power: f32,
    /// The colossus saw something.
    stare: f32,
}

impl Pose {
    fn at(progress: f32) -> Self {
        let ms = (progress * STORY_MS) as u32;
        let stare = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (27_000, 0.0, Ease::Smooth),
                (28_200, 1.0, Ease::Hold),
                (36_500, 1.0, Ease::Smooth),
                (38_000, 0.0, Ease::Hold),
            ],
        );
        let duck = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (29_800, 0.0, Ease::Smooth),
                (30_200, 1.0, Ease::Hold),
                (39_000, 1.0, Ease::Smooth),
                (40_600, 0.0, Ease::Hold),
            ],
        );
        // Off at once, and back with a flicker like every power supply that somebody built at night.
        let is_off = (29_900..40_800).contains(&ms) || (40_900..41_100).contains(&ms) || (41_250..41_500).contains(&ms);
        let gaze = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (11_000, 0.0, Ease::Smooth),
                (11_300, -1.0, Ease::Hold),
                (14_600, -1.0, Ease::Smooth),
                (14_900, 0.0, Ease::Hold),
                (28_900, 0.0, Ease::Smooth),
                (29_100, 1.0, Ease::Hold),
                (34_000, 1.0, Ease::Smooth),
                (34_300, -1.0, Ease::Hold),
                (35_600, -1.0, Ease::Smooth),
                (35_900, 1.0, Ease::Hold),
                (40_000, 1.0, Ease::Smooth),
                (40_300, 0.0, Ease::Hold),
                (52_000, 0.0, Ease::Smooth),
                (52_300, -1.0, Ease::Hold),
                (54_400, -1.0, Ease::Smooth),
                (54_700, 0.0, Ease::Hold),
            ],
        );
        // Blinks at uneven times, because a regular blink looks like a machine.
        let blink = [2_300, 7_100, 11_100, 17_800, 23_000, 23_600, 32_600, 34_100, 43_200, 48_900, 54_500, 60_700]
            .into_iter()
            .map(|start| pulse(ms, start, 260))
            .fold(0.0, max);
        Pose {
            nod: (0.5 - 0.5 * cos(progress * BEATS * TAU)) * (1.0 - duck),
            lids: max(blink, 0.25 * (1.0 - duck)),
            gaze,
            duck,
            power: if is_off { 0.0 } else { 1.0 },
            stare,
        }
    }
}

/// Goes from 0 to 1 and back within `length`.
fn pulse(ms: u32, start: u32, length: u32) -> f32 {
    if ms < start || ms > start + length { 0.0 } else { sin((ms - start) as f32 / length as f32 * TAU / 2.0) }
}

// Outside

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

fn colossus(leds: &mut Leds, pose: &Pose, progress: f32) {
    let x = 130 - whole(5.0 * pose.stare + 1.5 * sin(progress * 3.0 * TAU)) as i32;
    let y = 38 + whole(0.8 * sin(progress * 8.0 * TAU)) as i32;
    let body = hex(0x5c5080);
    let at = |[dx, dy]: Position| [x as f32 + dx, y as f32 + dy];
    let shoulders = [[-28.0, 20.0], [-24.0, 11.0], [-9.0, 7.0], [9.0, 7.0], [24.0, 11.0], [28.0, 20.0]];
    shape(leds, &Path::polygon(&shoulders).map(at), body * 0.8);
    let skull = [[-13.0, 8.0], [-15.0, -3.0], [-10.0, -11.0], [10.0, -11.0], [15.0, -3.0], [13.0, 8.0], [6.0, 12.0]];
    shape(leds, &Path::polygon(&skull).map(at), body);
    rect(leds, x - 9, y - 11, 18, 1, hex(0xc06060));
    rect(leds, x - 12, y - 4, 24, 8, INK);
    for i in 0..5 {
        rect(leds, x - 7 + i * 3, y + 6, 2, 4, INK);
    }
    // The eye wanders until it finds something.
    let look = whole(lerp(7.0 * sin(progress * 7.0 * TAU), -5.0, pose.stare));
    let size = 1.0 + 0.2 * pose.stare;
    fill(leds, &Path::ellipse(at([look, 0.0]), 5.0 * size, 4.0), hex(0x701020));
    fill(leds, &Path::ellipse(at([look, 0.0]), 3.5 * size, 3.5), EYE);
    rect(leds, x + look as i32 - 1, y - 1, 2, 2, hex(0xfff0c0));
    glow(leds, at([look, 0.0]), 15.0 + 7.0 * pose.stare, EYE * (0.6 + 0.4 * pose.stare));
}

/// The picture before the frog, to find out where it covers what is outside.
struct Outside {
    colors: [[Color; (SLIT_RIGHT - SLIT_LEFT) as usize]; (GROUND - SLIT_TOP) as usize],
}

impl Outside {
    fn remember(leds: &Leds) -> Self {
        Outside { colors: from_fn(|y| from_fn(|x| leds.get(SLIT_LEFT + x as i32, SLIT_TOP + y as i32))) }
    }

    fn is_at(&self, x: i32, y: i32, color: Color) -> bool {
        let is_slit = (SLIT_LEFT..SLIT_RIGHT).contains(&x) && (SLIT_TOP..GROUND).contains(&y);
        is_slit && {
            let before = self.colors[(y - SLIT_TOP) as usize][(x - SLIT_LEFT) as usize];
            (before.r, before.g, before.b) == (color.r, color.g, color.b)
        }
    }
}

// The bunker

fn concrete(leds: &mut Leds) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if (SLIT_LEFT..SLIT_RIGHT).contains(&x) && (SLIT_TOP..GROUND).contains(&y) {
                continue;
            }
            let row = y / 18;
            let (from_x, from_y) = ((x + row % 2 * 16) % 32, y % 18);
            let shade = if from_x == 0 || from_y == 0 {
                0.7
            } else if from_y == 3 && (from_x == 3 || from_x == 29) {
                0.55
            } else if random(x as f32, y as f32, 1.0) > 0.97 {
                0.88
            } else {
                1.0
            };
            leds.set(x, y, hex(0x4a4a72) * shade);
        }
    }
}

fn slit(leds: &mut Leds) {
    let (left, width) = (SLIT_LEFT - 3, SLIT_RIGHT - SLIT_LEFT + 6);
    rect(leds, left, SLIT_TOP - 3, width, 3, hex(0x34345a));
    rect(leds, left, SLIT_TOP, 3, GROUND - SLIT_TOP, hex(0x3c3c64));
    rect(leds, SLIT_RIGHT, SLIT_TOP, 3, GROUND - SLIT_TOP, hex(0x3c3c64));
    rect(leds, left, GROUND, width, 3, hex(0x7c7ca4));
    rect(leds, left, GROUND + 3, width, 1, INK);
}

fn pipes(leds: &mut Leds) {
    for (y, color) in [(0, hex(0x9c5c4c)), (3, hex(0x5c7088))] {
        rect(leds, 0, y, WIDTH, 2, color);
        rect(leds, 0, y + 2, WIDTH, 1, INK);
        for x in (12 + y * 5..WIDTH).step_by(44) {
            rect(leds, x, y, 3, 2, color * 1.5);
        }
    }
}

fn table(leds: &mut Leds, top: i32) {
    rect(leds, 0, top, WIDTH, HEIGHT - top, WOOD);
    rect(leds, 0, top, WIDTH, 1, WOOD * 1.4);
    for (x, y, width) in [(3, 87, 16), (30, 88, 22), (84, 87, 26), (126, 86, 20), (148, 78, 9)] {
        rect(leds, x, y, width, 1, WOOD * 0.75);
    }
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

fn mug(leds: &mut Leds, x: i32, y: i32) {
    rect(leds, x - 1, y - 1, 10, 10, INK);
    rect(leds, x, y, 8, 8, LILAC);
    rect(leds, x, y, 8, 1, hex(0x502018));
    rect(leds, x + 2, y + 3, 4, 3, GREEN);
    rect(leds, x + 9, y + 2, 1, 4, LILAC);
}

fn mate(leds: &mut Leds, x: i32, y: i32) {
    rect(leds, x + 1, y - 1, 4, 7, INK);
    rect(leds, x - 1, y + 5, 8, 15, INK);
    rect(leds, x + 2, y, 2, 6, hex(0xd89030));
    rect(leds, x + 2, y, 2, 1, PAPER);
    rect(leds, x, y + 6, 6, 13, hex(0xd89030));
    rect(leds, x, y + 6, 1, 13, hex(0xffc860));
    rect(leds, x, y + 9, 6, 6, hex(0x2848a8));
    rect(leds, x + 2, y + 10, 2, 3, YELLOW);
}

fn laptop(leds: &mut Leds) {
    rect(leds, 53, 83, 54, 1, WOOD * 0.4);
    shape(leds, &Path::polygon(&[[57.0, 59.0], [103.0, 59.0], [105.0, 81.0], [55.0, 81.0]]), hex(0x444c70));
    rect(leds, 58, 59, 44, 1, hex(0x7078a0));
    rect(leds, 53, 81, 54, 2, hex(0x50587c));
    leds.draw(SMALL_LOGO, 71, 61, GREEN);
    leds.text(SMALL, "40C3", 73, 74, GREEN);
}

// The frog

fn frog(leds: &mut Leds, pose: &Pose) {
    // LEDs cannot move by half of their size, so everything moves in whole ones. That keeps the edges calm.
    let sink = whole(9.0 * pose.duck);
    let (x, y) = (80.0 + whole(pose.gaze * 0.8), 41.0 + whole(pose.nod * 1.2) + sink);

    // The body and the hood
    let body = |[dx, dy]: Position| [80.0 + dx, 60.0 + sink * 0.5 + dy];
    let shoulders = [[0.0, -3.0], [14.0, -1.0], [24.0, 4.0], [29.0, 14.0], [31.0, 30.0], [0.0, 32.0]];
    shape(leds, &Path::mirrored(&shoulders).map(body), HOODIE);
    let at = |[dx, dy]: Position| [x + dx, y + dy];
    let hood = [[0.0, -21.0], [13.0, -18.5], [23.0, -9.0], [26.0, 5.0], [23.0, 18.0], [13.0, 24.0], [0.0, 25.0]];
    shape(leds, &Path::mirrored(&hood).map(at), HOODIE);
    let seam = [[-23.0, 10.0], [-22.5, -4.0], [-15.0, -15.0], [0.0, -18.5], [15.0, -15.0], [22.5, -4.0], [23.0, 10.0]];
    curve(leds, &seam.map(at), 1.4, HOODIE * 1.8);
    let inside = [[0.0, -17.0], [12.0, -14.5], [20.0, -6.0], [22.5, 6.0], [19.0, 16.0], [0.0, 21.0]];
    fill(leds, &Path::mirrored(&inside).map(at), HOODIE * 0.35);

    let head = [
        [-14.0, 18.0],
        [-20.0, 9.0],
        [-19.0, -3.0],
        [-14.0, -11.0],
        [-6.0, -14.5],
        [1.0, -13.5],
        [4.5, -10.5],
        [9.0, -13.0],
        [15.0, -12.5],
        [20.0, -8.0],
        [21.0, -2.0],
        [21.5, 6.0],
        [18.0, 14.0],
        [9.0, 19.0],
        [-4.0, 20.0],
    ];
    shape(leds, &Path::smooth(&head).map(at), SKIN);

    // Heavy lids over eyes that bulge
    let lid_y = whole(lerp(-7.0, 1.0, pose.lids));
    for (middle, width) in [(-3.0, 9.5), (13.0, 7.5)] {
        fill(leds, &Path::ellipse(at([middle, -4.0]), width, 7.0), LID);
        fill(leds, &Path::ellipse(at([middle + 0.5, -3.0]), width - 1.5, 5.0), WHITE);
        let pupil = [middle + 1.0 + whole(3.0 * pose.gaze), -2.0];
        fill(leds, &Path::ellipse(at(pupil), 2.7, 2.7), INK);
        let [shine_x, shine_y] = at([pupil[0] + 0.5, pupil[1] - 1.0]);
        leds.set(floor(shine_x) as i32, floor(shine_y) as i32, WHITE);
        let half = |dy: f32| (width - 1.0) * sqrt(max(0.0, 1.0 - pow((dy + 4.0) / 6.5, 2.0)));
        for dy in -10..lid_y as i32 {
            let dy = dy as f32 + 0.5;
            line(leds, at([middle - half(dy), dy]), at([middle + half(dy), dy]), 1.0, LID * 1.15);
        }
        let half = half(lid_y);
        line(leds, at([middle - half, lid_y + 0.5]), at([middle + half, lid_y + 0.5]), 1.2, INK);
    }

    // Nostrils and the big lips, neither up nor down
    for middle in [6.0, 9.0] {
        let [nose_x, nose_y] = at([middle, 4.0]);
        leds.set(floor(nose_x) as i32, floor(nose_y) as i32, LID);
    }
    let lips = [[-13.0, 10.5], [-6.0, 10.5], [3.0, 10.5], [12.0, 10.5], [18.5, 10.5]].map(at);
    curve(leds, &lips, 6.0, LIPS);
    line(leds, lips[0], lips[4], 1.0, INK);
    line(leds, at([-8.0, 8.5]), at([-2.0, 8.5]), 1.0, LIPS * 1.4);
}

// Blinkenlights: a matrix, a ring and a strip on a breadboard, held together by hope

const MATRIX: [i32; 2] = [5, 56];
const MATRIX_SIZE: i32 = 9;
const RING: Position = [32.0, 63.5];
const RING_LEDS: i32 = 12;

fn gadgets(leds: &mut Leds) {
    let [left, top] = MATRIX;
    let size = MATRIX_SIZE * 2 + 1;
    // Props that keep the matrix up, then its board
    line(leds, [left as f32 + 3.0, 74.0], [left as f32 + 1.0, 80.0], 2.0, METAL);
    line(leds, [left as f32 + 16.0, 74.0], [left as f32 + 18.0, 80.0], 2.0, METAL);
    rect(leds, left - 1, top - 1, size + 2, size + 2, INK);
    rect(leds, left, top, size, size, hex(0x262c44));
    // The ring hangs from the slit.
    line(leds, [RING[0], 54.0], [RING[0], 58.0], 1.0, PAPER);
    let edge: [Position; RING_LEDS as usize + 1] = from_fn(|i| ring_led(i as i32));
    curve(leds, &edge, 4.5, INK);
    curve(leds, &edge, 2.8, hex(0x262c44));

    rect(leds, 13, 77, 24, 9, INK);
    rect(leds, 14, 78, 22, 7, PAPER);
    for x in (15..35).step_by(2) {
        leds.set(x, 79, METAL);
        leds.set(x, 83, METAL);
    }
    rect(leds, 18, 80, 9, 3, hex(0x186840));
    rect(leds, 21, 80, 3, 3, INK);
    for (wire, color) in [
        ([[10.0, 75.0], [9.0, 79.0], [15.0, 79.5]], hex(0xf04040)),
        ([[14.0, 75.0], [13.0, 77.0], [17.0, 81.5]], YELLOW),
        ([[31.0, 70.0], [29.0, 75.0], [30.0, 79.5]], hex(0x40a0ff)),
        ([[34.0, 70.0], [37.0, 75.0], [33.0, 81.5]], ORANGE),
        ([[27.0, 81.5], [38.0, 82.0], [39.0, 87.0]], hex(0xf04040)),
    ] {
        curve(leds, &wire, 1.0, color);
    }
    for x in 0..WIDTH {
        rect(leds, x, strip_y(x) - 1, 1, 3, hex(0x262c44));
    }
}

fn ring_led(number: i32) -> Position {
    let angle = number as f32 / RING_LEDS as f32 * TAU;
    [RING[0] + 5.5 * cos(angle), RING[1] + 5.5 * sin(angle)]
}

/// The tape does not stick that well.
fn strip_y(x: i32) -> i32 {
    87 + whole(0.8 * sin(x as f32 * 0.11)) as i32
}

/// `power` is 0 or 1.
fn blinkenlights(leds: &mut Leds, power: f32, progress: f32) {
    let off = hex(0x3c4058);
    let [left, top] = MATRIX;
    let middle = (MATRIX_SIZE - 1) as f32 / 2.0;
    let picture = [None, Some(INVADER), None, Some(HEART)][(progress * 8.0) as usize % 4];
    let beat = 0.5 + 0.5 * cos(progress * BEATS * TAU);
    for row in 0..MATRIX_SIZE {
        for column in 0..MATRIX_SIZE {
            let distance = hypot(column as f32 - middle, row as f32 - middle);
            let color = match picture {
                Some(picture) => {
                    let hue = progress * 16.0 + row as f32 * 0.04;
                    hsv(hue, 0.9, bitmap_at(picture, column as f32, row as f32) * (0.6 + 0.4 * beat))
                }
                None => hsv(distance * 0.12 - progress * 40.0, 0.9, 1.0),
            };
            leds.set(left + 1 + column * 2, top + 1 + row * 2, mix(off, color, power));
        }
    }
    glow(leds, [left as f32 + 9.5, top as f32 + 9.5], 21.0, hsv(progress * 16.0, 0.8, 0.28 * power));

    // A comet runs around the ring.
    for number in 0..RING_LEDS {
        let [x, y] = ring_led(number);
        let tail = fract(number as f32 / RING_LEDS as f32 - progress * 60.0);
        let color = hsv(progress * 9.0 + 0.4, 0.8, 0.12 + tail * tail);
        rect(leds, x as i32, y as i32, 1, 1, mix(off, color, power));
    }
    glow(leds, RING, 12.0, hsv(progress * 9.0 + 0.4, 0.8, 0.3 * power));

    let is_on = fract(progress * 160.0) < 0.5;
    leds.set(19, 81, if is_on { GREEN * power } else { INK });
    leds.set(25, 81, if fract(progress * 97.0) < 0.3 { ORANGE * power } else { INK });

    // The strip lights the edge of the desk: a rainbow with gaps that run the other way.
    for x in (1..WIDTH).step_by(2) {
        let gap = 0.35 + 0.65 * smoothstep(0.2, 0.6, 0.5 + 0.5 * sin((x as f32 / 20.0 + progress * 48.0) * TAU));
        let color = hsv(x as f32 / 80.0 - progress * 12.0, 0.9, gap);
        leds.set(x, strip_y(x), mix(off, color, power));
        for (away, amount) in [(-3, 0.16), (-2, 0.28), (2, 0.28)] {
            leds.add(x, strip_y(x) + away, color * (amount * power));
            leds.add(x - 1, strip_y(x) + away, color * (amount * power));
        }
    }
}

// Light

/// Dims everything except for what is outside, and adds coloured light: position, size and colour.
fn light(leds: &mut Leds, base: Color, lamps: &[(Position, f32, Color)], outside: &Outside) {
    for i in 0..leds.len() {
        let [x, y] = leds.position(i);
        if outside.is_at(x as i32, y as i32, leds[i]) {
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

/// The screen shines at the face from below, and the logo on the other side glows with the beat.
fn screen_light(leds: &mut Leds, pose: &Pose, progress: f32) {
    let flicker = 0.8 + 0.4 * noise(20.0 * sin(progress * TAU), 20.0 * cos(progress * TAU), 0.0);
    for y in 44..58 {
        for x in 54..106 {
            let from_x = (x as f32 - 80.0) / 26.0;
            let down = (y - 44) as f32 / 14.0;
            leds.add(x, y, TEAL * (0.2 * pose.power * flicker * max(0.0, 1.0 - from_x * from_x) * down));
        }
    }
    let beat = 0.6 + 0.4 * cos(progress * BEATS * TAU);
    glow(leds, [80.0, 70.0], 17.0, GREEN * (0.3 * beat * pose.power));
}

fn steam(leds: &mut Leds, x: i32, bottom: i32, progress: f32) {
    for (left, phase) in [(x, 0.0), (x + 4, 0.4)] {
        for y in 0..11 {
            let height = y as f32 / 11.0;
            let wave = height * 0.8 - progress * 24.0 + phase;
            let light = (1.0 - height) * (0.6 + 0.4 * sin(wave * 2.0 * TAU));
            leds.add(left + whole(1.4 * sin(wave * TAU)) as i32, bottom - y, PAPER * (0.5 * light));
        }
    }
}

/// Dims what is behind the text, so it stays readable on the pipes.
fn note(leds: &mut Leds, left: i32, top: i32) {
    for y in top - 1..top + 6 {
        for x in left - 2..left + text_width(SMALL, NOTE) + 2 {
            leds.set(x, y, leds.get(x, y) * 0.4);
        }
    }
    leds.text(SMALL, NOTE, left, top, PAPER);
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
const CURVE_STEPS: usize = 8;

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

    /// A round shape through all of the points.
    fn smooth(through: &[Position]) -> Self {
        let count = through.len();
        let points = from_fn(|i| {
            let at = |offset: usize| through[(i / CURVE_STEPS + offset) % count];
            curve_point([at(count - 1), at(0), at(1), at(2)], (i % CURVE_STEPS) as f32 / CURVE_STEPS as f32)
        });
        Path { points, len: count * CURVE_STEPS }
    }

    /// A round shape with equal sides. Takes the right one, from the top to the bottom, both with an `x` of 0.
    fn mirrored(right: &[Position]) -> Self {
        let mut both = Self::polygon(right);
        for &[x, y] in right[1..right.len() - 1].iter().rev() {
            both.points[both.len] = [-x, y];
            both.len += 1;
        }
        Self::smooth(both.points())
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

/// A Catmull-Rom spline: goes from the second to the third point and uses the other two for the direction.
fn curve_point(near: [Position; 4], amount: f32) -> Position {
    [0, 1].map(|axis| {
        let [before, from, to, after] = near.map(|point| point[axis]);
        let bend = 2.0 * before - 5.0 * from + 4.0 * to - after + (3.0 * (from - to) + after - before) * amount;
        from + 0.5 * amount * (to - before + amount * bend)
    })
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

/// A round line through all of the points.
fn curve(leds: &mut Leds, through: &[Position], width: f32, color: Color) {
    let last = through.len() - 1;
    let mut from = through[0];
    for i in 1..=last * CURVE_STEPS {
        let start = (i - 1) / CURVE_STEPS;
        let near = [start.saturating_sub(1), start, start + 1, (start + 2).min(last)].map(|point| through[point]);
        let to = curve_point(near, (i - start * CURVE_STEPS) as f32 / CURVE_STEPS as f32);
        line(leds, from, to, width, color);
        from = to;
    }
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

const SMALL_LOGO: &[&str] = &[
    "........###........",
    "..#.....###.....#..",
    "...#..#######..#...",
    "....####...####....",
    "..#####.....#####..",
    "#######.....#######",
    "..#####.....#####..",
    "....####...####....",
    "......#######......",
    "........###........",
];

const DRONE: &[&str] = &["###.###", ".#...#.", ".#####.", "..###.."];

const INVADER: &[&str] = &[
    "..#...#..",
    "...#.#...",
    "..#####..",
    ".##.#.##.",
    "#########",
    "#.#####.#",
    "#.#...#.#",
    "...#.#...",
    ".........",
];

const HEART: &[&str] = &[
    ".........",
    ".##...##.",
    "####.####",
    "#########",
    "#########",
    ".#######.",
    "..#####..",
    "...###...",
    "....#....",
];
