use flickerbug::*;

fn main() {
    let mut leds = strips!(
        11,
        5,
        [
            Strip { leds: 12, path: &[[0.0, 0.0], [10.0, 0.0], [10.0, 4.0]] },
            Strip { leds: 1, path: &[[5.0, 2.5]] },
            Strip { leds: 7, path: &[[0.0, 4.0], [3.0, 2.0], [3.0, 2.0], [6.0, 4.0]] },
        ],
    );
    leds.target_fps(120);
    let count = leds.len() as f32;
    loop {
        let t = seconds();
        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            leds[i] = hsv(x * 0.1 + t, 1.0, 0.2 + y * 0.2);
            leds[i] += BLUE * fract(i as f32 / count + t) * 0.5;
        }
        leds.show();
    }
}
