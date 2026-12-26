use matrix_effects::{Frame, crosshair::render};

const WIDTH: usize = 16;
const HEIGHT: usize = 16;

fn main() {
    flickerbug::run(WIDTH, HEIGHT, |t_ms, leds| {
        render(t_ms, &mut Frame::new(WIDTH, HEIGHT, leds));
    });
}
