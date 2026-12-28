//! A fox codes through a rainy night, for a projector and an hour of lofi hip hop. Loops without a jump.
//!
//! Shows how to
//! - draw smooth cartoons from curves instead of pixels,
//! - paint what never changes only once and keep it,
//! - light a room with a lamp,
//! - make somebody feel alive: breathing, blinking, nodding to the beat.

use core::{
    array::from_fn,
    f32::consts::TAU,
    sync::atomic::{AtomicU32, Ordering::Relaxed},
};

use flickerbug::*;

const WIDTH: i32 = 1280;
const HEIGHT: i32 = 720;
/// Match it to the music. The loop always has 80 beats, so it stays seamless.
const BEATS_PER_MINUTE: u32 = 75;
const BEATS: f32 = 80.0;
const LOOP_MS: u32 = BEATS as u32 * 60_000 / BEATS_PER_MINUTE;

/// The times in `Pose` are for a loop this long, another tempo stretches them.
const STORY_MS: f32 = 64_000.0;

const PANEL_TEXT: &str = "JUST ONE MORE FRAME";
const NOTE_TEXT: [&str; 2] = ["TODO:", "SLEEP"];
const RAIN_DROPS: usize = 110;
const GRAIN: f32 = 0.035;

const INK: Color = hex(0x241a35);
const WALL: Color = hex(0x4b5689);
const DESK: Color = hex(0xb0694a);
const WOOD: Color = hex(0x9a5a48);
const CURTAIN: Color = hex(0xb85c72);
const FUR: Color = hex(0xf28a3c);
const PALE_FUR: Color = hex(0xfff0dc);
const DARK_FUR: Color = hex(0x553040);
const HOODIE: Color = hex(0x9670d0);
const HEADPHONES: Color = hex(0xf4c95d);
const CAT: Color = hex(0xf2dcc0);
const CAT_PATCH: Color = hex(0xa8786a);
const LAMP_LIGHT: Color = hex(0xffb060);
const SCREEN_LIGHT: Color = hex(0x70b8ff);
const BULBS: [Color; 4] = [hex(0xffb347), hex(0xff6f7d), hex(0x6fe0c8), hex(0xa890ff)];

const OUTLINE: f32 = 4.0;
const DESK_TOP: i32 = 565;
const GLASS: Area = Area { left: 820, top: 78, right: 1190, bottom: 430 };
const EVERYWHERE: Area = Area { left: 0, top: 0, right: WIDTH, bottom: HEIGHT };
const BEHIND_DESK: Area = Area { bottom: DESK_TOP, ..EVERYWHERE };
const LAMP: Position = [232.0, 440.0];

/// The room without anything that moves. With 921,600 LEDs it takes too long to paint it for each frame.
/// Atomics, because Rust allows to change a `static` only like this without `unsafe`.
static ROOM: [AtomicU32; (WIDTH * HEIGHT) as usize] = [const { AtomicU32::new(0) }; (WIDTH * HEIGHT) as usize];

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    paint_city(&mut Canvas { leds: &mut leds, area: GLASS, is_lit: false });
    paint_room(&mut Canvas { leds: &mut leds, area: EVERYWHERE, is_lit: true });
    for (i, kept) in ROOM.iter().enumerate() {
        kept.store(pack(leds[i]), Relaxed);
    }

    loop {
        // Goes from 0 to 1 and starts again. Everything moves in whole turns per loop, so nobody sees where it starts.
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;

        // Layer: room
        for (i, kept) in ROOM.iter().enumerate() {
            leds[i] = unpack(kept.load(Relaxed));
        }

        // Layer: night outside
        let outside = &mut Canvas { leds: &mut leds, area: GLASS, is_lit: false };
        city_lights(outside, progress);
        train(outside, progress);
        rain(outside, progress);
        window_bars(&mut Canvas { leds: &mut leds, area: GLASS, is_lit: true });

        // Layer: things that glow on the wall
        let glowing = &mut Canvas { leds: &mut leds, area: EVERYWHERE, is_lit: false };
        fairy_lights(glowing, progress);
        led_panel(glowing, progress);

        // Layer: fox, the desk hides the lower part
        let pose = Pose::at(progress);
        fox(&mut Canvas { leds: &mut leds, area: BEHIND_DESK, is_lit: true }, &pose, progress);

        // Layer: on the desk
        let desk = &mut Canvas { leds: &mut leds, area: EVERYWHERE, is_lit: true };
        laptop(desk, progress);
        bottle(desk);
        cat(desk, &pose, progress);
        steam(&mut leds, progress);

        // Layer: film grain
        film_grain(&mut leds, ms);
        leds.show();
    }
}

// The part that never changes

fn paint_city(canvas: &mut Canvas) {
    for y in GLASS.top..GLASS.bottom {
        let down = (y - GLASS.top) as f32 / (GLASS.bottom - GLASS.top) as f32;
        let sky = mix(hex(0x1b1c4e), hex(0x7a4a8c), down * down);
        for x in GLASS.left..GLASS.right {
            canvas.leds.set(x, y, sky);
        }
    }
    canvas.glow([1105.0, 145.0], 130.0, hex(0x6a6090));
    // Along the outer edge of the moon, and back along a flatter one.
    let crescent: [Position; 48] = from_fn(|i| {
        let angle = if i < 24 { i as f32 / 24.0 } else { (48 - i) as f32 / 24.0 } * TAU / 2.0;
        let depth = if i < 24 { 28.0 } else { 12.0 };
        [depth * sin(angle), -28.0 * cos(angle)]
    });
    let moon = Path::polygon(&crescent).turned([0.0, 0.0], 0.5).map(|[x, y]| [1095.0 + x, 145.0 + y]);
    canvas.fill(&moon, hex(0xfff0cc));

    for (row, color) in [hex(0x4c3a7c), hex(0x2f2860)].into_iter().enumerate() {
        for number in 0..HOUSES {
            let [left, top, width] = house(row, number);
            canvas.fill(&Path::rect(left, top, width, 400.0), color);
        }
    }
    canvas.fill(&Path::rect(800.0, 404.0, 420.0, 7.0), hex(0x1c183f));
    for pillar in 0..6 {
        canvas.fill(&Path::rect(835.0 + pillar as f32 * 72.0, 404.0, 9.0, 40.0), hex(0x1c183f));
    }
}

const HOUSES: usize = 9;

/// Left, top and width. The front row is lower than the one behind it.
fn house(row: usize, number: usize) -> [f32; 3] {
    let luck = |seed: f32| random(row as f32, number as f32, seed);
    let left = 805.0 + number as f32 * 44.0 + row as f32 * 14.0;
    [left, 255.0 + row as f32 * 50.0 + floor(luck(1.0) * 75.0), 34.0 + floor(luck(2.0) * 14.0)]
}

fn paint_room(canvas: &mut Canvas) {
    // The wall, around the glass.
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if !GLASS.contains(x, y) {
                let stripe = if x / 32 % 2 == 0 { 1.0 } else { 0.94 };
                canvas.blend(x, y, WALL * stripe, 1.0);
            }
        }
    }

    // The window
    let (left, top) = (GLASS.left as f32, GLASS.top as f32);
    let (right, bottom) = (GLASS.right as f32, GLASS.bottom as f32);
    for (x, y, width, height) in [
        (left - 14.0, top - 14.0, 398.0, 14.0),
        (left - 14.0, top, 14.0, bottom - top),
        (right, top, 14.0, bottom - top),
    ] {
        canvas.fill(&Path::rect(x, y, width, height), WOOD);
    }
    canvas.line(&[[left, top], [right, top], [right, bottom], [left, bottom], [left, top]], OUTLINE, INK);
    canvas.shape(&Path::rect(left - 34.0, bottom, right - left + 68.0, 20.0), WOOD);
    for (edge, side) in [(left + 6.0, -1.0), (right - 6.0, 1.0)] {
        let across = |x: f32, y: f32| [edge + side * x, y];
        canvas.shape(
            &Path::smooth(&[
                across(0.0, 50.0),
                across(4.0, 180.0),
                across(20.0, 330.0),
                across(2.0, 474.0),
                across(40.0, 480.0),
                across(82.0, 472.0),
                across(66.0, 330.0),
                across(76.0, 180.0),
                across(76.0, 50.0),
            ]),
            CURTAIN,
        );
        for fold in [24.0, 42.0, 60.0] {
            canvas.curve(&[across(fold, 62.0), across(fold + 6.0, 270.0), across(fold, 460.0)], 3.0, CURTAIN * 0.65);
        }
    }
    canvas.line(&[[715.0, 52.0], [1272.0, 52.0]], 13.0, INK);
    canvas.line(&[[715.0, 52.0], [1272.0, 52.0]], 6.0, HEADPHONES);

    // A note
    canvas.shape(&Path::polygon(&[[636.0, 92.0], [728.0, 86.0], [733.0, 166.0], [641.0, 172.0]]), hex(0xffe08a));
    for (row, text) in NOTE_TEXT.iter().enumerate() {
        canvas.text(text, [650.0, 102.0 + row as f32 * 31.0], 2.4, hex(0x9a3b52));
    }

    // The shelf
    canvas.shape(&Path::rect(38.0, 318.0, 290.0, 16.0), WOOD);
    let books = [
        (24.0, 78.0, 0xe2705e),
        (18.0, 64.0, 0x5fb3a1),
        (28.0, 86.0, 0xf0b95a),
        (20.0, 70.0, 0x8a78c8),
        (24.0, 60.0, 0xe59a9a),
    ];
    let mut x = 64.0;
    for (width, height, color) in books {
        canvas.shape(&Path::rect(x, 318.0 - height, width, height), hex(color));
        canvas.line(&[[x + 5.0, 332.0 - height], [x + width - 5.0, 332.0 - height]], 4.0, PALE_FUR);
        x += width + 1.0;
    }
    for (tip_x, tip_y) in [(212.0, 262.0), (238.0, 238.0), (268.0, 236.0), (298.0, 264.0), (310.0, 296.0)] {
        leaf(canvas, [258.0, 290.0], [tip_x, tip_y]);
    }
    canvas.shape(&Path::polygon(&[[234.0, 280.0], [284.0, 280.0], [277.0, 318.0], [241.0, 318.0]]), hex(0xd9775a));

    // The desk
    let desk_top = DESK_TOP as f32;
    canvas.fill(&Path::rect(0.0, desk_top, WIDTH as f32, HEIGHT as f32 - desk_top), DESK);
    canvas.line(&[[0.0, desk_top], [WIDTH as f32, desk_top]], OUTLINE, INK);
    for grain in 0..26 {
        let luck = |seed: f32| random(grain as f32, seed, 5.0);
        let (x, y) = (luck(1.0) * 1280.0, desk_top + 14.0 + luck(2.0) * 135.0);
        canvas.line(&[[x, y], [x + 40.0 + luck(3.0) * 150.0, y]], 2.0, DESK * 0.84);
    }

    // The lamp
    canvas.shadow([130.0, 632.0], 88.0, 16.0);
    canvas.shape(&Path::ellipse([122.0, 620.0], 62.0, 17.0), hex(0x7e6bb0));
    canvas.tube(&[[122.0, 616.0], [74.0, 492.0], [152.0, 398.0]], 9.0, hex(0x7e6bb0));
    canvas.shape(&Path::ellipse([197.0, 440.0], 57.0, 13.0).turned([197.0, 440.0], 0.42), hex(0xfff3b8));
    canvas.shape(
        &Path::polygon(&[[143.0, 384.0], [177.0, 372.0], [254.0, 464.0], [197.0, 450.0], [143.0, 418.0]]),
        hex(0xf2a043),
    );
    canvas.glow([212.0, 456.0], 90.0, LAMP_LIGHT * 0.45);

    // The mug
    canvas.shadow([284.0, 668.0], 60.0, 12.0);
    canvas.tube(&[[308.0, 620.0], [334.0, 618.0], [334.0, 648.0], [306.0, 652.0]], 8.0, hex(0xe2705e));
    canvas.shape(
        &Path::smooth(&[
            [238.0, 606.0],
            [310.0, 606.0],
            [310.0, 640.0],
            [298.0, 668.0],
            [250.0, 668.0],
            [238.0, 640.0],
        ]),
        hex(0xe2705e),
    );
    canvas.shape(&Path::ellipse([274.0, 604.0], 37.0, 10.0), hex(0x5a3030));

    // Cables and a strip of LEDs for tomorrow
    canvas.curve(&[[640.0, 640.0], [700.0, 690.0], [790.0, 676.0], [842.0, 690.0]], 5.0, INK);
    canvas.line(&[[842.0, 690.0], [1090.0, 680.0]], 21.0, INK);
    canvas.line(&[[842.0, 690.0], [1090.0, 680.0]], 14.0, PALE_FUR);
}

fn leaf(canvas: &mut Canvas, [x, y]: Position, tip: Position) {
    let (along_x, along_y) = (tip[0] - x, tip[1] - y);
    let side = |way: f32| [x + along_x * 0.6 - along_y * 0.22 * way, y + along_y * 0.6 + along_x * 0.22 * way];
    canvas.shape(&Path::smooth(&[[x, y], side(1.0), tip, side(-1.0)]), hex(0x5fae72));
}

// Outside

fn city_lights(canvas: &mut Canvas, progress: f32) {
    for row in 0..2 {
        for number in 0..HOUSES {
            let [left, top, width] = house(row, number);
            for floor_number in 0..9 {
                for column in 0..(width as usize - 6) / 10 {
                    let luck =
                        |seed: f32| random((row * HOUSES + number) as f32, (floor_number * 9 + column) as f32, seed);
                    // Everybody goes to bed at their own time, and gets up again before the loop ends.
                    let is_awake = fract(progress + luck(3.0)) < 0.7;
                    if luck(4.0) > 0.42 || !is_awake {
                        continue;
                    }
                    let place = [left + 6.0 + column as f32 * 10.0, top + 9.0 + floor_number as f32 * 15.0];
                    // The houses in front hide the ones behind.
                    let is_hidden = row == 0
                        && (0..HOUSES).any(|front| {
                            let [left, top, width] = house(1, front);
                            place[1] + 7.0 > top && place[0] + 5.0 > left && place[0] < left + width
                        });
                    if !is_hidden && place[1] < 394.0 {
                        let color = if luck(5.0) < 0.75 { hex(0xffc470) } else { hex(0x86c8e8) };
                        canvas.fill(&Path::rect(place[0], place[1], 5.0, 7.0), color * (0.55 + 0.35 * row as f32));
                    }
                }
            }
        }
    }
}

/// The last train, and later the first one.
fn train(canvas: &mut Canvas, progress: f32) {
    let left = 1240.0 - fract(progress * 2.0 + 0.8) * 2600.0;
    for car in 0..3 {
        let left = left + car as f32 * 112.0;
        canvas.fill(&Path::rect(left, 378.0, 108.0, 25.0), hex(0x8c5a88));
        for window in 0..6 {
            canvas.fill(&Path::rect(left + 7.0 + window as f32 * 16.5, 383.0, 11.0, 10.0), hex(0xffdc90));
        }
    }
}

fn rain(canvas: &mut Canvas, progress: f32) {
    let height = (GLASS.bottom - GLASS.top) as f32 + 60.0;
    let width = (GLASS.right - GLASS.left) as f32 + 60.0;
    for drop in 0..RAIN_DROPS {
        let luck = |seed: f32| random(drop as f32, seed, 6.0);
        // Close drops are faster, longer and brighter.
        let closeness = luck(1.0);
        let falls = floor(55.0 + closeness * 45.0);
        let clock = progress * falls + luck(2.0);
        // Somewhere else for each fall, `%` makes the last one lead to the first one.
        let x = GLASS.left as f32 + random(drop as f32, floor(clock) % falls, 7.0) * width;
        let y = GLASS.top as f32 - 40.0 + fract(clock) * height;
        let length = 12.0 + closeness * 22.0;
        let light = 0.12 + closeness * 0.25;
        canvas.stroke([x, y], [x - length * 0.2, y + length], 1.6, hex(0xb8c8ff), light);
    }

    // Drops that run down the glass: they stick, then slide a bit.
    for drop in 0..22 {
        let luck = |seed: f32| random(drop as f32, seed, 8.0);
        let steps = (progress * floor(1.0 + luck(1.0) * 3.0) + luck(2.0)) * 12.0;
        let slid = (floor(steps) + smoothstep(0.6, 1.0, fract(steps))) / 12.0;
        let x = GLASS.left as f32 + 8.0 + luck(3.0) * 354.0;
        let y = GLASS.top as f32 - 20.0 + fract(slid) * 400.0;
        canvas.stroke([x, y - 22.0], [x, y], 1.5, hex(0xb8c8ff), 0.16);
        canvas.fill(&Path::ellipse([x, y], 2.6, 3.8), hex(0xa4acdc));
    }
}

fn window_bars(canvas: &mut Canvas) {
    let (middle_x, middle_y) = (1005.0, 236.0);
    let bars = [[[middle_x, 60.0], [middle_x, 450.0]], [[800.0, middle_y], [1210.0, middle_y]]];
    for (width, color) in [(17.0, INK), (10.0, WOOD)] {
        for bar in &bars {
            canvas.line(bar, width, color);
        }
    }
}

// On the wall

fn fairy_lights(canvas: &mut Canvas, progress: f32) {
    // Hangs between nails, 256 LEDs apart. A parabola is close enough to a real cable.
    let cable = |x: f32| {
        let along = fract(x / 256.0);
        [x, 12.0 + 96.0 * along * (1.0 - along)]
    };
    let points: [Position; 65] = from_fn(|i| cable(i as f32 * 20.0));
    canvas.line(&points, 3.0, INK);
    for bulb in 0..20 {
        let [x, y] = cable(32.0 + bulb as f32 * 64.0);
        let twinkle = 0.65 + 0.35 * sin((progress * 16.0 + random(bulb as f32, 0.0, 9.0)) * TAU);
        let color = BULBS[bulb % BULBS.len()];
        canvas.glow([x, y + 9.0], 46.0, color * (0.4 * twinkle));
        canvas.fill(&Path::ellipse([x, y + 9.0], 7.5, 10.0), INK);
        canvas.fill(&Path::ellipse([x, y + 9.0], 5.0, 7.5), mix(color, WHITE, 0.3) * (0.5 + 0.5 * twinkle));
    }
}

/// What the fox works on: 28 × 11 LEDs with a running text and an equalizer in turn.
fn led_panel(canvas: &mut Canvas, progress: f32) {
    const COLUMNS: i32 = 28;
    const ROWS: i32 = 11;
    let pitch = 9.0;
    let (left, top) = (56.0, 92.0);
    canvas.shape(
        &Path::rect(left - 12.0, top - 12.0, COLUMNS as f32 * pitch + 15.0, ROWS as f32 * pitch + 15.0),
        hex(0x17132a),
    );

    let part = fract(progress * 4.0);
    let way = (COLUMNS + text_width(BIG, PANEL_TEXT)) as f32;
    let scrolled = floor(part / 0.6 * way) - COLUMNS as f32;
    let beat = progress * BEATS;
    for column in 0..COLUMNS {
        let band = (column / 2) as f32;
        let dance = 0.5 + 0.5 * sin((progress * (24.0 + floor(random(band, 1.0, 3.0) * 40.0)) + band * 0.3) * TAU);
        let kick = 1.0 - fract(beat);
        let volume = 1.0 + dance * 5.5 + kick * 3.5;
        for row in 0..ROWS {
            let (x, y) = (column as f32, row as f32);
            let hue = x * 0.018 + progress * 4.0;
            let light = if part < 0.6 {
                text_at(BIG, PANEL_TEXT, x + scrolled, y - 2.0)
            } else if (ROWS - row) as f32 <= volume {
                0.85
            } else {
                0.0
            };
            let color = mix(hex(0x2c2645), hsv(hue, 0.55, 1.0), light);
            canvas.dot([left + x * pitch, top + y * pitch], 3.4, color);
        }
    }
    canvas.glow([left + 125.0, top + 50.0], 210.0, hsv(progress * 4.0 + 0.2, 0.5, 0.09));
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

fn fox(canvas: &mut Canvas, pose: &Pose, progress: f32) {
    const X: f32 = 500.0;
    let breath = sin(progress * 16.0 * TAU);

    // The tail sways, more at the tip than at the root.
    let sway = sin(progress * 10.0 * TAU);
    let swing = |[x, y]: Position| {
        let height = (600.0 - y) / 250.0;
        [x + sway * 15.0 * height * height, y]
    };
    let tail = Path::smooth(&[
        [630.0, 600.0],
        [668.0, 520.0],
        [662.0, 440.0],
        [690.0, 372.0],
        [732.0, 338.0],
        [752.0, 400.0],
        [754.0, 480.0],
        [724.0, 560.0],
        [690.0, 610.0],
    ]);
    let tip = Path::smooth(&[
        [665.0, 432.0],
        [690.0, 372.0],
        [732.0, 338.0],
        [749.0, 385.0],
        [753.0, 430.0],
        [734.0, 420.0],
        [718.0, 438.0],
        [698.0, 418.0],
        [682.0, 440.0],
    ]);
    let tail = tail.map(swing);
    canvas.fill(&tail, FUR);
    canvas.fill(&tip.map(swing), PALE_FUR);
    canvas.outline(&tail);

    // The body
    let lift = -2.5 * breath;
    let body = |x: f32, y: f32| [X + x, y + lift * (600.0 - y) / 180.0];
    canvas.shape(
        &Path::mirrored(&[[0.0, 392.0], [70.0, 398.0], [132.0, 430.0], [172.0, 492.0], [192.0, 570.0], [196.0, 640.0]])
            .map(|[x, y]| body(x, y)),
        HOODIE,
    );
    for side in [-1.0, 1.0] {
        canvas.curve(&[body(side * 134.0, 490.0), body(side * 146.0, 530.0), body(side * 146.0, 580.0)], 3.5, INK);
    }
    canvas.shape(
        &Path::mirrored(&[[0.0, 384.0], [66.0, 384.0], [92.0, 406.0], [58.0, 430.0], [0.0, 438.0]])
            .map(|[x, y]| body(x, y)),
        HOODIE * 0.86,
    );

    // The head: made around [0, 0], then it nods and tilts as a whole.
    let tilt = 0.035 * sin(progress * 20.0 * TAU) + 0.03 * pose.gaze;
    let (tilt_sin, tilt_cos) = (sin(tilt), cos(tilt));
    let neck_y = 400.0 + lift;
    let head = |[x, y]: Position| {
        let y = y - 108.0;
        [X + x * tilt_cos - y * tilt_sin, neck_y + x * tilt_sin + y * tilt_cos + pose.nod * 6.0]
    };
    // Things in the middle of the face move a bit further than the rest, so it looks round.
    let turn = pose.gaze * 7.0;
    let face = |[x, y]: Position| head([x + turn, y + pose.nod * 1.5]);

    for side in [-1.0, 1.0] {
        let twitch = if side > 0.0 { pose.ear_twitch * 12.0 } else { 0.0 };
        let ear = |[x, y]: Position| head([side * (x + twitch * (-40.0 - y) / 130.0), y]);
        let whole = Path::smooth(&[[30.0, -78.0], [58.0, -138.0], [98.0, -184.0], [120.0, -120.0], [122.0, -36.0]]);
        let tip = Path::smooth(&[[66.0, -148.0], [98.0, -184.0], [114.0, -138.0], [90.0, -142.0]]);
        let inside = Path::smooth(&[[58.0, -86.0], [74.0, -122.0], [94.0, -148.0], [104.0, -108.0], [104.0, -62.0]]);
        let whole = whole.map(ear);
        canvas.fill(&whole, FUR);
        canvas.fill(&tip.map(ear), DARK_FUR);
        canvas.fill(&inside.map(ear), hex(0xf4b8a0));
        canvas.outline(&whole);
    }

    let skull = Path::mirrored(&[
        [0.0, -94.0],
        [58.0, -88.0],
        [104.0, -52.0],
        [126.0, 4.0],
        [146.0, 52.0],
        [104.0, 70.0],
        [58.0, 98.0],
        [0.0, 112.0],
    ])
    .map(head);
    canvas.fill(&skull, FUR);
    canvas.fill(
        &Path::mirrored(&[
            [0.0, 8.0],
            [20.0, 34.0],
            [58.0, 38.0],
            [98.0, 22.0],
            [143.0, 52.0],
            [103.0, 68.0],
            [57.0, 96.0],
            [0.0, 110.0],
        ])
        .map(head),
        PALE_FUR,
    );
    canvas.outline(&skull);

    for side in [-1.0, 1.0] {
        let place = |[x, y]: Position| face([side * 54.0 + x, 4.0 + y]);
        let brow_y = -42.0 - pose.yawn * 6.0;
        canvas.fill(&Path::ellipse([side * -2.0, brow_y], 15.0, 6.5).map(place), PALE_FUR);
        eye(canvas, 21.0, pose.lids, pose.gaze, place);
        canvas.fill(&Path::ellipse([side * 26.0, 40.0], 14.0, 7.0).map(place), hex(0xffc0a8));
    }

    if pose.yawn > 0.05 {
        let mouth = Path::ellipse([0.0, 72.0 + pose.yawn * 8.0], 11.0 + pose.yawn * 7.0, pose.yawn * 21.0);
        canvas.shape(&mouth.map(face), hex(0x8a2f48));
        let tongue = Path::ellipse([0.0, 74.0 + pose.yawn * 17.0], 10.0, pose.yawn * 9.0);
        canvas.fill(&tongue.map(face), hex(0xf08a90));
    } else {
        for side in [-1.0, 1.0] {
            let smile = [[0.0, 60.0], [side * 3.0, 70.0], [side * 13.0, 75.0], [side * 24.0, 69.0]];
            canvas.curve(&smile.map(face), 3.5, INK);
        }
    }
    canvas.fill(&Path::mirrored(&[[0.0, 40.0], [13.0, 41.0], [15.0, 49.0], [0.0, 60.0]]).map(face), INK);
    canvas.fill(&Path::ellipse([-5.0, 45.0], 4.0, 2.0).map(face), hex(0x8a7a98));

    // Headphones
    let band =
        [[-134.0, 0.0], [-118.0, -66.0], [-66.0, -108.0], [0.0, -120.0], [66.0, -108.0], [118.0, -66.0], [134.0, 0.0]];
    canvas.tube(&band.map(head), 15.0, HEADPHONES);
    for side in [-1.0, 1.0] {
        let cup =
            Path::smooth(&[[112.0, -38.0], [150.0, -36.0], [160.0, 2.0], [150.0, 40.0], [112.0, 42.0], [106.0, 2.0]]);
        canvas.shape(&cup.map(|[x, y]| head([side * x, y])), HEADPHONES);
        let cushion = Path::ellipse([134.0, 2.0], 11.0, 25.0);
        canvas.fill(&cushion.map(|[x, y]| head([side * x, y])), hex(0xfff0b8));
    }

    // The screen shines from below, and flickers a bit because something moves on it.
    let flicker = 0.9 + 0.1 * noise(9.0 * sin(progress * TAU), 9.0 * cos(progress * TAU), 0.0);
    canvas.glow([X, 440.0], 190.0, SCREEN_LIGHT * (0.26 * flicker));
}

/// An eye around [0, 0]. What the lid covers is cut off by moving all points above it down to it.
fn eye(canvas: &mut Canvas, size: f32, lids: f32, gaze: f32, place: impl Fn(Position) -> Position) {
    let lid = size * (lids * 1.7 - 0.95);
    let covered = |[x, y]: Position| place([x, max(y, lid)]);
    if lids < 0.9 {
        canvas.fill(&Path::ellipse([0.0, 0.0], size, size * 0.85).map(covered), PALE_FUR);
        canvas.fill(&Path::ellipse([gaze * size * 0.35, 2.0], size * 0.6, size * 0.68).map(covered), INK);
        canvas.fill(&Path::ellipse([gaze * size * 0.35 + 4.0, 0.0], size * 0.2, size * 0.2).map(covered), WHITE);
    }
    // Flat while open, and it hangs through when closed.
    let hang = size * 0.45 * smoothstep(0.6, 1.0, lids);
    let half = size * 1.05;
    let line = [[-half, lid - hang], [-half * 0.5, lid], [half * 0.5, lid], [half, lid - hang]];
    canvas.curve(&line.map(place), size * 0.2, INK);
}

fn laptop(canvas: &mut Canvas, progress: f32) {
    // Typing shakes it. Bursts of keys with pauses to think.
    let is_typing = fract(progress * 9.0) < 0.62;
    let shake = if is_typing { 0.8 * sin(progress * 448.0 * TAU) } else { 0.0 };
    canvas.shadow([500.0, 640.0], 200.0, 16.0);
    canvas.shape(&Path::polygon(&[[330.0, 618.0], [670.0, 618.0], [682.0, 636.0], [318.0, 636.0]]), hex(0x8088ac));
    let lid = Path::polygon(&[
        [342.0, 452.0],
        [346.0, 443.0],
        [355.0, 439.0],
        [645.0, 439.0],
        [654.0, 443.0],
        [658.0, 452.0],
        [668.0, 618.0],
        [332.0, 618.0],
    ]);
    canvas.shape(&lid.map(|[x, y]| [x, y + shake]), hex(0xa6add0));

    // A firefly as the logo, glows with the beat.
    let glow = 0.75 + 0.25 * cos(progress * BEATS * TAU);
    for side in [-1.0, 1.0] {
        let wing = Path::ellipse([500.0 + side * 21.0, 517.0 + shake], 10.0, 24.0);
        canvas.shape(&wing.turned([500.0, 517.0], side * 0.5), hex(0xdfe6ff));
    }
    canvas.shape(&Path::ellipse([500.0, 536.0 + shake], 15.0, 26.0), hex(0xffe27a));
    canvas.shape(&Path::ellipse([500.0, 506.0 + shake], 12.0, 11.0), hex(0x6a5a90));
    canvas.glow([500.0, 545.0 + shake], 62.0, hex(0xffd060) * (0.55 * glow));
    // Stickers
    canvas.shape(&Path::ellipse([392.0, 578.0 + shake], 19.0, 19.0), hex(0xe2705e));
    canvas.shape(
        &Path::polygon(&[[588.0, 466.0], [634.0, 472.0], [630.0, 498.0], [584.0, 492.0]]).map(|[x, y]| [x, y + shake]),
        hex(0x5fb3a1),
    );
}

fn bottle(canvas: &mut Canvas) {
    const X: f32 = 758.0;
    canvas.shadow([X + 8.0, 644.0], 40.0, 10.0);
    canvas.shape(
        &Path::smooth(&[
            [X - 9.0, 496.0],
            [X + 9.0, 496.0],
            [X + 10.0, 534.0],
            [X + 25.0, 562.0],
            [X + 25.0, 636.0],
            [X, 645.0],
            [X - 25.0, 636.0],
            [X - 25.0, 562.0],
            [X - 10.0, 534.0],
        ]),
        hex(0x9c5a34),
    );
    canvas.shape(&Path::rect(X - 25.0, 576.0, 50.0, 40.0), hex(0xf4c95d));
    canvas.fill(&Path::ellipse([X, 596.0], 11.0, 11.0), hex(0xe2705e));
    canvas.shape(&Path::rect(X - 11.0, 489.0, 22.0, 10.0), hex(0xe8e0f0));
    canvas.line(&[[X - 15.0, 558.0], [X - 15.0, 570.0]], 4.0, hex(0xd89a68));
}

fn cat(canvas: &mut Canvas, pose: &Pose, progress: f32) {
    // Sleeps: slow breaths that lift the back, while everything stays on the desk.
    const FLOOR: f32 = 646.0;
    let breath = 1.0 + 0.03 * sin(progress * 14.0 * TAU);
    let body = |[x, y]: Position| [x, FLOOR + (y - FLOOR) * breath];
    canvas.shadow([1035.0, 646.0], 165.0, 16.0);
    let back = Path::smooth(&[
        [905.0, 640.0],
        [912.0, 580.0],
        [968.0, 528.0],
        [1050.0, 512.0],
        [1128.0, 536.0],
        [1168.0, 590.0],
        [1160.0, 640.0],
        [1035.0, 648.0],
    ])
    .map(body);
    canvas.fill(&back, CAT);
    let patch = [[1028.0, 515.0], [1070.0, 514.0], [1120.0, 533.0], [1112.0, 566.0], [1066.0, 572.0], [1034.0, 548.0]];
    canvas.fill(&Path::smooth(&patch).map(body), CAT_PATCH);
    canvas.outline(&back);
    canvas.curve(&[[1084.0, 640.0], [1080.0, 604.0], [1108.0, 578.0], [1142.0, 588.0]].map(body), 3.5, INK);

    // The tail lies around it, only the tip moves now and then.
    let flick = 13.0 * max(0.0, sin(progress * 8.0 * TAU)) * sin(progress * 48.0 * TAU);
    let tail = [[1160.0, 622.0], [1130.0, 650.0], [1060.0, 656.0], [1012.0, 652.0], [986.0, 640.0 - abs(flick)]];
    canvas.tube(&tail, 19.0, CAT);
    canvas.curve(&tail[3..], 19.0, CAT_PATCH);

    let nod = 2.0 * sin(progress * 14.0 * TAU);
    let head = |[x, y]: Position| [944.0 + x, 600.0 + y - nod];
    for side in [-1.0, 1.0] {
        let twitch = if side < 0.0 { 7.0 * pulse((progress * STORY_MS) as u32 % 16_000, 9_000, 300) } else { 0.0 };
        let ear = [[side * 14.0, -34.0], [side * (42.0 + twitch), -62.0], [side * 52.0, -14.0]];
        canvas.shape(&Path::polygon(&ear).map(head), if side < 0.0 { CAT } else { CAT_PATCH });
    }
    let skull = Path::mirrored(&[[0.0, -38.0], [36.0, -32.0], [58.0, 0.0], [44.0, 34.0], [0.0, 44.0]]).map(head);
    canvas.shape(&skull, CAT);
    for side in [-1.0, 1.0] {
        // Only one eye opens, the other one is not worth it.
        let lids = if side < 0.0 { pose.cat_lids } else { 1.0 };
        eye(canvas, 11.0, lids, -1.0, |[x, y]| head([side * 25.0 + x, y + 2.0]));
        let mouth = [[0.0, 18.0], [side * 6.0, 23.0], [side * 12.0, 19.0]];
        canvas.curve(&mouth.map(head), 2.5, INK);
        for whisker in [-1.0, 1.0] {
            let line = [[side * 38.0, 14.0 + whisker * 3.0], [side * 68.0, 13.0 + whisker * 8.0]];
            canvas.line(&line.map(head), 2.0, INK);
        }
    }
    canvas.fill(&Path::polygon(&[[-5.0, 11.0], [5.0, 11.0], [0.0, 18.0]]).map(head), hex(0xe07a80));

    for letter in 0..3 {
        let age = fract(progress * 8.0 + letter as f32 / 3.0);
        let place = [984.0 + age * 50.0 + 8.0 * sin(age * TAU), 528.0 - age * 95.0];
        let light = smoothstep(0.0, 0.2, age) * smoothstep(1.0, 0.6, age) * pose.cat_lids;
        canvas.faint_text("Z", place, 2.0 + age * 2.0, PALE_FUR, light);
    }
}

// Air

/// Noise that rises, cut into the shape of a plume.
fn steam(leds: &mut Leds, progress: f32) {
    for y in 480..602 {
        let height = (602 - y) as f32 / 122.0;
        let middle = 274.0 + 12.0 * sin((height * 0.9 - progress * 16.0) * TAU) * height;
        let half = 13.0 + 15.0 * height;
        let fade = smoothstep(0.0, 0.15, height) * (1.0 - height);
        for x in 230..320 {
            let across = (x as f32 - middle) / half;
            if abs(across) < 1.0 {
                // The noise moves up by a different way than it comes back, so it needs two pictures that take turns.
                let puff = |phase: f32| {
                    let age = fract(progress * 16.0 + phase);
                    let picture = noise(x as f32 * 0.07, y as f32 * 0.035 + age * 3.0, phase * 20.0);
                    picture * (1.0 - abs(2.0 * age - 1.0))
                };
                let density = smoothstep(0.4, 0.8, puff(0.0) + puff(0.5));
                leds.add(x, y, hex(0xffe8d8) * (density * fade * (1.0 - across * across) * 0.8));
            }
        }
    }
}

/// Also hides the steps between dark colours that a projector would show.
fn film_grain(leds: &mut Leds, ms: u32) {
    // 12 pictures per second, like a cartoon. A new random number from the last one is faster than `random`.
    let mut state = 0x9e37_79b9 ^ (ms / 80 + 1).wrapping_mul(0x85eb_ca6b);
    for i in 0..leds.len() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let grain = ((state >> 16) as f32 / 65_536.0 - 0.5) * GRAIN;
        leds[i] += rgb(grain, grain, grain);
    }
}

// Drawing

#[derive(Clone, Copy)]
struct Area {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Area {
    fn contains(&self, x: i32, y: i32) -> bool {
        (self.left..self.right).contains(&x) && (self.top..self.bottom).contains(&y)
    }

    /// The part of this area that a drawing can touch.
    fn around(&self, points: &[Position], margin: f32) -> Area {
        let edge =
            |axis: usize, pick: fn(f32, f32) -> f32| points.iter().map(|point| point[axis]).reduce(pick).unwrap();
        Area {
            left: self.left.max(floor(edge(0, min) - margin) as i32),
            top: self.top.max(floor(edge(1, min) - margin) as i32),
            right: self.right.min(floor(edge(0, max) + margin) as i32 + 1),
            bottom: self.bottom.min(floor(edge(1, max) + margin) as i32 + 1),
        }
    }
}

const MAX_POINTS: usize = 160;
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

    fn rect(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self::polygon(&[[x, y], [x + width, y], [x + width, y + height], [x, y + height]])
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

    fn turned(self, [center_x, center_y]: Position, angle: f32) -> Self {
        let (sin, cos) = (sin(angle), cos(angle));
        self.map(|[x, y]| {
            let (x, y) = (x - center_x, y - center_y);
            [center_x + x * cos - y * sin, center_y + x * sin + y * cos]
        })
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

/// Draws with soft edges into a part of the panel.
struct Canvas<'a> {
    leds: &'a mut Leds,
    area: Area,
    /// Whether the light of the room falls on it. Not for things that glow or are outside.
    is_lit: bool,
}

impl Canvas<'_> {
    #[inline]
    fn blend(&mut self, x: i32, y: i32, color: Color, amount: f32) {
        let color = if self.is_lit { in_room_light(x as f32, y as f32, color) } else { color };
        let i = (y * WIDTH + x) as usize;
        self.leds[i] = if amount >= 1.0 { color } else { mix(self.leds[i], color, amount) };
    }

    /// Goes through the rows. Between the first and the second crossing with the edge is inside, then outside, and so on.
    fn fill(&mut self, path: &Path, color: Color) {
        const SAMPLES: i32 = 4;
        let area = self.area.around(path.points(), 0.0);
        if area.left >= area.right {
            return;
        }
        for y in area.top..area.bottom {
            // How much of each LED is covered. Four lines per row make the edges soft.
            let mut covered = [0.0; WIDTH as usize];
            for sample in 0..SAMPLES {
                let line = y as f32 + (sample as f32 + 0.5) / SAMPLES as f32;
                let mut crossings = [0.0; 16];
                let mut count = 0;
                let mut from = path.points[path.len - 1];
                for &to in path.points() {
                    if (from[1] <= line) != (to[1] <= line) && count < crossings.len() {
                        crossings[count] = from[0] + (to[0] - from[0]) * (line - from[1]) / (to[1] - from[1]);
                        count += 1;
                    }
                    from = to;
                }
                crossings[..count].sort_unstable_by(f32::total_cmp);
                for inside in crossings[..count].chunks_exact(2) {
                    let start = max(inside[0], area.left as f32);
                    let end = min(inside[1], area.right as f32);
                    if start >= end {
                        continue;
                    }
                    let (first, last) = (start as usize, (end as usize).min(area.right as usize - 1));
                    for amount in &mut covered[first..=last] {
                        *amount += 1.0 / SAMPLES as f32;
                    }
                    covered[first] -= (start - first as f32) / SAMPLES as f32;
                    covered[last] -= (last as f32 + 1.0 - end) / SAMPLES as f32;
                }
            }
            for x in area.left..area.right {
                let amount = covered[x as usize];
                if amount > 0.0 {
                    self.blend(x, y, color, if amount > 0.99 { 1.0 } else { amount });
                }
            }
        }
    }

    /// Filled, with an outline.
    fn shape(&mut self, path: &Path, color: Color) {
        self.fill(path, color);
        self.outline(path);
    }

    fn outline(&mut self, path: &Path) {
        self.line(path.points(), OUTLINE, INK);
        self.stroke(path.points[path.len - 1], path.points[0], OUTLINE, INK, 1.0);
    }

    fn line(&mut self, points: &[Position], width: f32, color: Color) {
        for ends in points.windows(2) {
            self.stroke(ends[0], ends[1], width, color, 1.0);
        }
    }

    /// A round line through all of the points.
    fn curve(&mut self, through: &[Position], width: f32, color: Color) {
        let last = through.len() - 1;
        let at = |i: usize| {
            let (line, step) = ((i / CURVE_STEPS).min(last - 1), i % CURVE_STEPS);
            let amount = if i == last * CURVE_STEPS { 1.0 } else { step as f32 / CURVE_STEPS as f32 };
            let near = [line.saturating_sub(1), line, line + 1, (line + 2).min(last)];
            curve_point(near.map(|point| through[point]), amount)
        };
        for i in 0..last * CURVE_STEPS {
            self.stroke(at(i), at(i + 1), width, color, 1.0);
        }
    }

    /// A curve with an outline.
    fn tube(&mut self, through: &[Position], width: f32, color: Color) {
        self.curve(through, width + 2.0 * OUTLINE, INK);
        self.curve(through, width, color);
    }

    /// A straight line with round ends.
    fn stroke(&mut self, from: Position, to: Position, width: f32, color: Color, light: f32) {
        let area = self.area.around(&[from, to], width / 2.0 + 1.0);
        let (along_x, along_y) = (to[0] - from[0], to[1] - from[1]);
        let squared_length = max(along_x * along_x + along_y * along_y, 0.0001);
        for y in area.top..area.bottom {
            for x in area.left..area.right {
                // LEDs are squares, so their middle is half an LED further.
                let (from_x, from_y) = (x as f32 + 0.5 - from[0], y as f32 + 0.5 - from[1]);
                let along = clamp((from_x * along_x + from_y * along_y) / squared_length, 0.0, 1.0);
                let (away_x, away_y) = (from_x - along * along_x, from_y - along * along_y);
                let amount = width / 2.0 + 0.5 - sqrt(away_x * away_x + away_y * away_y);
                if amount > 0.0 {
                    self.blend(x, y, color, min(amount, 1.0) * light);
                }
            }
        }
    }

    fn dot(&mut self, center: Position, radius: f32, color: Color) {
        self.stroke(center, center, radius * 2.0, color, 1.0);
    }

    /// Adds light that gets weaker to all sides.
    fn glow(&mut self, center: Position, radius: f32, color: Color) {
        let area = self.area.around(&[center], radius);
        for y in area.top..area.bottom {
            for x in area.left..area.right {
                let (from_x, from_y) = ((x as f32 - center[0]) / radius, (y as f32 - center[1]) / radius);
                let light = 1.0 - from_x * from_x - from_y * from_y;
                if light > 0.0 {
                    self.leds[(y * WIDTH + x) as usize] += color * (light * light);
                }
            }
        }
    }

    /// Under a thing on the desk.
    fn shadow(&mut self, [x, y]: Position, radius_x: f32, radius_y: f32) {
        let area = self.area.around(&[[x - radius_x, y - radius_y], [x + radius_x, y + radius_y]], 0.0);
        for led_y in area.top..area.bottom {
            for led_x in area.left..area.right {
                let (from_x, from_y) = ((led_x as f32 - x) / radius_x, (led_y as f32 - y) / radius_y);
                let depth = max(0.0, 1.0 - from_x * from_x - from_y * from_y);
                self.leds[(led_y * WIDTH + led_x) as usize] *= 1.0 - 0.6 * min(1.0, depth * 1.5);
            }
        }
    }

    fn text(&mut self, text: &str, place: Position, size: f32, color: Color) {
        self.faint_text(text, place, size, color, 1.0);
    }

    fn faint_text(&mut self, text: &str, [left, top]: Position, size: f32, color: Color, light: f32) {
        let area =
            self.area.around(&[[left, top], [left + text_width(BIG, text) as f32 * size, top + 8.0 * size]], 0.0);
        for y in area.top..area.bottom {
            for x in area.left..area.right {
                let amount = light * text_at(BIG, text, (x as f32 - left) / size, (y as f32 - top) / size);
                if amount > 0.0 {
                    self.blend(x, y, color, amount);
                }
            }
        }
    }
}

/// Dim and blue, warm around the lamp, and darker towards the corners.
#[inline]
fn in_room_light(x: f32, y: f32, color: Color) -> Color {
    let (from_x, from_y) = ((x - LAMP[0]) / 330.0, (y - LAMP[1]) / 260.0);
    let lamp = 1.0 / (1.0 + from_x * from_x + from_y * from_y);
    let (side, down) = (x / WIDTH as f32 - 0.5, y / HEIGHT as f32 - 0.5);
    let corner = 1.0 - 0.7 * (side * side + down * down);
    let light = (hex(0x86789c) + LAMP_LIGHT * (0.95 * lamp)) * corner;
    rgb(color.r * light.r, color.g * light.g, color.b * light.b)
}

// 10 bits for each channel. That is finer than the LEDs, so soft light keeps its shades.

fn pack(color: Color) -> u32 {
    let bits = |channel: f32| (clamp(channel, 0.0, 1.0) * 1023.0 + 0.5) as u32;
    bits(color.r) << 20 | bits(color.g) << 10 | bits(color.b)
}

#[inline]
fn unpack(bits: u32) -> Color {
    let channel = |shift: u32| (bits >> shift & 1023) as f32 / 1023.0;
    rgb(channel(20), channel(10), channel(0))
}
