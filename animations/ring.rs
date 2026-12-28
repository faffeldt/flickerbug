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
        let progress = (millis() % LOOP_MS) as f32 / LOOP_MS as f32;

        // The ring grows from the centre, changes its colour and fades.
        let radius = LARGEST_RADIUS * smoothstep(0.0, 1.0, progress);
        let ring_color = mix(YOUNG_RING, OLD_RING, min(1.0, progress * 1.5)) * (1.0 - progress);
        // The clouds change back and forth, so the end of the loop meets its start.
        let cloud_time = 1.0 + sin(progress * TAU);

        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            let cloud = noise(x * 0.25, y * 0.25, cloud_time);
            let from_ring = abs(hypot(x - 7.5, y - 7.5) - radius);
            let glow = 1.0 - smoothstep(0.0, THICKNESS, from_ring);
            leds[i] = BACKDROP_COLOR * (cloud * cloud) + ring_color * glow;
        }
        leds.show();
    }
}
