//! Turns an animation into a flash image for the ESP32-C3, and finds out which code comes from which line.

use std::{error::Error, fs, path::Path};

use addr2line::Loader;
use serde::Serialize;

use crate::{player::Player, project};

const FLASH_SIZE: usize = 4 << 20;

/// What the profiler in the browser needs.
#[derive(Serialize)]
pub struct Profiled {
    image: Vec<u8>,
    leds: usize,
    target_fps: Option<u32>,
    /// The lines of the animation.
    source: Vec<String>,
    places: Vec<Place>,
}

/// What the code from an address on belongs to: the line of the animation, counted from 1, 0 if the compiler does not
/// know it, or `None` outside of the animation.
/// Then the function that runs there, if it is one that animations can call or one for floats.
#[derive(Serialize)]
struct Place(u64, Option<u32>, Option<String>);

pub fn build(code: &str) -> Result<Vec<u8>, String> {
    let (elf, _project) = project::build_for_chip(code)?;
    image(&elf)
}

pub fn profiled(code: &str) -> Result<Profiled, String> {
    let layout = Player::new(code)?.layout;
    let (elf, _project) = project::build_for_chip(code)?;
    Ok(Profiled {
        image: image(&elf)?,
        leds: layout.leds,
        target_fps: layout.target_fps,
        source: code.lines().map(String::from).collect(),
        places: places(&elf).map_err(|error| format!("no line numbers: {error}"))?,
    })
}

fn image(elf: &Path) -> Result<Vec<u8>, String> {
    let elf = fs::read(elf).map_err(|error| format!("the firmware could not be read: {error}"))?;
    flash_image(&elf).ok_or_else(|| "the linker wrote an unexpected file".into())
}

/// Neighbours with the same place are only listed once.
fn places(elf: &Path) -> Result<Vec<Place>, Box<dyn Error>> {
    const SHORTEST_INSTRUCTION: usize = 2;
    let loader = Loader::new(elf)?;
    let code = loader
        .get_section_range(b".text")
        .ok_or("there is no code")?;
    let mut places: Vec<Place> = Vec::new();
    for address in (code.begin..code.end).step_by(SHORTEST_INSTRUCTION) {
        let (line, function) = place(&loader, address)?;
        if !places
            .last()
            .is_some_and(|last| last.1 == line && last.2 == function)
        {
            places.push(Place(address, line, function));
        }
    }
    Ok(places)
}

fn place(loader: &Loader, address: u64) -> Result<(Option<u32>, Option<String>), Box<dyn Error>> {
    let mut line = None;
    let mut function = None;
    let mut frames = loader.find_frames(address)?;
    // From the innermost inlined function to the one that really exists.
    while let Some(frame) = frames.next()? {
        let Some(name) = &frame.function else {
            continue;
        };
        let name = name.demangle()?;
        let name = name.rsplit("::").next().unwrap_or_default();
        let location = frame.location.as_ref();
        let file = location
            .and_then(|location| location.file)
            .unwrap_or_default();
        if name == project::RUN_NAME {
            break;
        }
        if file.ends_with("src/animation.rs") {
            line = Some(location.and_then(|location| location.line).unwrap_or(0));
            break;
        }
        let is_known = file.ends_with("flickerbug/src/lib.rs")
            || file.ends_with("flickerbug/src/leds.rs")
            || name.starts_with("__");
        if is_known {
            function = Some(name.to_string());
        }
    }
    Ok((line, function))
}

/// Puts the parts of an ELF file where the linker script wants them in the flash.
fn flash_image(elf: &[u8]) -> Option<Vec<u8>> {
    let half = |at: usize| Some(u16::from_le_bytes(elf.get(at..at + 2)?.try_into().ok()?).into());
    let word = |at: usize| {
        let bytes = elf.get(at..at + 4)?.try_into().ok()?;
        usize::try_from(u32::from_le_bytes(bytes)).ok()
    };
    const LOAD: usize = 1;
    let (headers, count): (usize, usize) = (word(28)?, half(44)?);
    let mut image = Vec::new();
    for header in (0..count).map(|i| headers + i * 32) {
        let (kind, from, to, size) = (
            word(header)?,
            word(header + 4)?,
            word(header + 12)?,
            word(header + 16)?,
        );
        // The linker also loads its own headers, but not into the flash.
        if kind == LOAD && size > 0 && to < FLASH_SIZE {
            image.resize(image.len().max(to + size), 0xff);
            image[to..to + size].copy_from_slice(elf.get(from..from + size)?);
        }
    }
    Some(image)
}
