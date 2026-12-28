//! Uses every function at least once. Every frame only depends on the time, because the chip starts at any of them.

use flickerbug::*;

const FACE: &[&str] = &["#..#", "", "#..#", ".##."];
const TINT: &[(u32, Color, Ease)] = &[(0, hex(0xff8000), Ease::Smooth), (1500, hex(0x0040ff), Ease::Hold)];

fn main() {
    let mut leds = panel!(24, 9);
    loop {
        let ms = millis() % 2000;
        let t = ms as f32 / 1000.0;
        let amount = keyed(ms, &[(100, 0.0, Ease::Linear), (700, 1.0, Ease::Hold), (1300, 0.2, Ease::Linear)]);
        let tint = keyed(ms, TINT);

        leds.fill(rgb(0.0, 0.1, 0.0));
        leds.fade(0.5);
        for y in 0..leds.height {
            for x in 0..leds.width {
                leds.add(x, y, pixel(x as f32, y as f32, t, amount));
            }
        }
        leds.draw(FACE, 19, -1, tint);
        leds.draw(FACE, -2, 3, mix(tint, WHITE, 0.5));
        leds.text(BIG, "Hé!", 12 - (ms / 100) as i32, 1, CYAN);
        leds.text(SMALL, "ok", 24 - text_width(SMALL, "ok"), 4, leds.get(0, 0) + PINK);
        leds.set(-1, 0, RED);
        leds.set(23, 8, RED);
        leds[0] *= 0.5;
        leds.show();
    }
}

fn pixel(x: f32, y: f32, t: f32, amount: f32) -> Color {
    let angle = atan2(y - 2.0, x - 4.0);
    let distance = hypot(x - 4.0, y - 2.0);
    let wave = sin(angle * 3.0 + t) * cos(distance) / 2.0 + 0.5;
    let grain = noise(x * 0.5, y * 0.5, t) * random(x, y, floor(t * 10.0));
    let shaped = pow(abs(wave), 1.5) + sqrt(distance) * 0.1 - exp(-distance);
    let limited = clamp(min(max(shaped, grain), 0.9), 0.1, 1.0);
    let base = hsv(fract(x / 24.0 + t * 0.5), 0.8, lerp(limited, grain, amount));
    let shade = smoothstep(0.0, 9.0, y) * 0.5 + bitmap_at(FACE, x - 1.0, y) * 0.2 + text_at(SMALL, "7", x - 8.0, y - 3.0);
    base * 0.5 + 0.3 * base * (x % 3.0) - rgb(0.1, 0.0, 0.1) + WHITE * (shade * 0.2)
}
