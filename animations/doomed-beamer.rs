//! A frog hacks in a bunker while the machines take over outside: three still pictures to choose from.
//! Each one shows for five seconds.

use core::{array::from_fn, f32::consts::TAU, ops::RangeInclusive};

use flickerbug::*;

const WIDTH: i32 = 160;
const HEIGHT: i32 = 90;
const PICTURE_MS: u32 = 5_000;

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
const NEON: Color = hex(0xff0008);
const NEON_CORE: Color = hex(0xff4a38);
const EYE: Color = hex(0xff2818);
const WOOD: Color = hex(0x9a5a3c);
const METAL: Color = hex(0x6a7090);

fn main() {
    let mut leds = panel!(WIDTH, HEIGHT);
    let leds = &mut leds;
    loop {
        match millis() / PICTURE_MS % 3 {
            0 => lookout(leds),
            1 => control_room(leds),
            _ => underground(leds),
        }
        leds.show();
    }
}

// Picture 1: face to face, with a colossus that looks through the slit behind him

fn lookout(leds: &mut Leds) {
    // Layer: outside
    let (left, right, top, bottom) = (9, 151, 23, 51);
    sky(leds, top, bottom, hex(0x8c2068), hex(0xffa040));
    skyline(leds, left, right, 34, bottom, hex(0xb03c50), 1.0);
    skyline(leds, left, right, 40, bottom, hex(0x401440), 2.0);
    billboard(leds, 14, 27);
    for (x, y) in [(52, 28), (104, 27)] {
        drone(leds, x, y);
    }
    colossus(leds, 130, 38);

    // Layer: wall, with a slit in it
    concrete(leds, hex(0x4a4a72), |x, y| (left..right).contains(&x) && (top..bottom).contains(&y));
    rect(leds, left - 3, top - 3, right - left + 6, 3, hex(0x34345a));
    rect(leds, left - 3, top, 3, bottom - top, hex(0x3c3c64));
    rect(leds, right, top, 3, bottom - top, hex(0x3c3c64));
    rect(leds, left - 3, bottom, right - left + 6, 3, hex(0x7c7ca4));
    rect(leds, left - 3, bottom + 3, right - left + 6, 1, INK);
    pipes(leds);
    poster(leds, 7, 55, 13, PINK, STAR);
    poster(leds, 21, 55, 13, YELLOW, ROCKET);
    rack(leds, 126, 57, 24, 18);

    // Layer: frog
    torso(leds, 80.0, 60.0);
    frog(leds, 80.0, 41.0, 1.0);
    headphones(leds, 80.0, 41.0);

    // Layer: desk
    table(leds, 73);
    radio(leds, 8, 69);
    mug(leds, 41, 74);
    mate(leds, 113, 62);
    mate(leds, 121, 64);
    rect(leds, 53, 83, 54, 1, WOOD * 0.4);
    shape(leds, &Path::polygon(&[[57.0, 59.0], [103.0, 59.0], [105.0, 81.0], [55.0, 81.0]]), hex(0x444c70));
    rect(leds, 58, 59, 44, 1, hex(0x7078a0));
    rect(leds, 53, 81, 54, 2, hex(0x50587c));

    // Layer: light
    light(
        leds,
        hex(0x7c78a4),
        &[([80.0, 11.0], 70.0, hex(0xff3038)), ([22.0, 78.0], 30.0, hex(0xffa050)), ([80.0, 60.0], 34.0, TEAL)],
        |x, y| (left..right).contains(&x) && (top..bottom).contains(&y) && is_beside_frog(x),
    );
    screen_light(leds, 80.0, 44, 59, 26.0);
    leds.draw(SMALL_LOGO, 71, 61, GREEN);
    leds.text(SMALL, "40C3", 73, 74, GREEN);
    glow(leds, [80.0, 70.0], 17.0, GREEN * 0.2);
    steam(leds, 43, 72);
    neon(leds, "WE ARE DOOMED", 80, 7);
}

/// The frog covers the middle of the slit and belongs to the room.
fn is_beside_frog(x: i32) -> bool {
    !(53..107).contains(&x)
}

fn colossus(leds: &mut Leds, x: i32, y: i32) {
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
    fill(leds, &Path::ellipse(at([0.0, 0.0]), 5.5, 5.5), hex(0x701020));
    fill(leds, &Path::ellipse(at([0.0, 0.0]), 3.5, 3.5), EYE);
    rect(leds, x - 1, y - 1, 2, 2, hex(0xfff0c0));
    glow(leds, at([0.0, 0.0]), 17.0, EYE * 0.8);
}

// Picture 2: over the keyboard, with a wall of screens and an eye that watches the city through a porthole

fn control_room(leds: &mut Leds) {
    // Layer: outside
    let hole = [134.0, 29.0];
    let is_glass = |x: i32, y: i32| hypot(x as f32 + 0.5 - hole[0], y as f32 + 0.5 - hole[1]) < 20.0;
    sky(leds, 8, 50, hex(0x105068), hex(0x70e8b0));
    skyline(leds, 112, 156, 32, 50, hex(0x288488), 3.0);
    // The cube of 40C3 has an eye on top, this one belongs to somebody else.
    let tower = [[125.0, 50.0], [131.0, 28.0], [137.0, 28.0], [143.0, 50.0]];
    let light_cone = [[134.0, 22.0], [111.0, 41.0], [118.0, 50.0]];
    fill(leds, &Path::polygon(&light_cone), hex(0xb04048));
    shape(leds, &Path::polygon(&tower), hex(0x102434));
    for y in (31..49).step_by(3) {
        rect(leds, 133, y, 2, 1, EYE);
    }
    shape(leds, &Path::polygon(&[[122.0, 22.0], [134.0, 14.0], [146.0, 22.0], [134.0, 30.0]]), hex(0x203c50));
    fill(leds, &Path::ellipse([134.0, 22.0], 4.5, 4.5), EYE);
    rect(leds, 133, 20, 2, 4, INK);
    glow(leds, [134.0, 22.0], 13.0, EYE * 0.6);
    skyline(leds, 112, 156, 41, 50, hex(0x081820), 4.0);
    for (x, y) in [(118, 20), (143, 34), (120, 31)] {
        drone(leds, x, y);
    }

    // Layer: wall
    concrete(leds, hex(0x3c4468), is_glass);
    pipes(leds);
    for i in 0..64 {
        let angle = i as f32 / 64.0 * TAU;
        let next = (i + 1) as f32 / 64.0 * TAU;
        let edge = |angle: f32, radius: f32| [hole[0] + radius * cos(angle), hole[1] + radius * sin(angle)];
        line(leds, edge(angle, 19.7), edge(next, 19.7), 1.0, INK);
        line(leds, edge(angle, 24.5), edge(next, 24.5), 1.0, INK);
        line(leds, edge(angle, 22.0), edge(next, 22.0), 3.6, METAL * (1.0 - 0.35 * sin(angle)));
    }
    for i in 0..12 {
        let angle = i as f32 / 12.0 * TAU;
        let (x, y) = (hole[0] + 22.0 * cos(angle), hole[1] + 22.0 * sin(angle));
        leds.set(floor(x) as i32, floor(y) as i32, INK);
    }

    // Layer: things at the wall
    rack(leds, 122, 57, 32, 20);

    // Layer: frog, hood up
    torso(leds, 93.0, 65.0);
    let hood = [
        [-2.0, -24.0],
        [14.0, -20.0],
        [25.0, -8.0],
        [27.0, 9.0],
        [21.0, 24.0],
        [-14.0, 24.0],
        [-24.0, 8.0],
        [-19.0, -14.0],
    ];
    shape(leds, &Path::smooth(&hood).map(|[x, y]| [93.0 + x, 48.0 + y]), HOODIE * 0.8);
    let inside = [
        [-3.0, -20.0],
        [12.0, -16.0],
        [21.0, -5.0],
        [22.0, 8.0],
        [15.0, 21.0],
        [-14.0, 21.0],
        [-22.0, 6.0],
        [-17.0, -13.0],
    ];
    fill(leds, &Path::smooth(&inside).map(|[x, y]| [92.0 + x, 48.0 + y]), HOODIE * 0.3);
    frog(leds, 91.0, 50.0, -1.0);

    // Layer: desk
    table(leds, 73);
    crt(leds, 5, 12, 27, 22, |leds, x, y| code(leds, x, y, 21, 13, 5.0));
    crt(leds, 34, 15, 25, 19, |leds, x, y| {
        leds.text(SMALL, "ROOT", x + 1, y + 1, YELLOW);
        for i in 0..18 {
            let height = 1 + (random(i as f32, 0.0, 4.0) * 4.0) as i32;
            rect(leds, x + i, y + 12 - height, 1, height, if i > 11 { PINK } else { LILAC });
        }
    });
    crt(leds, 4, 37, 38, 36, |leds, x, y| logo(leds, x + 5, y + 3, GREEN));
    crt(leds, 45, 42, 19, 30, |leds, x, y| code(leds, x, y, 13, 23, 8.0));
    rect(leds, 42, 80, 41, 6, INK);
    rect(leds, 43, 78, 39, 6, hex(0x9c98a8));
    for y in 0..2 {
        for x in 0..17 {
            leds.set(45 + x * 2 + y, 79 + y * 2, hex(0x403c58));
        }
    }
    rect(leds, 50, 83, 22, 1, hex(0x403c58));
    arm(leds, &[[105.0, 74.0], [98.0, 83.0], [82.0, 82.0]]);
    arm(leds, &[[74.0, 71.0], [70.0, 77.0], [62.0, 79.0]]);
    hand(leds, 75, 78);
    hand(leds, 56, 76);
    mug(leds, 27, 77);
    mate(leds, 113, 65);
    mate(leds, 121, 63);
    cup_noodles(leds, 134, 72);

    // Layer: light
    light(leds, hex(0x7c80a8), &[([85.0, 16.0], 50.0, hex(0xff3038)), ([44.0, 52.0], 42.0, TEAL)], |x, y| {
        is_glass(x, y) && x > 112
    });
    glow(leds, [24.0, 54.0], 34.0, GREEN * 0.12);
    glow(leds, [20.0, 22.0], 20.0, TEAL * 0.15);
    logo(leds, 12, 43, GREEN);
    steam(leds, 29, 75);
    neon(leds, "WE ARE", 85, 6);
    neon(leds, "DOOMED", 85, 16);
}

// Picture 3: a cut through the ground, with walkers above and a cosy room below

const ROOM_TOP: i32 = 41;
const ROOM_BOTTOM: i32 = 83;
const ROOM_LEFT: i32 = 12;
const ROOM_RIGHT: i32 = 148;

fn underground(leds: &mut Leds) {
    // Layer: surface
    sky(leds, 0, 34, hex(0x401878), hex(0xff7090));
    fill(leds, &Path::ellipse([76.0, 10.0], 8.0, 8.0), hex(0xffb060));
    glow(leds, [76.0, 10.0], 18.0, hex(0x804020));
    skyline(leds, 0, WIDTH, 16, 34, hex(0x9c3878), 6.0);
    skyline(leds, 0, WIDTH, 23, 34, hex(0x481858), 7.0);
    billboard(leds, 89, 6);
    walker(leds, 47, 11);
    walker(leds, 146, 15);
    for (x, y) in [(18, 5), (66, 12), (128, 5)] {
        drone(leds, x, y);
    }

    // Layer: earth
    for y in 32..HEIGHT {
        for x in 0..WIDTH {
            let surface = 33 + (noise(x as f32 * 0.12, 0.0, 2.0) * 2.0) as i32;
            if y >= surface {
                let stone = random(floor(x as f32 / 2.0), y as f32, 3.0) > 0.93;
                let color = if y == surface { hex(0x6c4058) } else { hex(0x3c2438) };
                leds.set(x, y, if stone { hex(0x583850) } else { color });
            }
        }
    }
    // What the machines were made from.
    leds.draw(SKULL, 149, 60, hex(0xb69d93));
    leds.draw(BONE, 2, 66, hex(0xb69d93));

    // Layer: room
    rect(leds, ROOM_LEFT - 4, ROOM_TOP - 4, ROOM_RIGHT - ROOM_LEFT + 8, ROOM_BOTTOM - ROOM_TOP + 8, INK);
    rect(leds, ROOM_LEFT - 3, ROOM_TOP - 3, ROOM_RIGHT - ROOM_LEFT + 6, ROOM_BOTTOM - ROOM_TOP + 6, hex(0x74789c));
    rect(leds, 16, 30, 16, 14, INK);
    rect(leds, 17, 31, 14, 13, hex(0x74789c));
    for y in ROOM_TOP..ROOM_BOTTOM {
        for x in ROOM_LEFT..ROOM_RIGHT {
            let is_joint = (y - ROOM_TOP) % 10 == 9 || (x + (y - ROOM_TOP) / 10 * 9) % 18 == 0;
            leds.set(x, y, if is_joint { hex(0x3c3458) } else { hex(0x4c4470) });
        }
    }
    rect(leds, 20, 33, 8, 11, hex(0x2c2444));
    rect(leds, 15, 29, 18, 2, METAL);
    rect(leds, 22, 27, 4, 2, INK);
    ladder(leds, 20, 33, ROOM_BOTTOM);
    rect(leds, ROOM_LEFT, ROOM_BOTTOM - 2, ROOM_RIGHT - ROOM_LEFT, 2, hex(0x70506c));

    bed(leds, 34, 60);
    // The desk with screens, and the frog in front of it
    rect(leds, 86, 71, 33, 2, WOOD * 1.2);
    rect(leds, 88, 73, 2, 8, WOOD * 0.7);
    rect(leds, 115, 73, 2, 8, WOOD * 0.7);
    crt(leds, 90, 58, 21, 13, |_, _, _| {});
    crt(leds, 109, 60, 10, 11, |leds, x, y| rect(leds, x, y, 4, 2, PINK));
    small_frog(leds, 66, 52);
    rack(leds, 122, 59, 12, 22);
    rect(leds, 135, 62, 12, 1, WOOD);
    rect(leds, 135, 71, 12, 1, WOOD);
    for (i, color) in [GREEN, ORANGE, GREEN, TEAL].into_iter().enumerate() {
        rect(leds, 136 + i as i32 * 3, 58, 2, 4, color);
        rect(leds, 136 + i as i32 * 3, 67, 2, 4, [PINK, YELLOW, LILAC, ORANGE][i]);
        rect(leds, 136 + i as i32 * 3, 74, 2, 7, hex(0xc87828));
        rect(leds, 136 + i as i32 * 3, 73, 2, 1, PAPER);
    }

    // Layer: light
    light(
        leds,
        hex(0x8c84ac),
        &[([90.0, 50.0], 44.0, hex(0xff3038)), ([42.0, 66.0], 24.0, hex(0xffa050)), ([92.0, 68.0], 20.0, TEAL)],
        |_, y| y < 33,
    );
    glow(leds, [96.0, 64.0], 13.0, GREEN * 0.4);
    rect(leds, 92, 60, 16, 7, DARK);
    leds.text(SMALL, "40C3", 93, 61, GREEN);
    neon(leds, "WE ARE DOOMED", 88, 42);
}

fn walker(leds: &mut Leds, x: i32, y: i32) {
    let (left, top) = (x as f32, y as f32);
    fill(leds, &Path::polygon(&[[left - 1.0, top + 2.0], [left - 21.0, 34.0], [left - 9.0, 34.0]]), hex(0xff7868));
    for leg in [[9.0, 3.0, 13.0], [2.0, -5.0, -3.0], [6.0, 14.0, 7.0]] {
        let knee = [left + leg[1], top + 11.0];
        let points = [[left + leg[0] - 2.0, top + 4.0], knee, [left + leg[2], 34.0]];
        line(leds, points[0], points[1], 3.0, hex(0x201030));
        line(leds, points[1], points[2], 2.0, hex(0x201030));
    }
    shape(leds, &Path::ellipse([left + 3.0, top], 9.0, 6.0), hex(0x584878));
    rect(leds, x - 3, y - 4, 10, 1, hex(0xc080a0));
    rect(leds, x - 5, y - 1, 9, 4, INK);
    rect(leds, x - 3, y, 3, 2, EYE);
    glow(leds, [left - 1.0, top + 1.0], 8.0, EYE * 0.6);
    line(leds, [left + 8.0, top - 5.0], [left + 11.0, top - 9.0], 1.0, INK);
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

fn small_frog(leds: &mut Leds, x: i32, y: i32) {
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
    rect(leds, x + 21, y + 16, 3, 2, SKIN);
    for (row, pixels) in SMALL_FROG.iter().enumerate() {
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
            leds.set(x + column as i32, y + row as i32, color);
        }
    }
}

// The frog

/// Looks to the right, or to the left with a `side` of -1. `x`, `y` is between the eyes and the mouth.
fn frog(leds: &mut Leds, x: f32, y: f32, side: f32) {
    let at = |[dx, dy]: Position| [x + side * dx, y + dy];
    let head = [
        [-14.0, 18.0],
        [-20.0, 9.0],
        [-19.0, -3.0],
        [-14.0, -12.0],
        [-6.0, -16.5],
        [1.0, -15.0],
        [4.5, -11.5],
        [9.0, -14.5],
        [15.0, -14.0],
        [21.0, -9.0],
        [22.0, -2.0],
        [22.0, 6.0],
        [19.0, 14.0],
        [9.0, 19.0],
        [-4.0, 20.0],
    ];
    shape(leds, &Path::smooth(&head).map(at), SKIN);

    // Heavy lids over eyes that bulge
    for (middle, width) in [(-3.0, 9.5), (13.5, 7.5)] {
        fill(leds, &Path::ellipse(at([middle, -5.0]), width, 7.0), LID);
        fill(leds, &Path::ellipse(at([middle + 0.5, -3.5]), width - 1.5, 4.5), WHITE);
        let lid = [[middle - width, -10.0], [middle + width, -10.0], [middle + width, -5.0], [middle - width, -5.0]];
        let brow = Path::ellipse([middle, -5.0], width - 1.0, 6.0);
        for row in rows(brow.points(), 0.0) {
            if (row as f32) < lid[2][1] {
                let half = (width - 1.0) * sqrt(max(0.0, 1.0 - pow((row as f32 + 5.5) / 6.0, 2.0)));
                line(
                    leds,
                    at([middle - half, row as f32 + 0.5]),
                    at([middle + half, row as f32 + 0.5]),
                    1.0,
                    LID * 1.15,
                );
            }
        }
        line(leds, at([middle - width + 1.0, -4.5]), at([middle + width - 1.0, -4.5]), 1.2, INK);
        fill(leds, &Path::ellipse(at([middle + 2.5, -2.0]), 2.7, 2.7), INK);
        let [shine_x, shine_y] = at([middle + 3.0, -3.0]);
        leds.set(floor(shine_x) as i32, floor(shine_y) as i32, WHITE);
    }

    // Nostrils and the big lips, with corners that hang
    for middle in [6.0, 9.0] {
        let [nose_x, nose_y] = at([middle, 4.0]);
        leds.set(floor(nose_x) as i32, floor(nose_y) as i32, LID);
    }
    let lips = [[-13.0, 13.0], [-7.0, 9.5], [3.0, 9.5], [13.0, 8.5], [20.0, 10.5]].map(at);
    curve(leds, &lips, 6.0, LIPS);
    curve(leds, &lips, 1.2, INK);
    line(leds, at([-9.0, 9.0]), at([-3.0, 7.5]), 1.0, LIPS * 1.5);
}

fn torso(leds: &mut Leds, x: f32, y: f32) {
    let at = |[dx, dy]: Position| [x + dx, y + dy];
    let shoulders = [[0.0, -3.0], [14.0, -1.0], [24.0, 4.0], [29.0, 14.0], [31.0, 30.0], [0.0, 32.0]];
    shape(leds, &Path::mirrored(&shoulders).map(at), HOODIE);
    let hood = [[0.0, -4.0], [16.0, -3.0], [19.0, 2.0], [10.0, 6.0], [0.0, 7.0]];
    fill(leds, &Path::mirrored(&hood).map(at), HOODIE * 0.6);
}

fn headphones(leds: &mut Leds, x: f32, y: f32) {
    let at = |[dx, dy]: Position| [x + dx, y + dy];
    let band =
        [[-20.0, -1.0], [-18.0, -11.0], [-10.0, -18.0], [1.0, -19.5], [11.0, -18.0], [19.0, -11.0], [21.0, -1.0]];
    curve(leds, &band.map(at), 5.0, INK);
    curve(leds, &band.map(at), 3.0, YELLOW);
    for (from, to) in [(-25.0, -18.0), (19.0, 25.0)] {
        let cup = [[from, -4.0], [to, -5.0], [to, 8.0], [from, 7.0]];
        shape(leds, &Path::smooth(&cup).map(at), YELLOW);
        fill(leds, &Path::ellipse(at([(from + to) / 2.0, 1.5]), 1.6, 4.0), PAPER);
    }
}

fn arm(leds: &mut Leds, through: &[Position]) {
    curve(leds, through, 10.0, INK);
    curve(leds, through, 8.0, HOODIE);
}

fn hand(leds: &mut Leds, x: i32, y: i32) {
    shape(leds, &Path::ellipse([x as f32 + 4.0, y as f32 + 2.0], 4.5, 2.8), SKIN);
    for finger in 0..3 {
        rect(leds, x - 1 + finger * 3, y + 3, 2, 3, SKIN);
    }
}

// Outside

fn sky(leds: &mut Leds, top: i32, bottom: i32, above: Color, below: Color) {
    for y in top..bottom {
        let down = (y - top) as f32 / (bottom - top) as f32;
        rect(leds, 0, y, WIDTH, 1, mix(above, below, down * down));
    }
}

/// Data centres, as far as the eye can see.
fn skyline(leds: &mut Leds, left: i32, right: i32, top: i32, bottom: i32, color: Color, seed: f32) {
    let mut x = left - 2;
    let mut number = 0.0;
    while x < right {
        let luck = |other: f32| random(number, seed, other);
        let width = 5 + (luck(1.0) * 7.0) as i32;
        let roof = top + (luck(2.0) * 9.0) as i32;
        rect(leds, x, roof, width, bottom - roof, color);
        if luck(3.0) > 0.6 {
            rect(leds, x + width / 2, roof - 4, 1, 4, color);
            leds.set(x + width / 2, roof - 5, EYE);
        }
        for y in (roof + 2..bottom).step_by(2) {
            for light_x in (x + 1..x + width - 1).step_by(2) {
                if random(light_x as f32, y as f32, seed) > 0.72 {
                    let color = if random(light_x as f32, y as f32, 9.0) > 0.5 { EYE } else { hex(0xffb850) };
                    leds.set(light_x, y, color * 0.75);
                }
            }
        }
        x += width + (luck(4.0) * 2.0) as i32;
        number += 1.0;
    }
}

fn billboard(leds: &mut Leds, x: i32, y: i32) {
    rect(leds, x + 16, y + 15, 3, 30, INK);
    rect(leds, x - 1, y - 1, 37, 17, INK);
    rect(leds, x, y, 35, 15, hex(0x103858));
    leds.text(SMALL, "MODEL", x + 8, y + 1, hex(0xa0f0ff));
    leds.text(SMALL, "CITIZEN", x + 5, y + 8, hex(0xa0f0ff));
}

fn drone(leds: &mut Leds, x: i32, y: i32) {
    leds.draw(DRONE, x, y, INK);
    leds.set(x + 3, y + 2, EYE);
    leds.add(x + 3, y + 3, EYE * 0.5);
}

// The bunker

fn concrete(leds: &mut Leds, color: Color, is_open: impl Fn(i32, i32) -> bool) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if is_open(x, y) {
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
            leds.set(x, y, color * shade);
        }
    }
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

fn rack(leds: &mut Leds, x: i32, y: i32, width: i32, height: i32) {
    rect(leds, x - 1, y - 1, width + 2, height + 1, INK);
    rect(leds, x, y, width, height, hex(0x505880));
    for row in (y + 1..y + height - 2).step_by(4) {
        rect(leds, x + 1, row, width - 2, 3, hex(0x1c1c34));
        for light_x in (x + 2..x + width - 2).step_by(2) {
            let luck = random(light_x as f32, row as f32, 2.0);
            if luck > 0.4 {
                leds.set(light_x, row + 1, if luck > 0.85 { ORANGE } else { GREEN });
            }
        }
    }
}

fn poster(leds: &mut Leds, x: i32, y: i32, size: i32, color: Color, picture: &[&str]) {
    rect(leds, x - 1, y - 1, size + 2, size + 2, INK);
    rect(leds, x, y, size, size, color);
    leds.draw(picture, x + 2, y + 2, DARK);
}

fn crt(leds: &mut Leds, x: i32, y: i32, width: i32, height: i32, show: impl Fn(&mut Leds, i32, i32)) {
    rect(leds, x - 1, y - 1, width + 2, height + 2, INK);
    rect(leds, x, y, width, height, hex(0xb0a898));
    rect(leds, x, y + height - 2, width, 2, hex(0x787084));
    rect(leds, x + 2, y + 2, width - 4, height - 6, DARK * 2.0);
    leds.set(x + width - 3, y + height - 2, GREEN);
    show(leds, x + 3, y + 3);
}

fn code(leds: &mut Leds, x: i32, y: i32, width: i32, height: i32, seed: f32) {
    for row in (0..height).step_by(2) {
        let luck = |other: f32| random(row as f32, seed, other);
        let indent = (luck(1.0) * 3.0) as i32 * 2;
        let color = [GREEN, GREEN, TEAL, PAPER, PINK][(luck(2.0) * 5.0) as usize % 5];
        let end = indent + 3 + (luck(3.0) * (width - indent - 3) as f32) as i32;
        for column in indent..min(end as f32, width as f32) as i32 {
            if random(column as f32, row as f32, seed) > 0.2 {
                leds.set(x + column, y + row, color);
            }
        }
    }
}

/// The eye of 40C3. Its cube has slanted characters, which nobody can read with so few LEDs.
fn logo(leds: &mut Leds, x: i32, y: i32, color: Color) {
    leds.draw(SMALL_LOGO, x + 2, y, color);
    leds.text(BIG, "40C3", x + (23 - text_width(BIG, "40C3")) / 2, y + 13, color);
}

fn radio(leds: &mut Leds, x: i32, y: i32) {
    line(leds, [x as f32 + 26.0, y as f32], [x as f32 + 32.0, y as f32 - 11.0], 1.0, PAPER);
    rect(leds, x - 1, y - 1, 30, 16, INK);
    rect(leds, x, y, 28, 14, hex(0xd04858));
    rect(leds, x, y, 28, 1, hex(0xff8890));
    for left in [x + 5, x + 23] {
        fill(leds, &Path::ellipse([left as f32, y as f32 + 8.0], 4.0, 4.0), INK);
        rect(leds, left - 1, y + 7, 2, 2, PAPER);
    }
    rect(leds, x + 10, y + 3, 8, 4, YELLOW);
    rect(leds, x + 11, y + 10, 2, 2, PAPER);
    rect(leds, x + 15, y + 10, 2, 2, PAPER);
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

fn cup_noodles(leds: &mut Leds, x: i32, y: i32) {
    let (left, top) = (x as f32, y as f32);
    let cup = [[left, top], [left + 13.0, top], [left + 11.0, top + 12.0], [left + 2.0, top + 12.0]];
    line(leds, [left + 4.0, top], [left + 12.0, top - 9.0], 1.0, WOOD * 1.4);
    line(leds, [left + 7.0, top], [left + 15.0, top - 8.0], 1.0, WOOD * 1.4);
    shape(leds, &Path::polygon(&cup), PAPER);
    rect(leds, x + 1, y + 4, 11, 4, PINK);
    rect(leds, x, y, 13, 1, YELLOW);
}

// Light

const NEON_GAP: i32 = 2;
const NEON_SPACE: i32 = 4;

/// A tube bent into letters. `middle` is the middle of the text.
fn neon(leds: &mut Leds, text: &str, middle: i32, y: i32) {
    let advance = |letter: u8| neon_letter(letter).first().map_or(NEON_SPACE, |row| row.len() as i32 + NEON_GAP);
    let width = text.bytes().map(advance).sum::<i32>() - NEON_GAP;
    // The light on the wall comes first, so it never covers the tube.
    for is_tube in [false, true] {
        let mut x = middle - width / 2;
        for letter in text.bytes() {
            for (row, pixels) in neon_letter(letter).iter().enumerate() {
                for (column, _) in pixels.bytes().enumerate().filter(|&(_, pixel)| pixel == b'#') {
                    let (x, y) = (x + column as i32, y + row as i32);
                    if is_tube {
                        leds.set(x, y, NEON_CORE);
                    } else {
                        redden(leds, x, y);
                    }
                }
            }
            x += advance(letter);
        }
    }
}

/// Mixes instead of adding, because red light on a blue wall would turn pink.
fn redden(leds: &mut Leds, x: i32, y: i32) {
    for near_y in y - 7..=y + 7 {
        for near_x in x - 7..=x + 7 {
            let distance = hypot((near_x - x) as f32, (near_y - y) as f32) / 7.0;
            let strength = max(0.0, 1.0 - distance);
            leds.set(near_x, near_y, mix(leds.get(near_x, near_y), NEON * 0.5, 0.1 * strength * strength));
        }
    }
}

fn neon_letter(letter: u8) -> &'static [&'static str] {
    match letter {
        b'W' => &["#.....#", "#.....#", "#.....#", "#..#..#", "#..#..#", "#..#..#", "#..#..#", "#..#..#", ".##.##."],
        b'E' => &["#####", "#....", "#....", "#....", "####.", "#....", "#....", "#....", "#####"],
        b'A' => &[".####.", "#....#", "#....#", "#....#", "######", "#....#", "#....#", "#....#", "#....#"],
        b'R' => &["#####.", "#....#", "#....#", "#....#", "#####.", "#.#...", "#..#..", "#...#.", "#....#"],
        b'D' => &["####..", "#...#.", "#....#", "#....#", "#....#", "#....#", "#....#", "#...#.", "####.."],
        b'O' => &[".####.", "#....#", "#....#", "#....#", "#....#", "#....#", "#....#", "#....#", ".####."],
        b'M' => &["#.....#", "##...##", "#.#.#.#", "#..#..#", "#..#..#", "#.....#", "#.....#", "#.....#", "#.....#"],
        _ => &[],
    }
}

/// Dims everything except for what is outside, and adds coloured light: position, size and colour.
fn light(leds: &mut Leds, base: Color, lamps: &[(Position, f32, Color)], is_outside: impl Fn(i32, i32) -> bool) {
    for i in 0..leds.len() {
        let [x, y] = leds.position(i);
        if is_outside(x as i32, y as i32) {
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

/// A screen that shines at a face from below.
fn screen_light(leds: &mut Leds, middle: f32, top: i32, bottom: i32, half: f32) {
    for y in top..bottom {
        for x in (middle - half) as i32..(middle + half) as i32 {
            let from_x = (x as f32 - middle) / half;
            let down = (y - top) as f32 / (bottom - top) as f32;
            leds.add(x, y, TEAL * (0.2 * max(0.0, 1.0 - from_x * from_x) * down));
        }
    }
}

fn steam(leds: &mut Leds, x: i32, bottom: i32) {
    for left in [x, x + 4] {
        for y in 0..11 {
            let wave = 1.4 * sin(y as f32 * 0.8 + left as f32);
            leds.add(left + floor(wave + 0.5) as i32, bottom - y, PAPER * (0.5 * (1.0 - y as f32 / 11.0)));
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

const STAR: &[&str] = &[
    "....#....",
    "....#....",
    "...###...",
    "#########",
    ".#######.",
    "..#####..",
    "..#####..",
    ".##...##.",
    ".#.....#.",
];

const ROCKET: &[&str] = &[
    "....#....",
    "...###...",
    "..##.##..",
    "..#...#..",
    "..##.##..",
    ".#######.",
    "##.###.##",
    "#..###..#",
    "....#....",
];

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
