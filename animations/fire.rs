use flickerbug::*;

const LOOP_SECONDS: f32 = 4.0;
const CORE: Color = hex(0xffe080);
const FLAME: Color = hex(0xff3800);
const FLAME_HEIGHT: f32 = 1.5;
const SPEED: f32 = 3.0;

fn main() {
    let mut leds = panel!(16, 16);
    let height = leds.height as f32;
    loop {
        let t = seconds() % LOOP_SECONDS;

        for i in 0..leds.len() {
            let [x, y] = leds.position(i);

            // Hot at the bottom, with rising flames. They fade into the ones before the start, so the loop has no jump.
            let flames = |t: f32| noise(x * 0.4, y * 0.35 + t * SPEED, t);
            let flame = lerp(flames(t), flames(t - LOOP_SECONDS), t / LOOP_SECONDS);
            let heat = (y + 1.0) / height * FLAME_HEIGHT - 0.9 + 0.9 * flame;

            leds[i] = if heat < 0.6 { FLAME * (heat / 0.6) } else { mix(FLAME, CORE, min(1.0, (heat - 0.6) / 0.4)) };
        }
        leds.show();
    }
}
