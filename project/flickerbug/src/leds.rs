use core::{
    cell::UnsafeCell,
    mem::swap,
    ops::{Index, IndexMut},
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};

use rgb::RGB8;

use crate::{BLACK, Color, board, font::Font, hypot, min};

const MAX_SIDE: usize = 4096;
const MAX_LEDS: usize = 1 << 20;

/// The LEDs of a panel or of strips. Draw into it, then call [`show`](Leds::show).
///
/// `leds[i]` is the colour of an LED by its number on the data line, to read or change it.
/// On a panel that is `y * width + x`.
pub struct Leds {
    /// Of the panel, or of the area the strips are in.
    pub width: i32,
    pub height: i32,
    colors: &'static mut [Color],
    next: &'static mut [RGB8],
    sent: &'static mut [RGB8],
    positions: Option<&'static [Position]>,
}

/// `[x, y]`, counted in LEDs from the top left.
pub type Position = [f32; 2];

/// LEDs along a line, for [`strips!`](crate::strips).
pub struct Strip {
    /// Spread evenly from the first to the last point.
    pub leds: usize,
    /// The corners of the line, from `[0.0, 0.0]` to `[width - 1.0, height - 1.0]`.
    pub path: &'static [Position],
}

/// The memory behind [`Leds`]. It is static, so the linker knows if it is too much for a chip.
#[doc(hidden)]
pub struct Memory<const LEDS: usize, const POSITIONS: usize> {
    colors: UnsafeCell<[Color; LEDS]>,
    next: UnsafeCell<[RGB8; LEDS]>,
    sent: UnsafeCell<[RGB8; LEDS]>,
    positions: UnsafeCell<[Position; POSITIONS]>,
}

/// `take` hands it out only once.
unsafe impl<const LEDS: usize, const POSITIONS: usize> Sync for Memory<LEDS, POSITIONS> {}

static IS_TAKEN: AtomicBool = AtomicBool::new(false);

impl<const LEDS: usize, const POSITIONS: usize> Default for Memory<LEDS, POSITIONS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const LEDS: usize, const POSITIONS: usize> Memory<LEDS, POSITIONS> {
    pub const fn new() -> Self {
        Self {
            colors: UnsafeCell::new([BLACK; LEDS]),
            next: UnsafeCell::new([RGB8::new(0, 0, 0); LEDS]),
            sent: UnsafeCell::new([RGB8::new(0, 0, 0); LEDS]),
            positions: UnsafeCell::new([[0.0; 2]; POSITIONS]),
        }
    }

    /// `strips` is empty for a panel.
    #[inline]
    pub fn take(&'static self, width: usize, height: usize, strips: &[Strip]) -> Leds {
        assert!(!IS_TAKEN.load(Relaxed), "there can only be one panel! or strips!, before the loop");
        IS_TAKEN.store(true, Relaxed);
        let mut spacing = 1.0;
        let positions = if strips.is_empty() {
            None
        } else {
            let all = unsafe { &mut *self.positions.get() };
            let mut rest = &mut all[..];
            for (i, strip) in strips.iter().enumerate() {
                let (own, others) = rest.split_at_mut(strip.leds);
                spacing = min(spacing, place(i, strip, width, height, own));
                rest = others;
            }
            Some(&all[..])
        };
        board::start(width, height, LEDS, positions, spacing);
        Leds {
            width: width as i32,
            height: height as i32,
            colors: unsafe { &mut *self.colors.get() },
            next: unsafe { &mut *self.next.get() },
            sent: unsafe { &mut *self.sent.get() },
            positions,
        }
    }
}

/// Spreads the LEDs evenly along the path and returns the distance between two of them.
fn place(i: usize, strip: &Strip, width: usize, height: usize, positions: &mut [Position]) -> f32 {
    let (right, bottom) = ((width - 1) as f32, (height - 1) as f32);
    for [x, y] in strip.path {
        assert!(
            (0.0..=right).contains(x) && (0.0..=bottom).contains(y),
            "strip {i}: the point [{x:?}, {y:?}] is outside of [0.0, 0.0] to [{right:?}, {bottom:?}]"
        );
    }
    let length = |ends: &[Position]| hypot(ends[1][0] - ends[0][0], ends[1][1] - ends[0][1]);
    let total: f32 = strip.path.windows(2).map(length).sum();
    let [first, .., last] = positions else {
        positions[0] = *strip.path.first().expect("a strip needs a path");
        return 1.0;
    };
    assert!(total > 0.0, "strip {i}: more than one LED needs a path with two different points");
    *first = strip.path[0];
    *last = strip.path[strip.path.len() - 1];

    let step = total / (strip.leds - 1) as f32;
    let mut lines = strip.path.windows(2).filter(|ends| length(ends) > 0.0).peekable();
    let mut line_start = 0.0;
    for led in 1..strip.leds - 1 {
        let along = led as f32 * step;
        while let Some(line) = lines.next_if(|line| along > line_start + length(line)) {
            line_start += length(line);
            if lines.peek().is_none() {
                positions[led..strip.leds - 1].fill(line[1]);
                return step;
            }
        }
        let line = lines.peek().expect("the loop above stops at the last line");
        let amount = (along - line_start) / length(line);
        positions[led] = [0, 1].map(|axis| line[0][axis] + (line[1][axis] - line[0][axis]) * amount);
    }
    step
}

#[doc(hidden)]
pub const fn panel_leds(width: usize, height: usize) -> usize {
    assert!(
        width >= 1 && width <= MAX_SIDE && height >= 1 && height <= MAX_SIDE,
        "width and height must be between 1 and 4096"
    );
    assert!(width * height <= MAX_LEDS, "an animation can have up to 1048576 LEDs");
    width * height
}

#[doc(hidden)]
pub const fn strip_leds(strips: &[Strip]) -> usize {
    let mut leds: usize = 0;
    let mut i = 0;
    while i < strips.len() {
        assert!(strips[i].leds > 0, "a strip needs at least one LED");
        leds = leds.saturating_add(strips[i].leds);
        i += 1;
    }
    assert!(leds > 0, "there are no strips");
    assert!(leds <= MAX_LEDS, "an animation can have up to 1048576 LEDs");
    leds
}

/// Creates the [`Leds`] of a full panel, `panel!(width, height)`.
///
/// The LEDs are in rows from the top left. A straight strip is a panel with a height of 1.
/// Call it once, before the loop.
///
/// ```
/// let mut leds = panel!(16, 16);
/// ```
#[macro_export]
macro_rules! panel {
    ($width:expr, $height:expr $(,)?) => {{
        const WIDTH: usize = $width as usize;
        const HEIGHT: usize = $height as usize;
        const LEDS: usize = $crate::panel_leds(WIDTH, HEIGHT);
        static MEMORY: $crate::Memory<LEDS, 0> = $crate::Memory::new();
        MEMORY.take(WIDTH, HEIGHT, &[])
    }};
}

/// Creates the [`Leds`] of strips in any shape, `strips!(width, height, [Strip { .. }, ..])`.
///
/// List them in the order of the data line. Width and height are the size of the area they are in.
/// Go through the LEDs by number and ask for the [`position`](Leds::position) of each.
/// For a ring, use many short lines and end one LED before the first point.
///
/// ```
/// let mut leds = strips!(16, 8, [
///     Strip { leds: 60, path: &[[0.0, 0.0], [15.0, 0.0], [15.0, 7.0]] },
/// ]);
/// for i in 0..leds.len() {
///     let [x, y] = leds.position(i);
///     leds[i] = hsv(x / 16.0, 1.0, y / 8.0);
/// }
/// ```
#[macro_export]
macro_rules! strips {
    ($width:expr, $height:expr, $strips:expr $(,)?) => {{
        const WIDTH: usize = $width as usize;
        const HEIGHT: usize = $height as usize;
        const _: usize = $crate::panel_leds(WIDTH, HEIGHT);
        const STRIPS: &[$crate::Strip] = &$strips;
        const LEDS: usize = $crate::strip_leds(STRIPS);
        static MEMORY: $crate::Memory<LEDS, LEDS> = $crate::Memory::new();
        MEMORY.take(WIDTH, HEIGHT, STRIPS)
    }};
}

impl Leds {
    /// Shows everything drawn so far and keeps it, so call [`clear`](Leds::clear) to start the next frame empty.
    ///
    /// On a chip it first waits until the LEDs have received the frame before this one.
    #[inline]
    pub fn show(&mut self) {
        for (to, from) in self.next.iter_mut().zip(self.colors.iter()) {
            *to = from.to_rgb8();
        }
        board::wait();
        swap(&mut self.next, &mut self.sent);
        // The other buffer is not touched before the next `wait` returned.
        let sent: &'static [RGB8] = unsafe { core::slice::from_raw_parts(self.sent.as_ptr(), self.sent.len()) };
        board::send(sent);
    }

    /// Turns all LEDs off.
    #[inline]
    pub fn clear(&mut self) {
        self.fill(BLACK);
    }

    /// Gives all LEDs the same colour.
    #[inline]
    pub fn fill(&mut self, color: Color) {
        self.colors.fill(color);
    }

    /// Multiplies all colours, for trails: `leds.fade(0.9)` instead of `clear` leaves some light of the last frame.
    #[inline]
    pub fn fade(&mut self, factor: f32) {
        for color in self.colors.iter_mut() {
            *color *= factor;
        }
    }

    /// Changes one LED of a panel. Outside of it nothing happens.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, color: Color) {
        if let Some(i) = self.index(x, y) {
            self.colors[i] = color;
        }
    }

    /// Adds light to one LED of a panel. Outside of it nothing happens.
    #[inline]
    pub fn add(&mut self, x: i32, y: i32, color: Color) {
        if let Some(i) = self.index(x, y) {
            self.colors[i] += color;
        }
    }

    /// The colour of one LED of a panel, black outside of it.
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Color {
        self.index(x, y).map_or(BLACK, |i| self.colors[i])
    }

    /// Draws a picture with its top left corner at `x`, `y`: every `#` in the rows gets the colour, the rest stays.
    /// Parts outside of the panel are cut off.
    ///
    /// ```
    /// leds.draw(&[
    ///     "#...#",
    ///     "#####",
    ///     "#.#.#",
    ///     "#####",
    /// ], 3, 2, ORANGE);
    /// ```
    #[inline]
    pub fn draw(&mut self, rows: &[&str], x: i32, y: i32, color: Color) {
        for (row, pixels) in (y..).zip(rows) {
            for (column, pixel) in (x..).zip(pixels.bytes()) {
                if pixel == b'#' {
                    self.set(column, row, color);
                }
            }
        }
    }

    /// Writes text with its top left corner at `x`, `y`. The font is [`BIG`](crate::BIG) or [`SMALL`](crate::SMALL).
    /// Parts outside of the panel are cut off, so text scrolls if `x` changes.
    ///
    /// ```
    /// leds.text(BIG, "Hello", 1, 4, WHITE);
    ///
    /// // From right to left, 20 LEDs per second:
    /// let way = leds.width + text_width(BIG, "Hello");
    /// let moved = (millis() / 50) as i32 % way;
    /// leds.text(BIG, "Hello", leds.width - moved, 4, WHITE);
    /// ```
    pub fn text(&mut self, font: &Font, text: &str, x: i32, y: i32, color: Color) {
        font.for_each_pixel(text, |column, row| self.set(x + column, y + row, color));
    }

    /// The number of LEDs.
    #[inline]
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.colors.len()
    }

    /// Where an LED is, by its number on the data line.
    #[inline]
    pub fn position(&self, i: usize) -> Position {
        match self.positions {
            Some(positions) => positions[i],
            None => [(i % self.width as usize) as f32, (i / self.width as usize) as f32],
        }
    }

    /// The frame rate you want on an ESP32-C3. The profile compares with it, 30 without it.
    /// It does not change how the animation runs.
    #[inline]
    pub fn target_fps(&mut self, fps: u32) {
        board::target_fps(fps);
    }

    #[inline]
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        assert!(self.positions.is_none(), "strips have no rows and columns, use leds[i] and leds.position(i)");
        let is_inside = x >= 0 && y >= 0 && x < self.width && y < self.height;
        is_inside.then_some((y * self.width + x) as usize)
    }
}

impl Index<usize> for Leds {
    type Output = Color;
    #[inline]
    fn index(&self, i: usize) -> &Color {
        &self.colors[i]
    }
}

impl IndexMut<usize> for Leds {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut Color {
        &mut self.colors[i]
    }
}
