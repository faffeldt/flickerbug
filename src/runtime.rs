use core::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color {
    pub fn to_rgb8(self) -> rgb::RGB8 {
        let byte = |channel: f32| libm::roundf(clamp(channel, 0.0, 1.0) * 255.0) as u8;
        rgb::RGB8 {
            r: byte(self.r),
            g: byte(self.g),
            b: byte(self.b),
        }
    }
}

impl Add for Color {
    type Output = Color;
    fn add(self, other: Color) -> Color {
        rgb(self.r + other.r, self.g + other.g, self.b + other.b)
    }
}

impl Sub for Color {
    type Output = Color;
    fn sub(self, other: Color) -> Color {
        rgb(self.r - other.r, self.g - other.g, self.b - other.b)
    }
}

impl Mul<f32> for Color {
    type Output = Color;
    fn mul(self, factor: f32) -> Color {
        rgb(self.r * factor, self.g * factor, self.b * factor)
    }
}

impl Mul<Color> for f32 {
    type Output = Color;
    fn mul(self, color: Color) -> Color {
        color * self
    }
}

#[derive(Clone, Copy)]
pub enum Ease {
    Linear,
    Smooth,
    Hold,
}

pub struct Key<T> {
    pub at_ms: f32,
    pub value: T,
    pub ease: Ease,
}

pub trait Blend: Copy {
    fn blend(self, to: Self, amount: f32) -> Self;
}

impl Blend for f32 {
    fn blend(self, to: f32, amount: f32) -> f32 {
        lerp(self, to, amount)
    }
}

impl Blend for Color {
    fn blend(self, to: Color, amount: f32) -> Color {
        mix(self, to, amount)
    }
}

pub fn keyed<T: Blend>(t_ms: f32, keys: &[Key<T>]) -> T {
    let next = keys.partition_point(|key| key.at_ms <= t_ms);
    if next == 0 {
        return keys[0].value;
    }
    let from = &keys[next - 1];
    let Some(to) = keys.get(next) else {
        return from.value;
    };
    let amount = (t_ms - from.at_ms) / (to.at_ms - from.at_ms);
    match from.ease {
        Ease::Linear => from.value.blend(to.value, amount),
        Ease::Smooth => from.value.blend(to.value, smoothstep(0.0, 1.0, amount)),
        Ease::Hold => from.value,
    }
}

pub fn sin(angle: f32) -> f32 {
    libm::sinf(angle)
}

pub fn cos(angle: f32) -> f32 {
    libm::cosf(angle)
}

pub fn atan2(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

pub fn sqrt(value: f32) -> f32 {
    libm::sqrtf(value)
}

pub fn hypot(x: f32, y: f32) -> f32 {
    libm::hypotf(x, y)
}

pub fn pow(base: f32, exponent: f32) -> f32 {
    libm::powf(base, exponent)
}

pub fn exp(value: f32) -> f32 {
    libm::expf(value)
}

pub fn abs(value: f32) -> f32 {
    libm::fabsf(value)
}

pub fn floor(value: f32) -> f32 {
    libm::floorf(value)
}

pub fn fract(value: f32) -> f32 {
    value - floor(value)
}

pub fn min(a: f32, b: f32) -> f32 {
    libm::fminf(a, b)
}

pub fn max(a: f32, b: f32) -> f32 {
    libm::fmaxf(a, b)
}

pub fn clamp(value: f32, low: f32, high: f32) -> f32 {
    min(max(value, low), high)
}

pub fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

pub fn smoothstep(from: f32, to: f32, value: f32) -> f32 {
    let amount = clamp((value - from) / (to - from), 0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

pub fn random(x: f32, y: f32, z: f32) -> f32 {
    let mut hash = 0x9e37_79b9_u32;
    for value in [x, y, z] {
        // Adding zero turns -0.0 into 0.0, which would otherwise hash differently.
        hash = (hash ^ (value + 0.0).to_bits()).wrapping_mul(0x85eb_ca6b);
        hash ^= hash >> 13;
        hash = hash.wrapping_mul(0xc2b2_ae35);
        hash ^= hash >> 16;
    }
    (hash >> 8) as f32 / 16_777_216.0
}

pub fn noise(x: f32, y: f32, z: f32) -> f32 {
    let (x0, y0, z0) = (floor(x), floor(y), floor(z));
    let along_x = smoothstep(0.0, 1.0, x - x0);
    let along_y = smoothstep(0.0, 1.0, y - y0);
    let along_z = smoothstep(0.0, 1.0, z - z0);
    let row = |y: f32, z: f32| lerp(random(x0, y, z), random(x0 + 1.0, y, z), along_x);
    let plane = |z: f32| lerp(row(y0, z), row(y0 + 1.0, z), along_y);
    lerp(plane(z0), plane(z0 + 1.0), along_z)
}

pub fn bitmap(rows: &[impl AsRef<str>], x: f32, y: f32) -> f32 {
    let (x, y) = (floor(x), floor(y));
    if x < 0.0 || y < 0.0 {
        return 0.0;
    }
    let pixel = rows
        .get(y as usize)
        .and_then(|row| row.as_ref().as_bytes().get(x as usize));
    if pixel == Some(&b'#') { 1.0 } else { 0.0 }
}

pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color { r, g, b }
}

pub fn hsv(hue: f32, saturation: f32, value: f32) -> Color {
    let channel = |offset: f32| {
        let ramp = clamp(abs(fract(hue + offset) * 6.0 - 3.0) - 1.0, 0.0, 1.0);
        value * lerp(1.0, ramp, saturation)
    };
    rgb(channel(0.0), channel(2.0 / 3.0), channel(1.0 / 3.0))
}

pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    from + (to - from) * amount
}
