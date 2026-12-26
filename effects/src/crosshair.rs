use crate::{Frame, RGB8};

const COLUMN_STEP_MS: u32 = 125;
const ROW_STEP_MS: u32 = 250;

/// A red column sweeps right and a green row sweeps down, each fading out behind itself.
/// The origin stays blue.
pub fn render(t_ms: u32, frame: &mut Frame) {
    let (width, height) = (frame.width(), frame.height());
    let column = (t_ms / COLUMN_STEP_MS) as usize % width;
    let row = (t_ms / ROW_STEP_MS) as usize % height;

    for y in 0..height {
        for x in 0..width {
            let r = trail(column, x, width);
            let g = trail(row, y, height);
            frame.set(x, y, RGB8 { r, g, b: 0 });
        }
    }
    frame.set(0, 0, RGB8 { r: 0, g: 0, b: 255 });
}

fn trail(head: usize, position: usize, length: usize) -> u8 {
    let distance_behind = (head + length - position) % length;
    255u8.checked_shr(distance_behind as u32).unwrap_or(0)
}
