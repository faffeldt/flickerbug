//! Draws frames side by side in one PNG, so an agent can see motion in a single image.

use rgb::RGB8;

use crate::player::Player;

const MAX_SIZE: usize = 1200;
const MAX_PITCH: usize = 40;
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

/// One labelled cell per time in milliseconds, in reading order.
pub fn draw(player: &Player, times: &[u32]) -> Vec<u8> {
    let (columns, pitch) = layout(player, times.len());
    let cell_width = player.width * pitch + GAP;
    let cell_height = player.height * pitch + GAP + LABEL_HEIGHT;
    let mut image = Image::new(
        columns * cell_width + GAP,
        times.len().div_ceil(columns) * cell_height + GAP,
    );

    for (cell, &t_ms) in times.iter().enumerate() {
        let left = GAP + cell % columns * cell_width;
        let top = GAP + cell / columns * cell_height;
        image.number(left, top, t_ms);
        let spacing = pitch / 8;
        for (i, led) in player.frame(t_ms).into_iter().enumerate() {
            image.square(
                left + i % player.width * pitch,
                top + LABEL_HEIGHT + i / player.width * pitch,
                pitch - spacing,
                led,
            );
        }
    }
    image.to_png()
}

fn layout(player: &Player, cells: usize) -> (usize, usize) {
    let pitch = |columns: usize| {
        let rows = cells.div_ceil(columns);
        let across = (MAX_SIZE / columns).saturating_sub(GAP) / player.width;
        let down = (MAX_SIZE / rows).saturating_sub(GAP + LABEL_HEIGHT) / player.height;
        across.min(down).clamp(1, MAX_PITCH)
    };
    (1..=cells)
        .rev()
        .map(|columns| (columns, pitch(columns)))
        .max_by_key(|(_, pitch)| *pitch)
        .expect("a sheet has at least one cell")
}

struct Image {
    width: usize,
    height: usize,
    pixels: Vec<RGB8>,
}

impl Image {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![BACKGROUND; width * height],
        }
    }

    fn square(&mut self, left: usize, top: usize, size: usize, color: RGB8) {
        for y in top..(top + size).min(self.height) {
            for x in left..(left + size).min(self.width) {
                self.pixels[y * self.width + x] = color;
            }
        }
    }

    fn number(&mut self, left: usize, top: usize, number: u32) {
        for (i, digit) in number.to_string().bytes().enumerate() {
            for (row, bits) in DIGITS[(digit - b'0') as usize].iter().enumerate() {
                for column in (0..3).filter(|column| bits >> (2 - column) & 1 == 1) {
                    self.square(
                        left + (i * 4 + column) * DIGIT_SCALE,
                        top + row * DIGIT_SCALE,
                        DIGIT_SCALE,
                        LABEL,
                    );
                }
            }
        }
    }

    fn to_png(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        let pixels: Vec<u8> = self.pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&pixels))
            .expect("writing to memory cannot fail");
        bytes
    }
}
