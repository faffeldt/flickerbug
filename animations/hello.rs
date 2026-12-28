//! A text that scrolls from right to left, with a heart at its end. The best place to start.
//!
//! Shows how to
//! - write text and draw a small bitmap,
//! - remember something from one frame to the next,
//! - print to the console.

use flickerbug::*;

const MESSAGE: &str = "Hello!";
const SECONDS_PER_COLOR: f32 = 10.0;
/// Each `#` is an LED that lights up. Bitmaps are just text, so you can draw them right here.
const HEART: [&str; 5] = [
    ".#.#.",
    "#####",
    "#####",
    ".###.",
    "..#..",
];

fn main() {
    let mut leds = panel!(32, 9);
    // Text that moves by one LED at a time does not get smoother with more frames, so 20 per second are enough.
    leds.target_fps(20);
    // These live outside of the loop, so they keep their value from frame to frame.
    // The text starts just outside of the right edge.
    let mut x = leds.width;
    let mut rounds = 0;
    loop {
        // The LEDs keep what was drawn before. Without this the text would leave a trail.
        leds.clear();

        // The first number of `hsv` is the hue. It goes around the rainbow once while it grows by 1.
        let color = hsv(seconds() / SECONDS_PER_COLOR, 0.8, 1.0);
        leds.text(BIG, MESSAGE, x, 1, color);

        // The width depends on the text, so ask for it. Change MESSAGE and the heart moves along.
        let heart_x = x + text_width(BIG, MESSAGE) + 2;
        leds.draw(&HEART, heart_x, 2, RED);

        // Nothing is visible until here: this sends the finished frame to the LEDs.
        leds.show();
        // Sets the speed: one LED to the left each time.
        sleep_ms(40);

        x -= 1;
        // The heart is 5 wide, so now it has left the panel completely.
        if heart_x < -5 {
            x = leds.width;
            rounds += 1;
            // Shows up in the console below the code.
            println!("round {rounds} after {} ms", millis());
        }
    }
}
