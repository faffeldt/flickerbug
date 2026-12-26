//! Compiles an animation to a flash image for the ESP32-C3.

use std::{
    env,
    fs::{self, File},
    io::{self, ErrorKind},
    path::PathBuf,
    process::Command,
};

use crate::{animation::Animation, export};

const TARGET: &str = "riscv32imc-unknown-none-elf";
const FLASH_SIZE: usize = 4 << 20;

/// The lock file of flickerbug makes sure that the chip runs the same maths code as the editor.
const FILES: [(&str, &str); 4] = [
    ("Cargo.toml", include_str!("firmware/manifest.toml")),
    ("Cargo.lock", include_str!("../Cargo.lock")),
    ("chip.ld", include_str!("firmware/chip.ld")),
    ("main.rs", include_str!("firmware/main.rs")),
];

pub fn build(name: &str, animation: &Animation) -> Result<Vec<u8>, String> {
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
    let elf = fs::read(dir.join("target").join(TARGET).join("release/firmware")).map_err(failed)?;
    flash_image(&elf).ok_or_else(|| "the linker wrote an unexpected file".into())
}

fn cache_dir() -> Result<PathBuf, String> {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(env::home_dir()?.join(".cache")))
        .ok_or_else(|| "there is no home directory for the build".into())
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
