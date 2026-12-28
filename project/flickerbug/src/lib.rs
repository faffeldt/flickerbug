//! Everything an animation can use. The comments here are the documentation in the editor and for agents.

#![no_std]

mod board;
mod font;
mod leds;

use core::{
    fmt::{self, Write},
    ops::{Add, AddAssign, Mul, MulAssign, Sub},
};

pub use font::{BIG, Font, SMALL};
pub use leds::{Leds, Memory, Position, Strip, panel_leds, strip_leds};

/// Light, with channels from 0.0 to 1.0. More than that is clamped when it is shown.
///
/// Add colours to blend light and multiply them by a number to dim them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

pub const BLACK: Color = rgb(0.0, 0.0, 0.0);
pub const WHITE: Color = rgb(1.0, 1.0, 1.0);
pub const RED: Color = rgb(1.0, 0.0, 0.0);
pub const ORANGE: Color = rgb(1.0, 0.4, 0.0);
pub const YELLOW: Color = rgb(1.0, 0.8, 0.0);
pub const GREEN: Color = rgb(0.0, 1.0, 0.0);
pub const CYAN: Color = rgb(0.0, 1.0, 1.0);
pub const BLUE: Color = rgb(0.0, 0.0, 1.0);
pub const PURPLE: Color = rgb(0.6, 0.0, 1.0);
pub const PINK: Color = rgb(1.0, 0.1, 0.5);

impl Color {
    #[inline]
    fn to_rgb8(self) -> rgb::RGB8 {
        // The conversion clamps.
        let byte = |channel: f32| libm::roundf(channel * 255.0) as u8;
        rgb::RGB8 { r: byte(self.r), g: byte(self.g), b: byte(self.b) }
    }
}

impl Add for Color {
    type Output = Color;
    #[inline]
    fn add(self, other: Color) -> Color {
        rgb(self.r + other.r, self.g + other.g, self.b + other.b)
    }
}

impl AddAssign for Color {
    #[inline]
    fn add_assign(&mut self, other: Color) {
        *self = *self + other;
    }
}

impl Sub for Color {
    type Output = Color;
    #[inline]
    fn sub(self, other: Color) -> Color {
        rgb(self.r - other.r, self.g - other.g, self.b - other.b)
    }
}

impl Mul<f32> for Color {
    type Output = Color;
    #[inline]
    fn mul(self, factor: f32) -> Color {
        rgb(self.r * factor, self.g * factor, self.b * factor)
    }
}

impl MulAssign<f32> for Color {
    #[inline]
    fn mul_assign(&mut self, factor: f32) {
        *self = *self * factor;
    }
}

impl Mul<Color> for f32 {
    type Output = Color;
    #[inline]
    fn mul(self, color: Color) -> Color {
        color * self
    }
}

/// Milliseconds since the animation started. It stays the same until the next `show` in the editor,
/// and goes on all the time on a chip, so ask once per frame.
///
/// Loops are exact with whole numbers: `(millis() % 2000) as f32 / 2000.0` goes from 0 to 1 every 2 seconds.
#[inline]
pub fn millis() -> u32 {
    board::millis()
}

/// Seconds since the animation started, see [`millis`]. After some hours it gets less exact.
#[inline]
pub fn seconds() -> f32 {
    millis() as f32 / 1000.0
}

/// Waits, and the chip sleeps in the meantime. An animation that computes its picture from [`millis`] does not need it and looks smoother.
#[inline]
pub fn sleep_ms(ms: u32) {
    board::sleep_ms(ms);
}

/// Writes a line to the console of the editor, with `{}` for values like in every Rust program.
///
/// On a chip it goes to the USB port and slows the animation down.
///
/// ```
/// println!("x = {x}, brightness = {:.2}", glow * 0.5);
/// ```
#[macro_export]
macro_rules! println {
    ($($text:tt)*) => {
        $crate::print_line(::core::format_args!($($text)*))
    };
}

#[doc(hidden)]
pub fn print_line(line: fmt::Arguments) {
    // Writing to the console cannot fail, only the `Display` of a value can.
    let _ = writeln!(board::Console, "{line}");
}

/// How to get from one key to the next, for [`keyed`].
#[derive(Clone, Copy)]
pub enum Ease {
    /// At the same speed all the way.
    Linear,
    /// Starts and ends slowly.
    Smooth,
    /// Keeps the value and jumps at the next key.
    Hold,
}

/// Something [`keyed`] can blend: a number or a [`Color`].
pub trait Blend: Copy {
    fn blend(self, to: Self, amount: f32) -> Self;
}

impl Blend for f32 {
    #[inline]
    fn blend(self, to: f32, amount: f32) -> f32 {
        lerp(self, to, amount)
    }
}

impl Blend for Color {
    #[inline]
    fn blend(self, to: Color, amount: f32) -> Color {
        mix(self, to, amount)
    }
}

/// Changes a number or a colour over time. Keys are `(ms, value, way to the next key)`, sorted by time.
///
/// ```
/// let radius = keyed(millis() % 3000, &[(0, 1.0, Ease::Smooth), (1500, 8.0, Ease::Smooth), (3000, 1.0, Ease::Hold)]);
/// ```
#[inline]
pub fn keyed<T: Blend>(ms: u32, keys: &[(u32, T, Ease)]) -> T {
    let next = keys.partition_point(|key| key.0 <= ms);
    if next == 0 {
        return keys[0].1;
    }
    let (from_ms, from, ease) = keys[next - 1];
    let Some(&(to_ms, to, _)) = keys.get(next) else {
        return from;
    };
    let amount = (ms - from_ms) as f32 / (to_ms - from_ms) as f32;
    match ease {
        Ease::Linear => from.blend(to, amount),
        Ease::Smooth => from.blend(to, smoothstep(0.0, 1.0, amount)),
        Ease::Hold => from,
    }
}

/// Sine of an angle in radians. Takes about 1600 cycles.
#[inline]
pub fn sin(angle: f32) -> f32 {
    libm::sinf(angle)
}

/// Cosine of an angle in radians. Takes about 1600 cycles.
#[inline]
pub fn cos(angle: f32) -> f32 {
    libm::cosf(angle)
}

/// The angle of a direction, in radians. Note that `y` comes first. Takes about 1400 cycles.
#[inline]
pub fn atan2(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

/// Square root. Takes about 150 cycles.
#[inline]
pub fn sqrt(value: f32) -> f32 {
    libm::sqrtf(value)
}

/// The length of a vector, use it for distances. Takes about 650 cycles.
#[inline]
pub fn hypot(x: f32, y: f32) -> f32 {
    libm::hypotf(x, y)
}

/// `base` to the power of `exponent`. Takes about 7500 cycles.
#[inline]
pub fn pow(base: f32, exponent: f32) -> f32 {
    libm::powf(base, exponent)
}

/// e to the power of `value`. Takes about 1400 cycles.
#[inline]
pub fn exp(value: f32) -> f32 {
    libm::expf(value)
}

/// The value without its sign. Takes about 10 cycles.
#[inline]
pub fn abs(value: f32) -> f32 {
    libm::fabsf(value)
}

/// Rounds down. Takes about 20 cycles.
#[inline]
pub fn floor(value: f32) -> f32 {
    libm::floorf(value)
}

/// The value minus its [`floor`], so it wraps around into 0..1. Takes about 150 cycles.
#[inline]
pub fn fract(value: f32) -> f32 {
    value - floor(value)
}

/// The smaller of two numbers. Takes about 10 cycles.
#[inline]
pub fn min(a: f32, b: f32) -> f32 {
    libm::fminf(a, b)
}

/// The larger of two numbers. Takes about 10 cycles.
#[inline]
pub fn max(a: f32, b: f32) -> f32 {
    libm::fmaxf(a, b)
}

/// Limits a value to a range. Takes about 30 cycles.
#[inline]
pub fn clamp(value: f32, low: f32, high: f32) -> f32 {
    min(max(value, low), high)
}

/// Goes from `from` to `to` while `amount` goes from 0 to 1. Takes about 250 cycles.
#[inline]
pub fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

/// 0 up to `from`, 1 from `to` on, and a soft way in between. Takes about 600 cycles.
#[inline]
pub fn smoothstep(from: f32, to: f32, value: f32) -> f32 {
    let amount = clamp((value - from) / (to - from), 0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

/// A number from 0 to 1 that is unrelated for each input, but always the same for the same input.
/// Takes about 150 cycles.
///
/// Use a frame counter or `floor(seconds() * 10.0)` as one of the inputs to get new numbers over time.
#[inline]
pub fn random(x: f32, y: f32, z: f32) -> f32 {
    let hash = [x, y, z].into_iter().fold(HASH_START, add_to_hash);
    random_bits(hash) as f32 * RANDOM_STEP
}

const HASH_START: u32 = 0x9e37_79b9;
const RANDOM_STEP: f32 = 1.0 / 16_777_216.0;

fn add_to_hash(hash: u32, value: f32) -> u32 {
    // -0.0 would otherwise hash differently than 0.0.
    let bits = if value == 0.0 { 0 } else { value.to_bits() };
    let mut hash = (hash ^ bits).wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae35);
    hash ^ hash >> 16
}

/// As many bits as a float can hold exactly.
fn random_bits(hash: u32) -> i32 {
    (hash >> 8) as i32
}

/// A number from 0 to 1 that changes smoothly, about once per unit of each input. Good for clouds and fire,
/// with time as the third input. Takes about 3200 cycles.
pub fn noise(x: f32, y: f32, z: f32) -> f32 {
    // Blends between `random` at the corners around the position.
    // Does as little as possible with floats and only once, because chips without an FPU are slow at that.
    let (x0, y0, z0) = (floor(x), floor(y), floor(z));
    let smooth = |amount: f32| amount * amount * (3.0 - (amount + amount));
    let (along_x, along_y, along_z) = (smooth(x - x0), smooth(y - y0), smooth(z - z0));
    let (y1, z1) = (y0 + 1.0, z0 + 1.0);
    let columns = [x0, x0 + 1.0].map(|x| add_to_hash(HASH_START, x));
    let [top, bottom] = [y0, y1].map(|y| columns.map(|hash| add_to_hash(hash, y)));
    let row = |corners: [u32; 2], z: f32| {
        let [from, to] = corners.map(|hash| random_bits(add_to_hash(hash, z)));
        from as f32 + (to - from) as f32 * along_x
    };
    let plane = |z: f32| lerp(row(top, z), row(bottom, z), along_y);
    lerp(plane(z0), plane(z1), along_z) * RANDOM_STEP
}

/// 1.0 where the picture has a `#` at this position, otherwise 0.0. Takes about 200 cycles.
///
/// For effects that compute each LED, where [`Leds::draw`] does not fit.
#[inline]
pub fn bitmap_at(rows: &[&str], x: f32, y: f32) -> f32 {
    let (x, y) = (floor(x), floor(y));
    if x < 0.0 || y < 0.0 {
        return 0.0;
    }
    let pixel = rows.get(y as usize).and_then(|row| row.as_bytes().get(x as usize));
    if pixel == Some(&b'#') { 1.0 } else { 0.0 }
}

/// 1.0 where the text is lit at this position, otherwise 0.0.
///
/// For effects that compute each LED, like text with a colour gradient. It goes through the text on each call,
/// so first check that `y` is in its rows. [`Leds::text`] is much faster.
#[inline]
pub fn text_at(font: &Font, text: &str, x: f32, y: f32) -> f32 {
    let is_lit = font.is_lit(text, floor(x) as i32, floor(y) as i32);
    if is_lit { 1.0 } else { 0.0 }
}

/// How many LEDs wide the text is, to centre or scroll it.
///
/// ```
/// let x = (leds.width - text_width(SMALL, "12:30")) / 2;
/// ```
#[inline]
pub fn text_width(font: &Font, text: &str) -> i32 {
    font.width(text)
}

/// A colour from red, green and blue, each from 0 to 1. Takes about 10 cycles.
#[inline]
pub const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color { r, g, b }
}

/// A colour as in CSS: `hex(0xff8800)`.
#[inline]
pub const fn hex(code: u32) -> Color {
    let [_, r, g, b] = code.to_be_bytes();
    rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

/// A colour from hue, saturation and brightness, each from 0 to 1. The hue wraps around, so any number works.
/// Takes about 1100 cycles.
#[inline]
pub fn hsv(hue: f32, saturation: f32, value: f32) -> Color {
    // Between two pure colours one channel is full, one is low and only one is on its way.
    let sixths = fract(hue) * 6.0;
    let sector = sixths as u32;
    let low = value * (1.0 - saturation);
    let rising = low + (value - low) * (sixths - sector as f32);
    let falling = value + low - rising;
    match sector {
        0 => rgb(value, rising, low),
        1 => rgb(falling, value, low),
        2 => rgb(low, value, rising),
        3 => rgb(low, falling, value),
        4 => rgb(rising, low, value),
        _ => rgb(value, low, falling),
    }
}

/// Blends two colours, `from` at 0 and `to` at 1. Takes about 800 cycles.
#[inline]
pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    from + (to - from) * amount
}
