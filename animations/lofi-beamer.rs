//! A fox codes through a rainy night on a large LED matrix, for a projector and an hour of lofi hip hop.
//! Loops without a jump.
//!
//! Shows how to
//! - draw a cartoon from curves that still looks like LEDs,
//! - paint from back to front, so nothing has to be cut out,
//! - light a room with a lamp,
//! - make somebody feel alive: breathing, blinking, nodding to the beat.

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

const RAIN_DROPS: usize = 45;

/// Almost off, so outlines look like gaps between the lit LEDs.
const INK: Color = hex(0x0a0614);
const WALL: Color = hex(0x2c2a5c);
const DESK: Color = hex(0xa0502c);
const WOOD: Color = hex(0x9a4a34);
const CURTAIN: Color = hex(0xb03a5c);
const FUR: Color = hex(0xff7a1c);
const PALE_FUR: Color = hex(0xfff0dc);
const DARK_FUR: Color = hex(0x4a1c30);
const HOODIE: Color = hex(0x8a50e0);
const HEADPHONES: Color = hex(0xffc83c);
const LAPTOP: Color = hex(0x8088b8);
const MUG: Color = hex(0x3890f0);
const POT: Color = hex(0xf0503c);
const LAMP: Color = hex(0x7a60c0);
const LEAVES: Color = hex(0x3cb464);
const CAT: Color = hex(0xffe0b8);
const CAT_PATCH: Color = hex(0xb0644c);
const LAMP_LIGHT: Color = hex(0xffa850);
const SCREEN_LIGHT: Color = hex(0x50a0ff);
const BULBS: [Color; 4] = [hex(0xffa020), hex(0xff4060), hex(0x30e0b0), hex(0x8060ff)];

const DESK_TOP: i32 = 70;
const GLASS_LEFT: i32 = 101;
const GLASS_RIGHT: i32 = 149;
const GLASS_TOP: i32 = 11;
const GLASS_BOTTOM: i32 = 48;

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    let leds = &mut leds;
    loop {
        // Goes from 0 to 1 and starts again. Everything moves in whole turns per loop, so nobody sees where it starts.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;
        let pose = Pose::at(progress);

        // Layer: night outside
        city(leds, progress);
        train(leds, progress);
        rain(leds, progress);

        // Layer: room, the wall covers what sticks out of the window
        wall(leds);
        window(leds);
        shelf(leds);

        // Layer: fox, the desk and the laptop cover the lower part
        fox(leds, &pose, progress);
        desk(leds);

        // Layer: on the desk
        lamp(leds);
        mug(leds);
        laptop(leds);
        cat(leds, &pose, progress);

        // Layer: light, first what falls on things and then what shines itself
        room_light(leds);
        fairy_lights(leds, progress);
        glows(leds, progress);
        steam(leds, progress);
        snores(leds, &pose, progress);
        leds.show();
    }
}

// Outside

fn city(leds: &mut Leds, progress: f32) {
    for y in GLASS_TOP..GLASS_BOTTOM {
        let down = (y - GLASS_TOP) as f32 / (GLASS_BOTTOM - GLASS_TOP) as f32;
        rect(leds, GLASS_LEFT, y, GLASS_RIGHT - GLASS_LEFT, 1, mix(hex(0x141668), hex(0xc048a8), down * down));
    }
    glow(leds, [138.0, 19.0], 13.0, hex(0x40386c));
    leds.draw(MOON, 134, 15, hex(0xfff0c0));

    for (row, color) in [hex(0x4c2888), hex(0x120a34)].into_iter().enumerate() {
        for number in 0..7 {
            let luck = |seed: f32| random(row as f32, number as f32, seed);
            let left = GLASS_LEFT - 3 + number * 8 + row as i32 * 3;
            let top = 27 + row as i32 * 6 + (luck(1.0) * 8.0) as i32;
            let width = 6 + (luck(2.0) * 3.0) as i32;
            rect(leds, left, top, width, GLASS_BOTTOM - top, color);
            for y in (top + 2..GLASS_BOTTOM - 5).step_by(2) {
                for x in (left + 1..left + width - 1).step_by(2) {
                    let luck = |seed: f32| random(x as f32, y as f32, seed);
                    // Everybody goes to bed at their own time, and gets up again before the loop ends.
                    if luck(3.0) < 0.4 && fract(progress + luck(4.0)) < 0.7 {
                        let color = if luck(5.0) < 0.75 { hex(0xffb850) } else { hex(0x60c8f0) };
                        leds.set(x, y, color * (0.5 + 0.4 * row as f32));
                    }
                }
            }
        }
    }
}

fn train(leds: &mut Leds, progress: f32) {
    rect(leds, GLASS_LEFT, 46, GLASS_RIGHT - GLASS_LEFT, 1, INK);
    let left = GLASS_RIGHT + 4 - (fract(progress * 2.0 + 0.8) * 340.0) as i32;
    for car in 0..3 {
        let left = left + car * 15;
        rect(leds, left, 42, 14, 4, hex(0xb04880));
        for window in 0..4 {
            rect(leds, left + 1 + window * 3, 43, 2, 1, hex(0xffe080));
        }
    }
}

fn rain(leds: &mut Leds, progress: f32) {
    for drop in 0..RAIN_DROPS {
        let luck = |seed: f32| random(drop as f32, seed, 6.0);
        // Close drops are faster, longer and brighter.
        let closeness = luck(1.0);
        let falls = floor(50.0 + closeness * 40.0);
        let clock = progress * falls + luck(2.0);
        // Somewhere else for each fall, `%` makes the last one lead to the first one.
        let x = GLASS_LEFT + (random(drop as f32, floor(clock) % falls, 7.0) * 54.0) as i32;
        let y = GLASS_TOP - 5 + (fract(clock) * 45.0) as i32;
        for part in 0..2 + (closeness * 3.0) as i32 {
            leds.add(x - part / 2, y + part, hex(0x7088ff) * (0.2 + 0.35 * closeness));
        }
    }
}

// The room

fn wall(leds: &mut Leds) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let is_glass = (GLASS_LEFT..GLASS_RIGHT).contains(&x) && (GLASS_TOP..GLASS_BOTTOM).contains(&y);
            if !is_glass {
                leds.set(x, y, if x / 5 % 2 == 0 { WALL } else { WALL * 0.85 });
            }
        }
    }
}

fn window(leds: &mut Leds) {
    let (width, height) = (GLASS_RIGHT - GLASS_LEFT, GLASS_BOTTOM - GLASS_TOP);
    rect(leds, GLASS_LEFT, GLASS_TOP - 2, width, 2, WOOD);
    rect(leds, GLASS_LEFT + width / 2 - 1, GLASS_TOP, 2, height, WOOD);
    rect(leds, GLASS_LEFT, GLASS_TOP + 17, width, 2, WOOD);
    rect(leds, GLASS_LEFT - 4, GLASS_BOTTOM, width + 8, 3, WOOD);
    rect(leds, GLASS_LEFT - 4, GLASS_BOTTOM + 3, width + 8, 1, INK);
    for left in [GLASS_LEFT - 7, GLASS_RIGHT - 2] {
        for x in 0..9 {
            // Folds are a wave of light and shadow.
            let fold = [0.55, 0.8, 1.0, 0.7, 0.5, 0.85, 1.0, 0.75, 0.5][x as usize];
            rect(leds, left + x, GLASS_TOP - 3, 1, 44 + x % 4 / 2, CURTAIN * fold);
        }
    }
    rect(leds, GLASS_LEFT - 9, GLASS_TOP - 4, width + 18, 1, HEADPHONES);
}

fn shelf(leds: &mut Leds) {
    let books = [(4, 11, 0xf0503c), (3, 9, 0x30b090), (4, 12, 0xffb030), (3, 10, 0x7a60e0), (3, 8, 0xf07090)];
    let mut x = 5;
    for (width, height, color) in books {
        rect(leds, x, 34 - height, width, height, hex(color));
        rect(leds, x, 36 - height, width, 1, PALE_FUR);
        x += width;
        rect(leds, x, 34 - height, 1, height, INK);
    }
    leds.draw(PLANT, 25, 20, LEAVES);
    rect(leds, 27, 29, 6, 5, POT);
    rect(leds, 26, 28, 8, 2, POT);
    rect(leds, 2, 34, 34, 2, WOOD);
    rect(leds, 2, 36, 34, 1, INK);
}

fn desk(leds: &mut Leds) {
    rect(leds, 0, DESK_TOP, WIDTH, HEIGHT - DESK_TOP, DESK);
    rect(leds, 0, DESK_TOP, WIDTH, 1, DESK * 1.4);
    for (x, y, width) in
        [(3, 85, 16), (30, 87, 22), (58, 84, 14), (84, 86, 26), (97, 74, 8), (126, 86, 20), (148, 76, 9)]
    {
        rect(leds, x, y, width, 1, DESK * 0.75);
    }
}

fn lamp(leds: &mut Leds) {
    fill(leds, &Path::ellipse([13.0, 80.0], 8.0, 2.5), LAMP);
    curve(leds, &[[13.0, 79.0], [6.0, 64.0], [17.0, 50.0]], 2.0, LAMP);
    fill(leds, &Path::polygon(&[[14.0, 48.0], [19.0, 45.0], [31.0, 56.0], [16.0, 58.0]]), hex(0xffa030));
}

fn mug(leds: &mut Leds) {
    rect(leds, 24, 82, 11, 1, DESK * 0.5);
    rect(leds, 24, 73, 9, 9, MUG);
    rect(leds, 24, 73, 9, 1, hex(0x501818));
    rect(leds, 24, 75, 1, 6, MUG * 1.5);
    for (x, y, width, height) in [(33, 75, 2, 1), (35, 76, 1, 3), (33, 79, 2, 1)] {
        rect(leds, x, y, width, height, MUG);
    }
}

fn laptop(leds: &mut Leds) {
    rect(leds, 36, 80, 52, 1, DESK * 0.5);
    let lid = Path::polygon(&[[40.0, 58.0], [84.0, 58.0], [86.0, 78.0], [38.0, 78.0]]);
    shape(leds, &lid, LAPTOP);
    rect(leds, 41, 58, 42, 1, LAPTOP * 1.4);
    rect(leds, 36, 78, 52, 2, LAPTOP * 0.6);
    rect(leds, 74, 61, 6, 4, hex(0x30b090));
    rect(leds, 42, 71, 4, 4, POT);
    leds.draw(FIREFLY_WINGS, 57, 64, WHITE);
    leds.draw(FIREFLY_BODY, 57, 64, INK);
}

// The residents

/// What fox and cat do right now.
struct Pose {
    /// 0 is up, 1 is down, once per beat.
    nod: f32,
    /// How far the eyelids are down: 0.4 is as awake as it gets at this time, 1 is closed.
    lids: f32,
    yawn: f32,
    /// Where the fox looks, from -1 at the lamp to 1 at the cat.
    gaze: f32,
    ear_twitch: f32,
    /// The cat noticed the yawn.
    cat_lids: f32,
}

impl Pose {
    fn at(progress: f32) -> Self {
        let ms = (progress * STORY_MS) as u32;
        let yawn = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (41_000, 0.0, Ease::Smooth),
                (42_300, 1.0, Ease::Smooth),
                (43_600, 0.9, Ease::Smooth),
                (44_600, 0.0, Ease::Hold),
            ],
        );
        let gaze = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (13_000, 0.0, Ease::Smooth),
                (13_300, 1.0, Ease::Hold),
                (16_600, 1.0, Ease::Smooth),
                (16_900, 0.0, Ease::Hold),
                (30_000, 0.0, Ease::Smooth),
                (30_300, -1.0, Ease::Hold),
                (32_400, -1.0, Ease::Smooth),
                (32_700, 0.0, Ease::Hold),
            ],
        );
        let cat_lids = keyed(
            ms,
            &[
                (0, 1.0, Ease::Hold),
                (43_400, 1.0, Ease::Smooth),
                (43_700, 0.35, Ease::Hold),
                (46_800, 0.35, Ease::Smooth),
                (47_800, 1.0, Ease::Hold),
            ],
        );
        // Blinks at uneven times, because a regular blink looks like a machine.
        let blink = [2_100, 6_900, 11_400, 13_100, 19_800, 25_200, 26_000, 34_900, 39_100, 48_300, 53_900, 60_200]
            .into_iter()
            .map(|start| pulse(ms, start, 260))
            .fold(0.0, max);
        // Almost falls asleep once.
        let doze = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (54_500, 0.0, Ease::Smooth),
                (57_600, 1.0, Ease::Smooth),
                (58_500, 1.0, Ease::Smooth),
                (58_800, 0.0, Ease::Hold),
            ],
        );
        let ear_twitch = [8_200, 8_500, 23_000, 37_400, 58_700, 58_950]
            .into_iter()
            .map(|start| pulse(ms, start, 240))
            .fold(0.0, max);
        Pose {
            nod: 0.5 - 0.5 * cos(progress * BEATS * TAU) + doze * 2.5 - yawn,
            lids: lerp(0.4, 1.0, max(blink, max(doze, yawn))),
            yawn,
            gaze,
            ear_twitch,
            cat_lids,
        }
    }
}

/// Goes from 0 to 1 and back within `length`.
fn pulse(ms: u32, start: u32, length: u32) -> f32 {
    if ms < start || ms > start + length { 0.0 } else { sin((ms - start) as f32 / length as f32 * TAU / 2.0) }
}

fn fox(leds: &mut Leds, pose: &Pose, progress: f32) {
    // LEDs cannot move by half of their size, so everything moves in whole ones. That keeps the edges calm.
    let breath = whole(0.7 * sin(progress * 16.0 * TAU));

    // The tail sways, more at the tip than at the root.
    let sway = sin(progress * 10.0 * TAU);
    let swing = |[x, y]: Position| [x + sway * 2.5 * (76.0 - y) / 36.0, y];
    let tail = [[84.0, 76.0], [86.0, 62.0], [86.0, 50.0], [91.0, 40.0], [96.0, 48.0], [97.0, 60.0], [93.0, 76.0]];
    let tail = Path::smooth(&tail).map(swing);
    let tip = [[85.5, 53.0], [86.5, 46.0], [91.0, 40.0], [95.5, 46.0], [96.5, 52.0], [93.0, 50.0], [90.0, 54.0]];
    shape(leds, &tail, FUR);
    fill(leds, &Path::smooth(&tip).map(swing), PALE_FUR);

    // The body
    let body = |[x, y]: Position| [62.0 + x, y - breath];
    let shoulders = [[0.0, 51.0], [12.0, 52.0], [21.0, 56.0], [27.0, 64.0], [29.0, 78.0], [0.0, 80.0]];
    shape(leds, &Path::mirrored(&shoulders).map(body), HOODIE);
    let hood = [[0.0, 49.0], [12.0, 50.0], [16.0, 54.0], [9.0, 57.0], [0.0, 58.0]];
    fill(leds, &Path::mirrored(&hood).map(body), HOODIE * 0.65);

    // The head: made around [0, 0], then it nods and leans as a whole.
    let lean = whole(1.3 * sin(progress * 20.0 * TAU) + pose.gaze);
    let nod = whole(pose.nod * 1.4) - breath;
    let head = |[x, y]: Position| [62.0 + lean + x, 38.0 + nod + y];
    // Things in the middle of the face move a bit further than the rest, so it looks round.
    let (face_x, face_y) = ((62.0 + lean + pose.gaze) as i32, (38.0 + nod) as i32);

    for side in [-1.0, 1.0] {
        let twitch = if side > 0.0 { whole(pose.ear_twitch * 3.0) } else { 0.0 };
        let ear = |[x, y]: Position| head([side * (x + twitch * (-6.0 - y) / 22.0), y]);
        let whole_ear = [[4.0, -10.0], [8.0, -21.0], [15.0, -28.0], [19.0, -18.0], [19.0, -4.0]];
        shape(leds, &Path::smooth(&whole_ear).map(ear), FUR);
        fill(leds, &Path::smooth(&[[8.0, -22.0], [15.0, -29.5], [19.0, -20.0]]).map(ear), DARK_FUR);
        fill(leds, &Path::smooth(&[[9.0, -12.0], [14.0, -22.0], [16.5, -9.0]]).map(ear), hex(0xf0a090));
    }
    let skull =
        [[0.0, -14.0], [9.0, -13.0], [16.0, -8.0], [19.0, 0.0], [22.5, 8.0], [16.0, 11.5], [9.0, 15.0], [0.0, 17.0]];
    shape(leds, &Path::mirrored(&skull).map(head), FUR);
    let cheeks = [[0.0, 1.0], [3.0, 5.0], [9.0, 6.5], [15.0, 4.0], [21.5, 8.0], [16.0, 11.0], [9.0, 14.5], [0.0, 16.5]];
    fill(leds, &Path::mirrored(&cheeks).map(head), PALE_FUR);

    for side in [-1, 1] {
        let x = face_x + side * 9;
        rect(leds, x - 1, face_y - 6 - pose.yawn as i32, 3, 1, PALE_FUR);
        rect(leds, face_x + side * 14 - 1, face_y + 8, 3, 2, hex(0xff9080));
        fox_eye(leds, x, face_y, pose);
    }
    rect(leds, face_x - 2, face_y + 6, 5, 2, INK);
    rect(leds, face_x - 1, face_y + 8, 3, 1, INK);
    if pose.yawn > 0.2 {
        let (middle_x, half) = (face_x as f32 + 0.5, 3.0 * pose.yawn);
        let middle_y = face_y as f32 + 10.0 + half;
        fill(leds, &Path::ellipse([middle_x, middle_y], 1.5 + half * 0.7, half), hex(0x901838));
        fill(leds, &Path::ellipse([middle_x, middle_y + half * 0.5], 2.0, half * 0.4), hex(0xff7088));
    } else {
        leds.draw(SMILE, face_x - 3, face_y + 9, INK);
    }

    // Headphones
    let band = [[-20.5, 0.0], [-18.5, -9.0], [-11.0, -15.5], [0.0, -17.5], [11.0, -15.5], [18.5, -9.0], [20.5, 0.0]];
    curve(leds, &band.map(head), 5.0, INK);
    curve(leds, &band.map(head), 3.0, HEADPHONES);
    for side in [-1.0, 1.0] {
        let cup = [[17.5, -6.0], [23.0, -5.5], [24.5, 1.0], [23.0, 7.0], [17.5, 7.5]];
        shape(leds, &Path::smooth(&cup).map(|[x, y]| head([side * x, y])), HEADPHONES);
        fill(leds, &Path::ellipse([21.0, 1.0], 1.6, 4.0).map(|[x, y]| head([side * x, y])), PALE_FUR);
    }
}

/// `x`, `y` is the middle of the lid of a sleepy eye.
fn fox_eye(leds: &mut Leds, x: i32, y: i32, pose: &Pose) {
    if pose.lids > 0.75 {
        leds.draw(CLOSED_EYE, x - 3, y, INK);
        return;
    }
    rect(leds, x - 3, y - 1, 7, 1, INK);
    rect(leds, x - 2, y, 5, 3, WHITE);
    rect(leds, x - 1, y + 3, 3, 1, WHITE);
    let pupil = x - 1 + whole(pose.gaze) as i32;
    rect(leds, pupil, y, 3, 3, INK);
    leds.set(pupil + 1, y, WHITE);
}

fn cat(leds: &mut Leds, pose: &Pose, progress: f32) {
    // Sleeps: slow breaths that lift the back, while everything stays on the desk.
    let breath = whole(0.5 + 0.5 * sin(progress * 14.0 * TAU));
    rect(leds, 107, 82, 42, 1, DESK * 0.5);
    let body = |[x, y]: Position| [x, if y < 72.0 { y - breath } else { y }];
    let back = [
        [109.0, 80.0],
        [110.0, 70.0],
        [118.0, 63.0],
        [130.0, 61.0],
        [141.0, 65.0],
        [147.0, 73.0],
        [146.0, 81.0],
        [128.0, 82.0],
    ];
    shape(leds, &Path::smooth(&back).map(body), CAT);
    let patch = [[126.0, 61.5], [133.0, 61.5], [140.0, 65.0], [138.0, 69.0], [130.0, 69.0]];
    fill(leds, &Path::smooth(&patch).map(body), CAT_PATCH);
    curve(leds, &[[135.0, 78.0], [135.0, 74.0], [139.0, 71.0], [143.0, 73.0]], 1.0, INK);

    // The tail lies around it, only the tip moves now and then.
    let flick = whole(2.0 * max(0.0, sin(progress * 8.0 * TAU)) * abs(sin(progress * 24.0 * TAU)));
    let tail = [[146.0, 78.0], [140.0, 81.0], [131.0, 81.5], [124.0, 80.0 - flick]];
    curve(leds, &tail, 5.0, INK);
    curve(leds, &tail, 3.0, CAT);
    curve(leds, &tail[2..], 3.0, CAT_PATCH);

    let twitch = pulse((progress * STORY_MS) as u32 % 16_000, 9_000, 300);
    let ears = [
        ([[106.0, 70.0], [106.5 - 2.0 * twitch, 62.0], [112.0, 66.0]], CAT),
        ([[116.0, 66.0], [121.5, 62.0], [122.0, 70.0]], CAT_PATCH),
    ];
    for (ear, color) in ears {
        shape(leds, &Path::polygon(&ear), color);
    }
    let skull = [[0.0, -7.0], [6.0, -6.0], [9.0, 0.0], [7.0, 5.5], [0.0, 7.0]];
    shape(leds, &Path::mirrored(&skull).map(|[x, y]| [114.0 + x, 73.5 + y]), CAT);
    // Only one eye opens, the other one is not worth it.
    if pose.cat_lids < 0.75 {
        rect(leds, 107, 72, 5, 1, INK);
        rect(leds, 108, 73, 3, 2, hex(0x60e080));
        rect(leds, 108, 73, 1, 2, INK);
    } else {
        leds.draw(CLOSED_CAT_EYE, 107, 73, INK);
    }
    leds.draw(CLOSED_CAT_EYE, 116, 73, INK);
    rect(leds, 113, 75, 2, 1, hex(0xff6080));
    leds.draw(CAT_MOUTH, 111, 76, INK);
}

// Light

/// Dim and blue, warm around the lamp, and darker towards the corners.
fn room_light(leds: &mut Leds) {
    for i in 0..leds.len() {
        let [x, y] = leds.position(i);
        let (from_x, from_y) = ((x - 32.0) / 44.0, (y - 60.0) / 34.0);
        let lamp = 1.0 / (1.0 + from_x * from_x + from_y * from_y);
        let (side, down) = (x / WIDTH as f32 - 0.5, y / HEIGHT as f32 - 0.5);
        let corner = 1.0 - 0.8 * (side * side + down * down);
        let light = (hex(0xdcd0f0) + LAMP_LIGHT * (0.7 * lamp)) * corner;
        let color = leds[i];
        leds[i] = rgb(color.r * light.r, color.g * light.g, color.b * light.b);
    }
}

fn fairy_lights(leds: &mut Leds, progress: f32) {
    // Hangs between nails, 40 LEDs apart. A parabola is close enough to a real cable.
    let cable = |x: i32| 1 + (16.0 * fract(x as f32 / 40.0) * (1.0 - fract(x as f32 / 40.0))) as i32;
    for x in 0..WIDTH {
        leds.set(x, cable(x), INK);
    }
    for (bulb, x) in (5..WIDTH).step_by(10).enumerate() {
        let twinkle = 0.6 + 0.4 * sin((progress * 16.0 + random(bulb as f32, 0.0, 9.0)) * TAU);
        let color = BULBS[bulb % BULBS.len()];
        let y = cable(x) + 1;
        glow(leds, [x as f32 + 1.0, y as f32 + 1.0], 6.0, color * (0.45 * twinkle));
        rect(leds, x, y, 2, 2, mix(color, WHITE, 0.25 * twinkle) * (0.4 + 0.6 * twinkle));
    }
}

fn glows(leds: &mut Leds, progress: f32) {
    // The bulb of the lamp, and its light in the air.
    line(leds, [17.0, 58.0], [30.0, 56.5], 1.5, hex(0xfff0a0));
    glow(leds, [25.0, 59.0], 13.0, LAMP_LIGHT * 0.4);

    // The screen shines at the fox from below, and flickers because something moves on it.
    let flicker = 0.8 + 0.4 * noise(20.0 * sin(progress * TAU), 20.0 * cos(progress * TAU), 0.0);
    for y in 40..58 {
        for x in 38..87 {
            let from_x = (x as f32 - 62.0) / 25.0;
            let light = max(0.0, 1.0 - from_x * from_x) * (y - 40) as f32 / 18.0;
            leds.add(x, y, SCREEN_LIGHT * (0.32 * flicker * light));
        }
    }

    // The firefly on the laptop glows with the beat.
    let beat = 0.6 + 0.4 * cos(progress * BEATS * TAU);
    leds.draw(FIREFLY_LIGHT, 57, 64, hex(0xffe040) * (0.5 + 0.5 * beat));
    glow(leds, [62.0, 71.0], 9.0, hex(0xffb030) * (0.6 * beat));
}

fn steam(leds: &mut Leds, progress: f32) {
    for (x, phase) in [(26, 0.0), (30, 0.4)] {
        for y in 60..72 {
            let height = (72 - y) as f32 / 12.0;
            let wave = height * 0.8 - progress * 24.0 + phase;
            let light = (1.0 - height) * (0.6 + 0.4 * sin((wave * 2.0) * TAU));
            leds.add(x + whole(1.4 * sin(wave * TAU)) as i32, y, hex(0xffd8c0) * (0.9 * light));
        }
    }
}

fn snores(leds: &mut Leds, pose: &Pose, progress: f32) {
    for letter in 0..2 {
        let age = fract(progress * 12.0 + letter as f32 / 2.0);
        let light = smoothstep(0.0, 0.2, age) * smoothstep(1.0, 0.6, age) * pose.cat_lids;
        let x = 121 + (age * 7.0 + 1.5 * sin(age * TAU)) as i32;
        let y = 57 - (age * 16.0) as i32;
        for down in 0..5 {
            for right in 0..3 {
                if text_at(SMALL, "Z", right as f32, down as f32) > 0.0 {
                    leds.set(x + right, y + down, mix(leds.get(x + right, y + down), PALE_FUR, light));
                }
            }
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

const MOON: &[&str] = &["..####..", "....###.", ".....###", ".....###", ".....###", "#...####", ".######.", "..####.."];

const PLANT: &[&str] =
    &["....##....", "...###.##.", "##.##.###.", "###.#.##..", ".##.####.#", "..#.##.###", "#.####.##.", "########.."];

const FIREFLY_WINGS: &[&str] =
    &["...........", "...........", ".##.....##.", "####...####", "####...####", ".###...###.", "..##...##.."];

const FIREFLY_BODY: &[&str] = &["...#...#...", "....###....", "....###....", "..........."];

const FIREFLY_LIGHT: &[&str] = &[
    "...........",
    "...........",
    "...........",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    ".....#.....",
];

const SMILE: &[&str] = &["...#...", "#..#..#", ".##.##."];

const CLOSED_EYE: &[&str] = &["#.....#", ".#...#.", "..###.."];

const CLOSED_CAT_EYE: &[&str] = &["#...#", ".###."];

const CAT_MOUTH: &[&str] = &["#..#..#", ".##.##."];
