//! Compiles an animation to a flash image for the ESP32-C3, and finds out which code comes from which line.

use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{self, ErrorKind},
    ops::Range,
    path::{Path, PathBuf},
    process::Command,
};

use addr2line::Loader;
use serde::Serialize;

use crate::{animation::Animation, export, formula::FUNCTIONS, player::Player};

const TARGET: &str = "riscv32imc-unknown-none-elf";
const FLASH_SIZE: usize = 4 << 20;

/// The lock file of flickerbug makes sure that the chip runs the same maths code as the editor.
const FILES: [(&str, &str); 4] = [
    ("Cargo.toml", include_str!("firmware/manifest.toml")),
    ("Cargo.lock", include_str!("../Cargo.lock")),
    ("chip.ld", include_str!("firmware/chip.ld")),
    ("main.rs", include_str!("firmware/main.rs")),
];

/// What the profiler in the browser needs.
#[derive(Serialize)]
pub struct Profiled {
    image: Vec<u8>,
    leds: usize,
    duration_ms: u32,
    target_fps: Option<u32>,
    /// The lines of the exported module, and which of them are the formula, counted from 0.
    source: Vec<String>,
    formula: Range<usize>,
    places: Vec<Place>,
}

/// What the code from an address on belongs to: the line in the exported `render`, 0 if the compiler does not know it,
/// or `None` outside of `render`. Then the function that runs there, if it is one of the formula or for floats.
#[derive(Serialize)]
struct Place(u64, Option<u32>, Option<String>);

struct Compiled {
    elf: PathBuf,
    module: String,
    /// Nobody else builds while this is open.
    _lock: File,
}

pub fn build(name: &str, animation: &Animation) -> Result<Vec<u8>, String> {
    compile(name, animation)?.image()
}

pub fn profiled(name: &str, animation: &Animation) -> Result<Profiled, String> {
    let compiled = compile(name, animation)?;
    let source: Vec<String> = compiled.module.lines().map(String::from).collect();
    let after_formula = source
        .iter()
        .position(|line| line.trim() == "*led = color.to_rgb8();")
        .and_then(|line| line.checked_sub(1))
        .ok_or("the export has an unexpected form")?;
    Ok(Profiled {
        image: compiled.image()?,
        leds: Player::new(animation)?.layout.leds,
        duration_ms: animation.duration_ms,
        target_fps: animation.target_fps,
        formula: after_formula - animation.code.trim().lines().count()..after_formula,
        source,
        places: places(&compiled.elf).map_err(|error| format!("no line numbers: {error}"))?,
    })
}

fn compile(name: &str, animation: &Animation) -> Result<Compiled, String> {
    let module = export::to_rust(name, animation)?;
    let failed = |error: io::Error| format!("the firmware could not be built: {error}");

    // Always the same directory, so only the animation has to be compiled again.
    let dir = cache_dir()?.join("flickerbug").join("firmware");
    fs::create_dir_all(&dir).map_err(failed)?;
    let lock = File::create(dir.join("lock")).map_err(failed)?;
    lock.lock().map_err(failed)?;
    for (file, content) in FILES.into_iter().chain([("animation.rs", module.as_str())]) {
        fs::write(dir.join(file), content).map_err(failed)?;
    }

    let output = Command::new("cargo")
        .args(["rustc", "--release", "--quiet", "--color=never"])
        .args(["--target", TARGET, "--target-dir", "target"])
        .args(["--", "-Clink-arg=-Tchip.ld"])
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .current_dir(&dir)
        .output()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => "install Rust to build firmware".to_string(),
            _ => failed(error),
        })?;
    if !output.status.success() {
        return Err(explain(&String::from_utf8_lossy(&output.stderr)));
    }
    Ok(Compiled {
        elf: dir.join("target").join(TARGET).join("release/firmware"),
        module,
        _lock: lock,
    })
}

impl Compiled {
    fn image(&self) -> Result<Vec<u8>, String> {
        let elf = fs::read(&self.elf)
            .map_err(|error| format!("the firmware could not be read: {error}"))?;
        flash_image(&elf).ok_or_else(|| "the linker wrote an unexpected file".into())
    }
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
        let is_animation = location
            .and_then(|location| location.file)
            .is_some_and(|file| file.ends_with("animation.rs"));
        if name == "render" && is_animation {
            line = Some(location.and_then(|location| location.line).unwrap_or(0));
            break;
        }
        let is_known = name == "bitmap"
            || name.starts_with("__")
            || FUNCTIONS.iter().any(|function| function.name == name);
        if is_known {
            function = Some(name.to_string());
        }
    }
    Ok((line, function))
}

pub(crate) fn cache_dir() -> Result<PathBuf, String> {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(env::home_dir()?.join(".cache")))
        .ok_or_else(|| "there is no home directory for temporary files".into())
}

fn explain(error: &str) -> String {
    if error.contains("rustup target add") {
        format!("run this once to build firmware: rustup target add {TARGET}")
    } else if error.contains("will not fit in region") {
        "the animation is too large for the ESP32-C3, which has 320 KB of RAM and 4 MB of flash"
            .into()
    } else {
        format!("the firmware does not compile: {}", error.trim())
    }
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
