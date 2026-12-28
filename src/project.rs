//! The Cargo project around an animation. The editor, the emulated chip and real hardware all run what it builds.

use std::{
    collections::VecDeque,
    env,
    fs::{self, File},
    io::{self, ErrorKind},
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
};

use serde::Serialize;
use serde_json::Value;

const CHIP: &str = "riscv32imc-unknown-none-elf";
const WASM: &str = "wasm32-unknown-unknown";
const ANIMATION: &str = "src/animation.rs";
/// Lets the animation have a private `main`, like every other program.
const RUN: &str =
    "\n#[doc(hidden)]\n#[allow(unreachable_code, clippy::all)]\npub fn __run() {\n    main();\n}\n";
/// What `RUN` adds, which is not part of what the author wrote.
pub const RUN_NAME: &str = "__run";
/// So asking again for what is on the screen costs nothing.
const REMEMBERED: usize = 16;

macro_rules! files {
    ($($file:literal),* $(,)?) => {
        &[$(($file, include_str!(concat!("../project/", $file)))),*]
    };
}

pub const FILES: &[(&str, &str)] = files![
    "Cargo.toml",
    "Cargo.lock",
    ".cargo/config.toml",
    "chip.ld",
    "rustfmt.toml",
    "src/main.rs",
    "flickerbug/Cargo.toml",
    "flickerbug/src/lib.rs",
    "flickerbug/src/leds.rs",
    "flickerbug/src/font.rs",
    "flickerbug/src/board.rs",
    "flickerbug/src/board/wasm.rs",
    "flickerbug/src/board/esp32c3.rs",
];

/// An error or a warning of the compiler.
#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub is_error: bool,
    pub message: String,
    pub line: usize,
    /// Counted in UTF-16 units from the start of the code, as the browser does.
    pub from: usize,
    pub to: usize,
}

pub struct Build {
    /// Missing if there are errors.
    pub program: Option<Vec<u8>>,
    pub problems: Vec<Problem>,
}

impl Build {
    pub fn program(&self) -> Result<&[u8], String> {
        self.program.as_deref().ok_or_else(|| self.report())
    }

    /// Empty if there is nothing to complain about.
    pub fn report(&self) -> String {
        let lines = self.problems.iter().map(|problem| {
            let kind = if problem.is_error { "error" } else { "warning" };
            format!("line {}: {kind}: {}", problem.line, problem.message)
        });
        lines.collect::<Vec<_>>().join("\n")
    }
}

/// Fails if the compiler could not run. What is wrong with the code is in the result.
pub fn build(code: &str) -> Result<Arc<Build>, String> {
    static LAST: Mutex<VecDeque<(String, Arc<Build>)>> = Mutex::new(VecDeque::new());
    let find = |last: &VecDeque<(String, Arc<Build>)>| {
        last.iter()
            .find(|(known, _)| known == code)
            .map(|(_, build)| build.clone())
    };
    if let Some(build) = find(&LAST.lock().unwrap()) {
        return Ok(build);
    }
    let project = Project::open(code)?;
    // Somebody else could have waited for the same.
    if let Some(build) = find(&LAST.lock().unwrap()) {
        return Ok(build);
    }
    let (is_built, problems) = project.cargo(WASM, code)?;
    let program = is_built
        .then(|| fs::read(project.artifact(WASM, "animation.wasm")))
        .transpose()
        .map_err(failed)?;
    let build = Arc::new(Build { program, problems });
    let mut last = LAST.lock().unwrap();
    last.truncate(REMEMBERED - 1);
    last.push_front((code.into(), build.clone()));
    Ok(build)
}

/// Returns the firmware for the chip, which nobody replaces while the project is open.
pub fn build_for_chip(code: &str) -> Result<(PathBuf, Project), String> {
    let project = Project::open(code)?;
    let (is_built, problems) = project.cargo(CHIP, code)?;
    if !is_built {
        let build = Build {
            program: None,
            problems,
        };
        return Err(build.report());
    }
    Ok((project.artifact(CHIP, "animation"), project))
}

/// Always the same directory, so only the animation has to be compiled again.
pub struct Project {
    dir: PathBuf,
    _lock: File,
}

fn failed(error: io::Error) -> String {
    format!("the animation could not be built: {error}")
}

pub fn dir() -> Result<PathBuf, String> {
    Ok(cache_dir()?.join("flickerbug").join("project"))
}

pub fn animation_file() -> Result<PathBuf, String> {
    Ok(dir()?.join(ANIMATION))
}

impl Project {
    pub fn open(code: &str) -> Result<Self, String> {
        let dir = dir()?;
        fs::create_dir_all(&dir).map_err(failed)?;
        let lock = File::create(dir.join("lock")).map_err(failed)?;
        lock.lock().map_err(failed)?;
        for (file, content) in files(code) {
            let path = dir.join(file);
            // Cargo compiles everything again that has a new date.
            if fs::read_to_string(&path).is_ok_and(|current| current == content) {
                continue;
            }
            fs::create_dir_all(path.parent().expect("files are in the project")).map_err(failed)?;
            fs::write(path, content).map_err(failed)?;
        }
        Ok(Self { dir, _lock: lock })
    }

    fn artifact(&self, target: &str, name: &str) -> PathBuf {
        self.dir
            .join("target")
            .join(target)
            .join("release")
            .join(name)
    }

    fn cargo(&self, target: &str, code: &str) -> Result<(bool, Vec<Problem>), String> {
        let output = Command::new("cargo")
            .args(["build", "--release", "--quiet", "--message-format=json"])
            .args(["--target", target, "--target-dir", "target"])
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .current_dir(&self.dir)
            .output()
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => "install Rust to run animations".to_string(),
                _ => failed(error),
            })?;
        let messages: Vec<Value> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| Some(serde_json::from_str::<Value>(line).ok()?["message"].take()))
            .collect();
        let problems: Vec<Problem> = messages
            .iter()
            .filter_map(|message| problem(message, code))
            .collect();
        let is_built = output.status.success();
        if !is_built && !problems.iter().any(|problem| problem.is_error) {
            // The linker has no lines to complain about.
            let messages = messages
                .iter()
                .filter_map(|message| message["rendered"].as_str());
            let mut error = String::from_utf8_lossy(&output.stderr).into_owned();
            error.extend(messages);
            return Err(explain(&error, target));
        }
        Ok((is_built, problems))
    }
}

/// The complete project, for the compiler or to take along.
fn files(code: &str) -> impl Iterator<Item = (&'static str, String)> {
    let animation = (ANIMATION, format!("{code}{RUN}"));
    FILES
        .iter()
        .map(|&(file, content)| (file, content.to_string()))
        .chain([animation])
}

/// A tar file with a directory of that name.
pub fn archive(name: &str, code: &str) -> io::Result<Vec<u8>> {
    let mut archive = tar::Builder::new(Vec::new());
    for (file, content) in files(code) {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o644);
        archive.append_data(&mut header, format!("{name}/{file}"), content.as_bytes())?;
    }
    archive.into_inner()
}

pub(crate) fn cache_dir() -> Result<PathBuf, String> {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(env::home_dir()?.join(".cache")))
        .ok_or_else(|| "there is no home directory for temporary files".into())
}

/// Reads a message of the compiler.
fn problem(message: &Value, code: &str) -> Option<Problem> {
    let is_error = match message["level"].as_str()? {
        "error" => true,
        "warning" => false,
        _ => return None,
    };
    let spans = message["spans"].as_array()?;
    // Errors without a place only sum up the others.
    let primary = spans.iter().find(|span| span["is_primary"] == true)?;
    let mut place = Some(primary);
    while let Some(span) = place
        && span["file_name"] != ANIMATION
    {
        place = span["expansion"].get("span");
    }
    if place.is_none() && !is_error {
        return None;
    }
    let bytes = |key: &str| Some(place?[key].as_u64()? as usize);
    let (from, to) = (
        bytes("byte_start").unwrap_or(0),
        bytes("byte_end").unwrap_or(0),
    );

    let mut text = message["message"].as_str()?.to_string();
    if let Some(label) = primary["label"].as_str()
        && !text.contains(label)
    {
        text += &format!("\n{label}");
    }
    for child in message["children"].as_array().into_iter().flatten() {
        let (Some(level), Some(hint)) = (child["level"].as_str(), child["message"].as_str()) else {
            continue;
        };
        // How to silence a warning is not a help for the author.
        if !hint.starts_with("`#[") {
            text += &format!("\n{level}: {hint}");
        }
    }
    let units = |byte: usize| {
        let before = code.get(..byte).unwrap_or(code);
        before.encode_utf16().count()
    };
    Some(Problem {
        is_error,
        message: text,
        line: code.get(..from).unwrap_or(code).matches('\n').count() + 1,
        from: units(from),
        to: units(to),
    })
}

fn explain(error: &str, target: &str) -> String {
    if error.contains("rustup target add") {
        format!("run this once: rustup target add {target}")
    } else if error.contains("will not fit in region") {
        "the animation is too large for the ESP32-C3, which has 320 KB of RAM and 4 MB of flash"
            .into()
    } else {
        format!("the animation could not be built: {}", error.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_are_where_the_author_wrote_them() {
        let code = "use flickerbug::*;\n// 🦄\nfn main() {\n    let leds = panel!(0, 4);\n    let _ = leds;\n}\n";
        let build = build(code).unwrap();
        assert!(build.program.is_none());
        let problem = &build.problems[0];
        assert!(problem.is_error);
        assert!(
            problem.message.contains("must be between 1 and 4096"),
            "{}",
            problem.message
        );
        assert_eq!(problem.line, 4);
        let units: Vec<u16> = code.encode_utf16().collect();
        assert_eq!(
            String::from_utf16(&units[problem.from..problem.to]).unwrap(),
            "panel!(0, 4)"
        );
    }

    #[test]
    fn warnings_do_not_stop_an_animation() {
        let build = build(
            "use flickerbug::*;\nfn main() {\n    let unused = 1;\n    panel!(1, 1).show();\n}",
        )
        .unwrap();
        assert!(build.program.is_some());
        assert!(
            build
                .report()
                .starts_with("line 3: warning: unused variable"),
            "{}",
            build.report()
        );
    }

    #[test]
    fn a_program_without_main_says_so() {
        let build = build("use flickerbug::*;").unwrap();
        assert!(build.report().contains("`main`"), "{}", build.report());
    }
}
