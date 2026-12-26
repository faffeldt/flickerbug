use matrix_effects::{Frame, RGB8, crosshair};

const WIDTH: usize = 8;
const HEIGHT: usize = 4;

fn render(t_ms: u32) -> [[RGB8; WIDTH]; HEIGHT] {
    let mut leds = [RGB8::default(); WIDTH * HEIGHT];
    crosshair::render(t_ms, &mut Frame::new(WIDTH, HEIGHT, &mut leds));
    core::array::from_fn(|y| core::array::from_fn(|x| leds[y * WIDTH + x]))
}

fn red_column(t_ms: u32) -> Option<usize> {
    render(t_ms)[1].iter().position(|led| led.r == 255)
}

fn green_row(t_ms: u32) -> Option<usize> {
    render(t_ms).iter().position(|row| row[1].g == 255)
}

#[test]
fn red_column_sweeps_right_and_wraps() {
    let columns = [0, 125, 250, 875, 1000].map(red_column);
    assert_eq!(columns, [0, 1, 2, 7, 0].map(Some));
}

#[test]
fn green_row_sweeps_down_and_wraps() {
    let rows = [0, 250, 500, 750, 1000].map(green_row);
    assert_eq!(rows, [0, 1, 2, 3, 0].map(Some));
}

#[test]
fn trails_fade_behind_the_direction_of_travel() {
    let leds = render(500);
    assert!(leds[1][4].r > leds[1][3].r && leds[1][3].r > leds[1][2].r);
    assert!(leds[2][1].g > leds[1][1].g && leds[1][1].g > leds[0][1].g);
}

#[test]
fn origin_is_always_blue() {
    for t_ms in [0, 125, 1000, u32::MAX] {
        assert_eq!(render(t_ms)[0][0], RGB8 { r: 0, g: 0, b: 255 });
    }
}
