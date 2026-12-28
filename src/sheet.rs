//! Draws frames side by side in one PNG, so an agent can see motion in a single image.

use rgb::RGB8;

use crate::{image::Image, player::Player};

const MAX_SIZE: usize = 1200;
const MAX_PITCH: f32 = 40.0;
const GAP: usize = 12;
const LABEL_HEIGHT: usize = 18;
const DIGIT_SCALE: usize = 2;
const BACKGROUND: RGB8 = RGB8 {
    r: 40,
    g: 40,
    b: 40,
};
const LABEL: RGB8 = RGB8 {
    r: 230,
    g: 230,
    b: 230,
};

/// Rows of 3 bits per digit.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

pub struct Sheet {
    pub png: Vec<u8>,
    /// Of each frame, in milliseconds.
    pub times: Vec<u32>,
    /// See `Frames`.
    pub is_fresh: bool,
    pub printed: String,
}

/// One labelled cell per frame in reading order, evenly spaced from one time to another.
pub fn draw(player: &Player, from_ms: u32, to_ms: u32, count: u32) -> Result<Sheet, String> {
    // The same times as in frames.js.
    let step = |i: u32| (u64::from(to_ms - from_ms) * u64::from(i) / u64::from(count)) as u32;
    let times: Vec<u32> = (0..count).map(|i| from_ms + step(i)).collect();
    let mut frames = player.play(from_ms, to_ms, count)?;
    let (columns, pitch) = layout(player, times.len());
    let width = (player.layout.width as f32 * pitch).ceil() as usize;
    let height = (player.layout.height as f32 * pitch).ceil() as usize;
    let cell_width = width + GAP;
    let cell_height = height + GAP + LABEL_HEIGHT;
    let mut image = Image::new(
        columns * cell_width + GAP,
        times.len().div_ceil(columns) * cell_height + GAP,
        BACKGROUND,
    );

    for (cell, (&t_ms, leds)) in times.iter().zip(&mut frames).enumerate() {
        let left = GAP + cell % columns * cell_width;
        let top = GAP + cell / columns * cell_height;
        label(&mut image, left, top, t_ms);
        let top = top + LABEL_HEIGHT;
        image.rectangle(left, top, width, height, RGB8::default());
        image.leds(left, top, pitch, &player.layout, &leds?);
    }
    Ok(Sheet {
        png: to_png(&image),
        times,
        is_fresh: frames.is_fresh,
        printed: std::mem::take(&mut frames.printed),
    })
}

/// The number of columns and pixels per LED that show the cells as large as possible.
fn layout(player: &Player, cells: usize) -> (usize, f32) {
    let pitch = |columns: usize| {
        let rows = cells.div_ceil(columns);
        let across = (MAX_SIZE / columns - GAP) as f32 / player.layout.width as f32;
        let down = (MAX_SIZE / rows).saturating_sub(GAP + LABEL_HEIGHT).max(1) as f32
            / player.layout.height as f32;
        let pitch = across.min(down).min(MAX_PITCH);
        if pitch > 1.0 { pitch.floor() } else { pitch }
    };
    (1..=cells)
        .rev()
        .map(|columns| (columns, pitch(columns)))
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .expect("a sheet has at least one cell")
}

fn label(image: &mut Image, left: usize, top: usize, number: u32) {
    for (i, digit) in number.to_string().bytes().enumerate() {
        for (row, bits) in DIGITS[(digit - b'0') as usize].iter().enumerate() {
            for column in (0..3).filter(|column| bits >> (2 - column) & 1 == 1) {
                image.rectangle(
                    left + (i * 4 + column) * DIGIT_SCALE,
                    top + row * DIGIT_SCALE,
                    DIGIT_SCALE,
                    DIGIT_SCALE,
                    LABEL,
                );
            }
        }
    }
}

fn to_png(image: &Image) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&image.pixels))
        .expect("writing to memory cannot fail");
    bytes
}
