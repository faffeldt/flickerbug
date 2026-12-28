//! A ring that grows over dark clouds.
//!
//! Shows how to
//! - draw a shape by its distance to each LED, which gives soft edges for free,
//! - make a loop without a visible jump.

use core::f32::consts::TAU;

use flickerbug::*;

const LOOP_MS: u32 = 2400;
const BACKDROP_COLOR: Color = hex(0x10204a);
const YOUNG_RING: Color = hex(0xffc020);
const OLD_RING: Color = hex(0xff2060);
const LARGEST_RADIUS: f32 = 13.0;
const THICKNESS: f32 = 2.5;

fn main() {
    let mut leds = panel!(16, 16);
    loop {
        // Goes from 0 to 1 and starts again. Everything below depends only on this, so it always takes LOOP_MS,
        // however many frames the chip manages in that time.
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;

        // The ring grows from the centre, changes its colour and fades.
        // `smoothstep` starts and ends gently, which looks more natural than a constant speed.
        // At the end the light is 0, so nobody sees that the radius jumps back.
        let radius = LARGEST_RADIUS * smoothstep(0.0, 1.0, progress);
        let ring_color = mix(YOUNG_RING, OLD_RING, min(1.0, progress * 1.5)) * (1.0 - progress);
        // Noise never repeats, so just counting up would make a visible jump at the end of the loop.
        // A sine goes forth and back instead, and ends where it started.
        let cloud_time = 1.0 + sin(progress * TAU);

        for i in 0..leds.len() {
            // What each LED shows depends only on where it is.
            let [x, y] = leds.position(i);
            let cloud = noise(x * 0.25, y * 0.25, cloud_time);
            // `hypot` is the distance from the centre, which is at 7.5 because the LEDs go from 0 to 15.
            // Without the radius it is the distance from the ring itself.
            let from_ring = abs(hypot(x - 7.5, y - 7.5) - radius);
            // Full light on the ring and none from THICKNESS on, with a soft edge in between.
            let glow = 1.0 - smoothstep(0.0, THICKNESS, from_ring);
            // Light adds up. The square makes dark clouds even darker, for more contrast.
            leds[i] = BACKDROP_COLOR * (cloud * cloud) + ring_color * glow;
        }
        leds.show();
    }
}
