use flickerbug::*;

const LOOP_MS: u32 = 2400;
const BACKDROP_COLOR: Color = hex(0x10204a);
const THICKNESS: f32 = 2.5;

fn main() {
    let mut leds = panel!(16, 16);
    loop {
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;
        let ring_color = keyed(ms, &[(0, hex(0xffc020), Ease::Linear), (1600, hex(0xff2060), Ease::Linear)]);
        let radius = keyed(ms, &[(0, 0.0, Ease::Smooth), (2400, 13.0, Ease::Linear)]);

        for row in 0..leds.height {
            for column in 0..leds.width {
                let x = column as f32;
                let y = row as f32;
                let color = {
                    // Layer: backdrop
                    // `swing` is sin(progress * 6.2832) as a polynomial. With that, and with an `abs`
                    // around a value that is never negative anyway, the compiler can compute the part of the noise that
                    // depends on time once per frame.
                    let turn = progress - 0.5;
                    let square = turn * turn;
                    let swing = turn * (square - 0.25) * (25.12 - square * (63.95 - square * 56.17));
                    let cloud = noise(x * 0.25, y * 0.25, abs(swing + 1.0));
                    let backdrop = BACKDROP_COLOR * (cloud * cloud);

                    // Layer: ring
                    // Squared distances tell which LEDs it touches, only those need the root.
                    let inner = max(radius - THICKNESS, 0.0);
                    let outer = radius + THICKNESS;
                    let from_center_x = x - 7.5;
                    let from_center_y = y - 7.5;
                    let distance_squared = from_center_x * from_center_x + from_center_y * from_center_y;

                    if distance_squared > inner * inner && distance_squared < outer * outer {
                        let off = abs(sqrt(distance_squared) - radius) * (1.0 / THICKNESS);
                        let glow = 1.0 - off * off * (3.0 - (off + off));
                        backdrop + ring_color * (1.0 - progress) * glow
                    } else {
                        backdrop
                    }
                };
                leds.set(column, row, color);
            }
        }
        leds.show();
    }
}
