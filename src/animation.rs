//! The animation file format.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::runtime;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub width: usize,
    pub height: usize,
    pub duration_ms: u32,
    /// What the chip should reach, see `DEFAULT_FPS` in budget.js for animations without it.
    pub target_fps: Option<u32>,
    /// The formula for the colour of an LED.
    pub code: String,
    /// In the order of the data line. Without strips the LEDs fill the whole panel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strips: Vec<Strip>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, Param>,
    /// Pictures the code can look up, one line per row with `#` for lit pixels and `.` for the others.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bitmaps: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Strip {
    /// Spread evenly from the first to the last point.
    pub leds: usize,
    /// The corners of the line the strip follows, in the same units as `x` and `y`.
    pub path: Vec<[f32; 2]>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Param {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f32>,
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub at_ms: u32,
    pub value: KeyValue,
    #[serde(default, skip_serializing_if = "is_default")]
    pub ease: Ease,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(untagged, expecting = "expected a number or a colour like \"#ff8800\"")]
pub enum KeyValue {
    Number(f32),
    Color(HexColor),
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct HexColor(pub [u8; 3]);

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ease {
    #[default]
    Linear,
    Smooth,
    Hold,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

impl TryFrom<String> for HexColor {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let digits = text
            .strip_prefix('#')
            .filter(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()));
        let number = digits
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .ok_or("a colour looks like \"#ff8800\"")?;
        let [_, r, g, b] = number.to_be_bytes();
        Ok(Self([r, g, b]))
    }
}

impl From<HexColor> for String {
    fn from(HexColor([r, g, b]): HexColor) -> String {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

impl HexColor {
    pub fn to_color(self) -> runtime::Color {
        let [r, g, b] = self.0.map(|channel| channel as f32 / 255.0);
        runtime::rgb(r, g, b)
    }
}

impl Animation {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|error| error.to_string())
    }

    /// Writes the file as a person would, with points and keys on one line each.
    /// Names need no quotes, `Player::new` only accepts plain ones.
    pub fn to_toml(&self) -> String {
        let Self {
            width,
            height,
            duration_ms,
            target_fps,
            code,
            strips,
            params,
            bitmaps,
        } = self;
        let mut text = format!("width = {width}\nheight = {height}\nduration_ms = {duration_ms}\n");
        if let Some(target_fps) = target_fps {
            text += &format!("target_fps = {target_fps}\n");
        }
        text += &format!("code = {}\n", multiline(code));
        for Strip { leds, path } in strips {
            let path = list(path, "    ", MAX_LINE);
            text += &format!("\n[[strips]]\nleds = {leds}\npath = {path}\n");
        }
        for (name, Param { min, max, keys }) in params {
            text += &format!("\n[params.{name}]\n");
            for (limit, value) in [("min", min), ("max", max)] {
                if let Some(value) = value {
                    text += &format!("{limit} = {}\n", inline(value));
                }
            }
            text += &format!("keys = {}\n", list(keys, "  ", 0));
        }
        if !bitmaps.is_empty() {
            text += "\n[bitmaps]\n";
        }
        for (name, rows) in bitmaps {
            text += &format!("{name} = {}\n", multiline(rows));
        }
        text
    }
}

const MAX_LINE: usize = 120;

fn inline(value: &(impl Serialize + ?Sized)) -> String {
    let mut text = String::new();
    value
        .serialize(toml::ser::ValueSerializer::new(&mut text))
        .expect("animations are always valid TOML");
    text
}

fn multiline(text: &str) -> String {
    let is_literal = |c: char| c == '\n' || c == '\t' || !c.is_control();
    if text.contains('\n') && !text.contains("'''") && text.chars().all(is_literal) {
        format!("'''\n{text}'''")
    } else {
        inline(text)
    }
}

/// Fills lines up to `width`, but puts at least one item on each.
fn list(items: &[impl Serialize], indent: &str, width: usize) -> String {
    let items: Vec<String> = items.iter().map(|item| inline(item)).collect();
    let line = format!("[{}]", items.join(", "));
    if items.len() <= 1 || line.len() + "path = ".len() <= width {
        return line;
    }
    let mut text = String::from("[");
    let mut used = usize::MAX;
    for item in items {
        if used.saturating_add(item.len() + 2) > width {
            text += &format!("\n{indent}{item},");
            used = indent.len() + item.len() + 1;
        } else {
            text += &format!(" {item},");
            used += item.len() + 2;
        }
    }
    text + "\n]"
}
