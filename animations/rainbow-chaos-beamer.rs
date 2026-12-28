//! `rainbow-chaos` for a projector: 16:9, 28 times the LEDs and no regard for the chip.
//!
//! Shows how to
//! - look at a world through a camera that turns, zooms, wobbles and mirrors,
//! - tell a story over 30 seconds with timelines,
//! - blend from one scene into the next,
//! - fill an endless world with tiles.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 30000;
const WIDTH: i32 = 640;
const HEIGHT: i32 = 360;
const CENTER_X: f32 = WIDTH as f32 / 2.0;
const CENTER_Y: f32 = HEIGHT as f32 / 2.0;
const ALL_YOUR_LEDS: &str = "ALL YOUR LEDS ARE BELONG TO US";
const BE_EXCELLENT: &str = "BE EXCELLENT TO EACH OTHER";
const TEXT_COLOR: Color = hex(0x60ffb0);
const WHITE_FUR: Color = hex(0xf0f0ff);
const GOLD_FUR: Color = hex(0xff9800);
const GRAY_FUR: Color = rgb(0.52, 0.52, 0.58);

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    loop {
        // Goes from 0 to 1 and starts again. All speeds are whole turns per loop, so there is no visible jump.
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;

        // How wild it gets. `keyed` is a timeline: a list of times and values with smooth ways in between.
        // The show calms down and builds up again, because nobody notices chaos that never stops.
        let chaos = keyed(
            ms,
            &[
                (0, 0.5, Ease::Smooth),
                (14000, 1.0, Ease::Smooth),
                (19000, 0.6, Ease::Smooth),
                (27000, 1.0, Ease::Smooth),
                (30000, 0.5, Ease::Linear),
            ],
        );

        // The world, seen through a camera. `rainbow-chaos` draws each thing LED by LED, but that does not work with a
        // camera that turns and zooms. So this goes the other way: for each LED, find the place in the world that it
        // shows, and then ask what is there.
        // What is in front comes first. If there is something, nobody has to compute what it hides.
        let camera = Camera::at(ms, progress);
        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            let (x, y) = camera.look(x, y);
            leds[i] = critter(x, y, progress).or_else(|| big_knot(x, y, progress)).unwrap_or_else(|| {
                let scenery = vortex(x, y, progress, backdrop(x, y, progress, chaos));
                scenery
                    + shock_wave(x, y, progress * 24.0, 24.0, 1.0)
                    + shock_wave(x, y, progress * 17.0 + 0.5, 17.0, 3.0)
            });
        }

        // In front of the camera, so it does not turn with the world. From back to front, like painting.
        confetti(&mut leds, progress);
        slogans(&mut leds, progress);
        winke_winke(&mut leds, progress);
        slam(&mut leds, ms, progress);
        sparkles(&mut leds, progress, chaos);
        tv_glitch(&mut leds, progress, chaos);
        leds.show();
    }
}

// Camera

struct Camera {
    /// Shows everything four times.
    is_mirrored: bool,
    wobble: f32,
    roll_cos: f32,
    roll_sin: f32,
    progress: f32,
}

impl Camera {
    fn at(ms: u32, progress: f32) -> Self {
        // Rolls back and forth a little, then makes a whole turn, and later two back.
        let turns = keyed(
            ms,
            &[
                (0, 0.0, Ease::Smooth),
                (2500, 0.03, Ease::Smooth),
                (5000, -0.03, Ease::Smooth),
                (7500, 1.0, Ease::Smooth),
                (12000, 1.04, Ease::Smooth),
                (17000, 0.96, Ease::Smooth),
                (20500, -1.0, Ease::Smooth),
                (25000, -0.95, Ease::Smooth),
                (28000, 0.0, Ease::Linear),
            ],
        );
        let zoom = keyed(
            ms,
            &[
                (0, 1.0, Ease::Smooth),
                (5000, 1.0, Ease::Smooth),
                (6300, 0.55, Ease::Smooth),
                (7500, 1.0, Ease::Smooth),
                (12500, 0.8, Ease::Smooth),
                (16500, 1.3, Ease::Smooth),
                (18800, 0.5, Ease::Smooth),
                (20500, 1.0, Ease::Smooth),
                (25000, 1.0, Ease::Smooth),
                (26500, 1.8, Ease::Smooth),
                (28500, 1.0, Ease::Linear),
            ],
        );
        let wobble = keyed(
            ms,
            &[
                (0, 2.0, Ease::Smooth),
                (3500, 14.0, Ease::Smooth),
                (5500, 2.0, Ease::Smooth),
                (11000, 2.0, Ease::Smooth),
                (15000, 18.0, Ease::Smooth),
                (18000, 3.0, Ease::Smooth),
                (26500, 16.0, Ease::Smooth),
                (30000, 2.0, Ease::Linear),
            ],
        );
        Camera {
            is_mirrored: (12500..16000).contains(&ms) || (25500..28000).contains(&ms),
            wobble,
            // Computed once per frame, not 230,400 times. Dividing by the zoom here saves doing it for each LED:
            // to show things twice as large, move through the world half as fast.
            roll_cos: cos(turns * TAU) / zoom,
            roll_sin: sin(turns * TAU) / zoom,
            progress,
        }
    }

    /// Which place in the world this LED shows.
    fn look(&self, x: f32, y: f32) -> (f32, f32) {
        let (mut x, mut y) = (x - CENTER_X, y - CENTER_Y);
        if self.is_mirrored {
            // Without its sign each side shows the same, and that is a mirror.
            x = abs(x) - CENTER_X / 2.0;
            y = abs(y) - CENTER_Y / 2.0;
        }
        // Moves each row a bit to the side and each column up or down, like a reflection in water.
        let wobbled_x = x + self.wobble * sin(y * 0.03 + self.progress * 24.0 * TAU);
        let wobbled_y = y + self.wobble * sin(x * 0.02 - self.progress * 18.0 * TAU);
        (
            wobbled_x * self.roll_cos - wobbled_y * self.roll_sin + CENTER_X,
            wobbled_x * self.roll_sin + wobbled_y * self.roll_cos + CENTER_Y,
        )
    }
}

// The world: functions that tell the colour of a place

/// Five scenes in turn, each melts into the next one.
fn backdrop(x: f32, y: f32, progress: f32, chaos: f32) -> Color {
    let clock = progress * 10.0;
    let melted = smoothstep(0.7, 1.0, fract(clock));
    // Noise decides where the next scene shows up first. The limit rises, so its islands grow until they cover all.
    let is_next = noise(x * 0.03, y * 0.03, floor(clock)) < melted;
    let scene = (clock as u32 + is_next as u32) % 5;

    // The middle of the round scenes wanders.
    let from_x = x - CENTER_X - 110.0 * sin(progress * 3.0 * TAU);
    let from_y = y - CENTER_Y - 60.0 * sin(progress * 4.0 * TAU);
    let radius = hypot(from_x, from_y);
    let angle = atan2(from_y, from_x) / TAU;

    let color = match scene {
        0 => tunnel(radius, angle, progress),
        1 => plasma(x, y, progress, chaos),
        2 => kaleidoscope(radius, angle, progress),
        3 => wallpaper(from_x, from_y, progress),
        _ => sunburst(radius, angle, progress),
    };
    color * 0.9
}

fn tunnel(radius: f32, angle: f32, progress: f32) -> Color {
    // The trick behind every tunnel: 1 / distance. Close to the middle it changes quickly, like something far away.
    let depth = 160.0 / (radius + 12.0);
    let rings = sin((depth * 1.5 + progress * 36.0) * TAU);
    let spokes = sin((angle * 8.0 + depth * 0.5 - progress * 9.0) * TAU);
    // The product of two waves is positive and negative in turn, like a chessboard.
    let checker = smoothstep(-0.25, 0.25, rings * spokes);
    // Black in the middle, because there is no end in sight. It also hides the flicker of the tiny squares there.
    let daylight = min(1.0, radius / 110.0);
    hsv(depth * 0.35 + angle + progress * 8.0, 1.0, (0.12 + 0.88 * checker) * daylight)
}

/// Noise that bends waves of colour.
fn plasma(x: f32, y: f32, progress: f32, chaos: f32) -> Color {
    let cloud = noise(x * 0.014 + 9.0 * zigzag(progress), y * 0.018, 9.0 * zigzag(progress + 0.25));
    // The wilder the show, the more the clouds bend the waves.
    let bend = cloud * (0.8 + 1.8 * chaos);
    let slanted = sin((x * 0.006 + bend - progress * 12.0) * TAU);
    let crossing = sin((y * 0.009 - x * 0.003 + bend + progress * 9.0) * TAU);
    let crest = 0.6 + 0.2 * (slanted + crossing);
    hsv(cloud * 2.0 + slanted * 0.15 + progress * 6.0, 1.0, crest * crest)
}

/// Folds the circle into 16 mirrored slices of the same waves.
fn kaleidoscope(radius: f32, angle: f32, progress: f32) -> Color {
    // `abs(... - 0.5)` goes forth and back, so each slice is the mirror image of the one next to it.
    let folded = abs(fract(angle * 8.0 + progress * 6.0) - 0.5) / 8.0 * TAU;
    let (x, y) = (radius * cos(folded), radius * sin(folded));
    let shard = sin(x * 0.06 - progress * 20.0 * TAU)
        + sin(y * 0.13 + progress * 14.0 * TAU)
        + sin((x + y) * 0.045 + progress * 10.0 * TAU);
    let light = 0.2 + 0.8 * smoothstep(-0.4, 0.6, sin(shard * 3.5));
    hsv(shard * 0.22 + radius * 0.002 - progress * 7.0, 1.0, light)
}

/// Rows of Chaosknoten that spin and zoom.
fn wallpaper(x: f32, y: f32, progress: f32) -> Color {
    let zoom = 0.38 + 0.2 * sin(progress * 7.0 * TAU);
    let (x, y) = rotate(x * zoom, y * zoom, progress * 4.0);
    // One picture fills the whole wall: subtract the number of the tile and only the place inside of it is left.
    let (column, row) = (floor(x / 36.0), floor(y / 28.0));
    let wire = bitmap_at(KNOT, x - column * 36.0, y - row * 28.0);
    let hue = random(column, row, 30.0) + progress * 10.0;
    hsv(hue + 0.5 * wire, 1.0, 0.3 + 0.7 * wire)
}

/// Twisted rays.
fn sunburst(radius: f32, angle: f32, progress: f32) -> Color {
    // Without it the rays would be straight.
    let twist = 0.8 * sin(radius * 0.018 - progress * 16.0 * TAU);
    let ray = angle * 14.0 + twist + progress * 20.0;
    let ripple = 0.65 + 0.35 * sin(radius * 0.07 - progress * 40.0 * TAU);
    let light = if fract(ray) < 0.5 { ripple } else { 0.15 };
    hsv(floor(ray) / 14.0 + radius * 0.001 + progress * 5.0, 1.0, light)
}

/// Spinning stars of rainbow arms, each circles in its own cell of a grid.
fn vortex(x: f32, y: f32, progress: f32, behind: Color) -> Color {
    // Instead of going through all vortices, find the one whose cell this place is in. That works for an endless world.
    let (width, height) = (213.0, 180.0);
    let (column, row) = (floor(x / width), floor(y / height));
    let phase = random(column, row, 31.0);
    let from_x = x - (column + 0.5) * width - 40.0 * sin((progress * 7.0 + phase) * TAU);
    let from_y = y - (row + 0.5) * height - 25.0 * sin((progress * 9.0 + phase * 3.0) * TAU);
    let distance = hypot(from_x, from_y);
    if distance > 65.0 {
        return behind;
    }
    let angle = atan2(from_y, from_x) / TAU;
    let way = if phase < 0.5 { -1.0 } else { 1.0 };
    let arms = 0.5 + 0.5 * sin((angle * 4.0 * way + distance * 0.03 - progress * 40.0) * TAU);
    let fade = 1.0 - distance / 65.0;
    behind * (1.0 - fade) + hsv(angle + distance * 0.012 - progress * 15.0, 1.0, arms * fade)
}

/// A ring that grows and fades. With each whole number of `clock` it starts again somewhere else, after `count` of them
/// at the first place.
fn shock_wave(x: f32, y: f32, clock: f32, count: f32, seed: f32) -> Color {
    let (wave, age) = (floor(clock) % count, fract(clock));
    let center_x = WIDTH as f32 * random(wave, seed, 8.0);
    let center_y = HEIGHT as f32 * random(wave, seed + 1.0, 8.0);
    // A bell curve around the ring: bright on it and soft to both sides.
    let from_ring = (hypot(x - center_x, y - center_y) - age * 420.0) / 14.0;
    hsv(age * 2.0 + wave * 0.3, 0.7, exp(-from_ring * from_ring) * (1.0 - age) * 1.4)
}

/// The Chaosknoten of the Chaos Computer Club, tumbles through the middle and casts a shadow.
fn big_knot(x: f32, y: f32, progress: f32) -> Option<Color> {
    let from_x = x - CENTER_X - 170.0 * sin(progress * 5.0 * TAU);
    let from_y = y - CENTER_Y - 70.0 * sin(progress * 7.0 * TAU + 1.0);
    let size = 7.0 + 2.5 * sin(progress * 13.0 * TAU);
    let tilt = 0.6 * sin(progress * 11.0 * TAU) / TAU;
    let (x, y) = rotate(from_x / size, from_y / size, tilt);
    let (x, y) = (x + 16.0, y + 12.0);
    if bitmap_at(KNOT, x, y) > 0.0 {
        Some(hsv(x * 0.03 - progress * 20.0, 0.35, 1.0))
    } else if bitmap_at(KNOT, x - 0.8, y - 0.8) > 0.0 {
        // The same picture again in black, a bit to the lower right. That lifts it off the background.
        Some(BLACK)
    } else {
        None
    }
}

/// Unicorns, nyan cats and winkekatzen run in lanes, every other lane the other way.
struct Herd {
    /// How many LEDs wide each pixel of a picture is.
    size: f32,
    lane_height: f32,
    tiles_per_loop: f32,
    /// Only one in this many tiles has a critter, so the big ones do not hide everything.
    gap: f32,
    light: f32,
}

/// The closest one first. Small ones are darker, as if they were further away.
/// All sizes use the same code, only these numbers differ.
const HERDS: [Herd; 4] = [
    Herd { size: 8.0, lane_height: 360.0, tiles_per_loop: 12.0, gap: 4.0, light: 1.0 },
    Herd { size: 4.0, lane_height: 180.0, tiles_per_loop: 12.0, gap: 2.0, light: 1.0 },
    Herd { size: 2.0, lane_height: 72.0, tiles_per_loop: 24.0, gap: 1.0, light: 0.85 },
    Herd { size: 1.0, lane_height: 40.0, tiles_per_loop: 24.0, gap: 1.0, light: 0.6 },
];

fn critter(x: f32, y: f32, progress: f32) -> Option<Color> {
    HERDS.iter().find_map(|herd| {
        // Each lane is a row of tiles, and the same 12 critters come again and again.
        let lane = floor(y / herd.lane_height);
        // Counting from the other end turns the pictures around as well, so they never run backwards.
        let ahead = if lane % 2.0 == 0.0 { x } else { WIDTH as f32 - x };
        let along = ahead / herd.size + 37.0 * lane - progress * herd.tiles_per_loop * TILE;
        let tile = floor(along / TILE);
        let who = (tile as i32).rem_euclid(12) as f32;
        if who % herd.gap != 0.0 {
            return None;
        }

        // The place in its picture. `floor` makes sharp, large pixels out of it.
        // `stride * (1 - stride)` is a parabola, the way everything flies that jumps.
        let stride = fract(progress * 45.0 + random(who, lane, herd.size));
        let hop = floor(32.0 * stride * (1.0 - stride));
        let x = floor(along - tile * TILE) - 56.0;
        let y = floor((y - lane * herd.lane_height) / herd.size) - 8.0 + hop;

        let color = match (who / herd.gap + abs(lane)) as i32 % 3 {
            0 => unicorn(x, y, stride < 0.5, progress),
            1 => nyan_cat(x, y, (progress * 240.0 + who) as i32),
            _ => winkekatze(x, y, stride < 0.5, if who % 2.0 == 0.0 { WHITE_FUR } else { GOLD_FUR }, progress),
        };
        color.map(|color| color * herd.light)
    })
}

/// How wide the tiles of the critters are, in pixels of their pictures.
const TILE: f32 = 100.0;

fn unicorn(x: f32, y: f32, is_gathered: bool, progress: f32) -> Option<Color> {
    let pose = if is_gathered { UNICORN_GATHERED } else { UNICORN_STRETCHED };
    Some(match pixel_at(pose, x, y)? {
        b'm' => hsv(y * 0.07 - x * 0.03 - progress * 60.0, 1.0, 1.0),
        b'h' => rgb(1.0, 0.7, 0.0),
        b'p' => rgb(1.0, 0.3, 0.55),
        b'w' => rgb(0.95, 0.95, 1.0),
        _ => BLACK,
    })
}

/// Pulls a rainbow that ripples with each step.
fn nyan_cat(x: f32, y: f32, step: i32) -> Option<Color> {
    let (head_x, head_y) = ((21 + step / 2 % 2) as f32, (5 - (step + 1) / 2 % 2) as f32);
    let body = if step % 4 < 2 { NYAN_TAIL_UP } else { NYAN_TAIL_DOWN };
    if let Some(pixel) = pixel_at(NYAN_HEAD, x - head_x, y - head_y).or_else(|| pixel_at(body, x, y)) {
        return Some(match pixel {
            b'p' => rgb(1.0, 0.42, 0.75),
            b'r' => rgb(0.75, 0.0, 0.25),
            b'o' => rgb(1.0, 0.62, 0.25),
            b'g' => GRAY_FUR,
            b'w' => WHITE,
            _ => BLACK,
        });
    }

    const RAINBOW_HUES: [f32; 6] = [0.0, 0.09, 0.18, 0.27, 0.6, 0.73];
    let ripple = (floor(x / 6.0) as i32 + step).rem_euclid(2) as f32;
    let stripe = floor((y - 1.0 + ripple) / 2.5);
    let is_trail = x < 12.0 && (0.0..6.0).contains(&stripe);
    is_trail.then(|| hsv(RAINBOW_HUES[stripe as usize], 1.0, 1.0))
}

/// A lucky cat that waves.
fn winkekatze(x: f32, y: f32, is_paw_up: bool, fur: Color, progress: f32) -> Option<Color> {
    let pose = if is_paw_up { KATZE_PAW_UP } else { KATZE_PAW_DOWN };
    Some(match pixel_at(pose, x, y)? {
        b'f' => fur,
        b'r' => rgb(0.9, 0.0, 0.05),
        b'g' => rgb(1.0, 0.68, 0.0) * (0.75 + 0.25 * sin((progress * 60.0 - (x + y) * 0.06) * TAU)),
        b'p' => rgb(1.0, 0.35, 0.45),
        _ => BLACK,
    })
}

// In front of the camera, drawn piece by piece

/// Pieces of paper that tumble down, at most one in each cell of a grid that falls with them.
fn confetti(leds: &mut Leds, progress: f32) {
    for column in 0..WIDTH / 16 {
        let falls = 3.0 + floor(random(column as f32, 1.0, 40.0) * 5.0);
        // Each column falls at its own speed. Whole numbers of falls per loop, and what leaves at the bottom comes back
        // at the top.
        for row in 0..HEIGHT / 20 {
            let luck = |seed: f32| random(column as f32, row as f32, seed);
            if luck(41.0) > 0.12 {
                continue;
            }
            let sway = 4.0 * sin((progress * 30.0 + luck(42.0)) * TAU);
            let left = column * 16 + 5 + floor(sway) as i32;
            let middle = (row * 20 + 10 + (progress * falls * HEIGHT as f32) as i32) % HEIGHT;
            // Paper that tumbles shows its flat side and then its edge, so its height and light change.
            let flip = abs(sin((progress * 45.0 + luck(43.0)) * TAU));
            let half = (0.6 + 3.0 * flip) as i32;
            let color = hsv(luck(44.0), 0.85, 0.5 + 0.5 * flip);
            for y in middle - half..=middle + half {
                for x in left..left + 7 {
                    leds.set(x, y, color);
                }
            }
        }
    }
}

/// Hopping letters along the bottom.
fn slogans(leds: &mut Leds, progress: f32) {
    let lap = 2100;
    let scrolled = (fract(progress * 3.0) * lap as f32) as i32;
    for (text, start) in [(ALL_YOUR_LEDS, 0), (BE_EXCELLENT, 1100)] {
        // The second one is already on its way while the first one leaves.
        for left in [start - scrolled, start - scrolled + lap] {
            ribbon(leds, text, left, HEIGHT - 60, |number| {
                let hop = 7.0 * sin((number * 0.15 + progress * 30.0) * TAU);
                (HEIGHT - 48 - hop as i32, TEXT_COLOR)
            });
        }
    }
}

/// Rainbow letters that fly the other way along the top.
fn winke_winke(leds: &mut Leds, progress: f32) {
    let lap = 500;
    let left = (fract(progress * 7.0) * lap as f32) as i32;
    for left in [left - lap, left, left + lap] {
        ribbon(leds, "WINKE WINKE", left, 0, |number| {
            let hop = 7.0 * sin((number * 0.18 - progress * 45.0) * TAU);
            (12 + hop as i32, hsv(number * 0.18 - progress * 30.0, 0.55, 1.0))
        });
    }
}

/// Twice per loop a slogan crashes onto the screen.
fn slam(leds: &mut Leds, ms: u32, progress: f32) {
    let (text, size) = if ms < LOOP_MS / 2 {
        let size = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (8000, 30.0, Ease::Smooth),
                (8500, 3.7, Ease::Linear),
                (11000, 4.0, Ease::Smooth),
                (11400, 0.0, Ease::Linear),
            ],
        );
        (BE_EXCELLENT, size)
    } else {
        let size = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (21000, 30.0, Ease::Smooth),
                (21500, 3.2, Ease::Linear),
                (24500, 3.45, Ease::Smooth),
                (24900, 0.0, Ease::Linear),
            ],
        );
        (ALL_YOUR_LEDS, size)
    };
    if size <= 0.0 {
        return;
    }

    let half_width = text_width(BIG, text) as f32 / 2.0;
    let shake = random(floor(progress * 900.0), 1.0, 50.0) * 4.0 - 2.0;
    for i in 0..leds.len() {
        let [x, y] = leds.position(i);
        // Bends the whole line like a flag.
        let bend = 12.0 * sin((x * 0.003 + progress * 30.0) * TAU);

        // The place in the text, from its middle. Dividing by the size scales it. It starts 30 times as large, so it
        // seems to fall onto the screen from the viewer.
        let (x, y) = ((x - CENTER_X + shake) / size, (y - CENTER_Y + bend) / size);
        if abs(x) > half_width + 3.0 || abs(y) > 6.5 {
            continue;
        }
        let (x, y) = (x + half_width, y + 3.5);
        if text_at(BIG, text, x, y) > 0.0 {
            leds[i] = hsv(x * 0.012 - progress * 30.0, 0.45, 1.0);
        } else {
            let shadow = text_at(BIG, text, x - 0.7, y - 0.7);
            leds[i] *= 0.2 * (1.0 - shadow);
        }
    }
}

/// Small crosses that flash somewhere in a grid.
fn sparkles(leds: &mut Leds, progress: f32, chaos: f32) {
    for row in 0..HEIGHT / 40 {
        for column in 0..WIDTH / 40 {
            let luck = |seed: f32| random(column as f32, row as f32, seed);
            let flash = progress * 90.0 + luck(10.0);
            // Each flash is a new number, and with it `random` returns another place and another colour.
            let burst = floor(flash) % 90.0;
            if luck(burst) > 0.35 * chaos {
                continue;
            }
            let x = column * 40 + 12 + (luck(burst + 100.0) * 16.0) as i32;
            let y = row * 40 + 12 + (luck(burst + 200.0) * 16.0) as i32;
            let color = hsv(luck(burst + 50.0), 0.4, 1.5 * exp(-fract(flash) * 3.0));
            for down in -12..=12 {
                for right in -12..=12 {
                    let (away_x, away_y) = (abs(right as f32), abs(down as f32));
                    let light = 1.0 - away_x * away_y * 0.12 - (away_x + away_y) * 0.08;
                    leds.add(x + right, y + down, color * max(0.0, light));
                }
            }
        }
    }
}

/// Now and then the picture slips like on an old tube: a tear rolls down, drags the lines around it sideways and shows
/// static and stripes of phosphor. At other times blocks of lines jump, some of them as negatives.
fn tv_glitch(leds: &mut Leds, progress: f32, chaos: f32) {
    let tick = floor(progress * 900.0);

    let second = progress * 30.0;
    let slip = fract(second) * 1.4;
    let is_slipping = slip < 1.0 && random(floor(second), 1.0, 136.0) < chaos * 0.7;
    let tear = slip * (HEIGHT as f32 + 120.0) - 60.0;

    let jump = floor(progress * 180.0);
    let is_jumping = random(floor(jump / 6.0), 4.0, 21.0) < chaos * 0.6;

    for y in 0..HEIGHT {
        let torn = if is_slipping { max(0.0, 1.0 - abs(y as f32 - tear) / 50.0) } else { 0.0 };
        let block = (y / 20) as f32;
        let has_jumped = is_jumping && random(block, jump, 22.0) < 0.2;
        if torn == 0.0 && !has_jumped {
            continue;
        }
        let is_negative = torn == 0.0 && random(block, jump, 24.0) < 0.3;

        // In pairs of lines, because single ones would be too fine to see at this size.
        let pair = (y / 2) as f32;
        let jitter = (random(pair, tick, 2.0) - 0.5) * 36.0 * torn;
        let jumped = if has_jumped { (random(block, jump, 23.0) - 0.5) * 200.0 } else { 0.0 };
        let shift = (torn * torn * torn * 150.0 + jitter + jumped) as i32;
        // A copy, because the line gets overwritten while it is read.
        let line: [Color; WIDTH as usize] = core::array::from_fn(|x| leds.get((x as i32 + shift).rem_euclid(WIDTH), y));
        let line_light = if y / 2 % 2 == 0 { 1.0 } else { 0.35 };
        for x in 0..WIDTH {
            let picture = line[x as usize];
            if is_negative {
                leds.set(x, y, WHITE - picture);
                continue;
            }
            let phosphor = [rgb(1.0, 0.1, 0.2), rgb(0.1, 1.0, 0.3), rgb(0.2, 0.3, 1.0)][x as usize / 2 % 3];
            let grain = random((x / 6) as f32, pair, tick);
            let snow = if grain < torn * 0.5 { torn * (0.3 + grain) } else { 0.0 };
            let color = picture * (1.0 - torn * (1.0 - line_light));
            leds.set(x, y, color + phosphor * (torn * line_light * 0.35) + rgb(0.9, 1.0, 1.0) * snow);
        }
    }
}

// Helpers

/// Goes from 1 to 0 and back while `phase` goes up by 1.
fn zigzag(phase: f32) -> f32 {
    abs(2.0 * fract(phase) - 1.0)
}

fn rotate(x: f32, y: f32, turns: f32) -> (f32, f32) {
    let (sin, cos) = (sin(turns * TAU), cos(turns * TAU));
    (x * cos - y * sin, x * sin + y * cos)
}

/// The character at this place of a picture, in which each one stands for a colour and a dot for nothing.
fn pixel_at(rows: &[&str], x: f32, y: f32) -> Option<u8> {
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let pixel = *rows.get(y as usize)?.as_bytes().get(x as usize)?;
    (pixel != b'.').then_some(pixel)
}

/// Writes a text five times as large of which each letter has its own height and colour, and darkens what is behind it.
/// `style` gets the number of the letter.
fn ribbon(leds: &mut Leds, text: &str, left: i32, top: i32, style: impl Fn(f32) -> (i32, Color)) {
    let size = 5;
    for y in top..top + 60 {
        for x in left..left + text_width(BIG, text) * size {
            leds.set(x, y, leds.get(x, y) * 0.3);
        }
    }
    let mut left = left;
    for (number, letter) in text.split_inclusive(|_| true).enumerate() {
        let (top, color) = style(number as f32);
        let width = text_width(BIG, letter);
        for y in 0..7 * size {
            for x in 0..width * size {
                if text_at(BIG, letter, (x / size) as f32, (y / size) as f32) > 0.0 {
                    leds.set(left + x, top + y, color);
                }
            }
        }
        left += (width + 1) * size;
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
