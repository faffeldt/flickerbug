//! The emulated chip. It runs in the browser, and in Node to measure animations for agents.

use std::{
    fs,
    io::{self, ErrorKind},
    process::Command,
};

use crate::{animation::Animation, firmware};

macro_rules! files {
    ($($file:literal),* $(,)?) => {
        &[$(($file, include_str!(concat!("chip/", $file)))),*]
    };
}

pub const FILES: &[(&str, &str)] = files![
    "budget.js",
    "chip.js",
    "clock.js",
    "profile.js",
    "profiler.js",
    "recompiler.js",
    "report.js",
    "riscv.js",
    "rmt.js",
    "strip.js",
    "wasm.js",
    "worker.js",
];

/// Runs the animation and describes how fast it is, what limits it and which lines are expensive.
pub fn measure(name: &str, animation: &Animation) -> Result<String, String> {
    let failed = |error: io::Error| format!("the speed could not be measured: {error}");
    let firmware = firmware::profiled(name, animation)?;
    let firmware = serde_json::to_vec(&firmware).map_err(|error| failed(error.into()))?;

    let dir = tempfile::tempdir().map_err(failed)?;
    let package = ("package.json", r#"{ "type": "module" }"#);
    for (file, content) in FILES.iter().chain([&package]) {
        fs::write(dir.path().join(file), content).map_err(failed)?;
    }
    fs::write(dir.path().join("firmware.json"), firmware).map_err(failed)?;

    let output = Command::new("node")
        .args(["report.js", "firmware.json"])
        .current_dir(&dir)
        .output()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => "install Node 20 or newer to measure the speed".to_string(),
            _ => failed(error),
        })?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("the speed could not be measured: {}", error.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use serde_json::Value;

    use super::*;
    use crate::formula::{FUNCTIONS, Type};

    /// Costs below this are only checked to be small.
    const SMALL: f64 = 100.0;

    #[test]
    fn functions_cost_what_the_author_is_told() {
        let mut code = "let v = x * 0.13 + y * 0.07;\nlet w = y * 0.19 - x * 0.11;\n".to_string();
        let mut sum = "rgb(v, w, t)".to_string();
        for (i, function) in FUNCTIONS.iter().enumerate() {
            // Different inputs, so the compiler cannot share work between the functions.
            writeln!(code, "let v{i} = v + {i}.0 * 0.01;").unwrap();
            writeln!(code, "let c{i} = rgb(w, v{i}, t);").unwrap();
            let mut numbers = [format!("v{i}"), "w".into(), "t".into()].into_iter();
            let args: Vec<String> = function
                .args
                .iter()
                .enumerate()
                .map(|(at, kind)| match (kind, at) {
                    (Type::Color, 0) => "rgb(v, w, t)".into(),
                    (Type::Color, _) => format!("c{i}"),
                    _ => numbers.next().unwrap(),
                })
                .collect();
            writeln!(code, "let r{i} = {}({});", function.name, args.join(", ")).unwrap();
            sum += &match function.returns {
                Type::Color => format!(" + r{i}"),
                _ => format!(" + rgb(r{i}, v, w)"),
            };
        }
        let toml =
            format!("width = 16\nheight = 16\nduration_ms = 1000\ncode = '''\n{code}{sum}\n'''");
        let animation = Animation::from_toml(&toml).unwrap();
        let firmware =
            serde_json::to_value(firmware::profiled("costs", &animation).unwrap()).unwrap();
        let file = tempfile::NamedTempFile::new().unwrap();
        fs::write(file.path(), firmware.to_string()).unwrap();
        let output = Command::new("node")
            .arg("tests/profile.mjs")
            .arg(file.path())
            .output()
            .expect("node is installed");
        let profile: Value = serde_json::from_slice(&output.stdout).unwrap();

        let mut wrong = Vec::new();
        for (i, function) in FUNCTIONS.iter().enumerate() {
            let start = format!("let r{i} = ");
            let source = firmware["source"].as_array().unwrap();
            let line = 1 + source
                .iter()
                .position(|line| line.as_str().unwrap().trim().starts_with(&start))
                .unwrap();
            let measured = profile["lines"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["line"] == line)
                .map_or(0.0, |entry| entry["cycles"].as_f64().unwrap() / 256.0);
            let told = function.cycles as f64;
            let is_right = if told < SMALL {
                measured < SMALL
            } else {
                (0.7..1.3).contains(&(measured / told))
            };
            if !is_right {
                wrong.push(format!("{}: {measured:.0}, not {told}", function.name));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
