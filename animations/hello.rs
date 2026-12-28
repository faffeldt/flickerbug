use flickerbug::*;

const MESSAGE: &str = "Hello!";
const SECONDS_PER_COLOR: f32 = 10.0;
const HEART: [&str; 5] = [
    ".#.#.",
    "#####",
    "#####",
    ".###.",
    "..#..",
];

fn main() {
    let mut leds = panel!(32, 9);
    leds.target_fps(20);
    let mut x = leds.width;
    let mut rounds = 0;
    loop {
        leds.clear();
        let color = hsv(seconds() / SECONDS_PER_COLOR, 0.8, 1.0);
        leds.text(BIG, MESSAGE, x, 1, color);

        let heart_x = x + text_width(BIG, MESSAGE) + 2;
        leds.draw(&HEART, heart_x, 2, RED);
        leds.show();
        sleep_ms(40);

        x -= 1;
        if heart_x < -5 {
            x = leds.width;
            rounds += 1;
            println!("round {rounds} after {} ms", millis());
        }
    }
}
