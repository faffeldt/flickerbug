//! A fire that burns at the bottom.
//!
//! Shows how to
//! - make something natural out of noise,
//! - turn one number, here the heat, into colours,
//! - loop noise, which never repeats by itself.

use flickerbug::*;

const LOOP_SECONDS: f32 = 4.0;
const CORE: Color = hex(0xffe080);
const FLAME: Color = hex(0xff3800);
/// Higher values make higher flames.
const FLAME_HEIGHT: f32 = 1.5;
/// How fast the flames rise.
const SPEED: f32 = 3.0;

fn main() {
    let mut leds = panel!(16, 16);
    let height = leds.height as f32;
    loop {
        let t = seconds() % LOOP_SECONDS;

        for i in 0..leds.len() {
            let [x, y] = leds.position(i);

            // Noise makes the flames: it changes smoothly from place to place, like clouds.
            // Adding time to `y` moves the pattern up. Time as the third number also changes its shape on the way.
            let flames = |t: f32| noise(x * 0.4, y * 0.35 + t * SPEED, t);
            // Noise never repeats. So the flames slowly blend into those from one loop earlier, and at the end only
            // those are left. They lead exactly to the start, which hides the jump.
            let flame = lerp(flames(t), flames(t - LOOP_SECONDS), t / LOOP_SECONDS);
            // `y` grows downwards, so it is hotter at the bottom. The noise pushes the heat up and down, and that makes
            // the outline of the flames.
            let heat = (y + 1.0) / height * FLAME_HEIGHT - 0.9 + 0.9 * flame;

            // From heat to colour, as in real fire: first black turns into red, only the hottest parts glow yellow.
            // A negative heat gives a negative colour, and LEDs show that as black.
            leds[i] = if heat < 0.6 { FLAME * (heat / 0.6) } else { mix(FLAME, CORE, min(1.0, (heat - 0.6) / 0.4)) };
        }
        leds.show();
    }
}
