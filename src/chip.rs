//! The emulated chip. It runs in the browser, and in Node to measure animations for agents.

use std::{
    fs,
    io::{self, ErrorKind},
    process::Command,
};

use crate::firmware;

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
pub fn measure(code: &str) -> Result<String, String> {
    let failed = |error: io::Error| format!("the speed could not be measured: {error}");
    let firmware = firmware::profiled(code)?;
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
    use crate::reference::ENTRIES;

    /// Costs below this are only checked to be small.
    const SMALL: f64 = 100.0;

    #[test]
    fn functions_cost_what_the_author_is_told() {
        let functions: Vec<_> = ENTRIES
            .iter()
            .filter_map(|entry| Some((entry, entry.cycles?)))
            .collect();
        assert!(functions.len() >= 20);
        let mut code = "use flickerbug::*;\nfn main() {\nlet mut leds = panel!(16, 16);\nloop {\n\
            let t = seconds();\nfor i in 0..leds.len() {\nlet [x, y] = leds.position(i);\n\
            let v = x * 0.13 + y * 0.07;\nlet w = y * 0.19 - x * 0.11;\n"
            .to_string();
        let mut sum = "rgb(v, w, t)".to_string();
        for (i, (function, _)) in functions.iter().enumerate() {
            // Different inputs, so the compiler cannot share work between the functions.
            writeln!(code, "let v{i} = v + {i}.0 * 0.01;").unwrap();
            writeln!(code, "let c{i} = rgb(w, v{i}, t);").unwrap();
            let (args, returns) = function.signature.split_once(") -> ").unwrap();
            let mut numbers = [format!("v{i}"), "w".into(), "t".into()].into_iter();
            let args: Vec<String> = args
                .split(", ")
                .enumerate()
                .map(|(at, arg)| match arg.rsplit_once(": ").unwrap().1 {
                    "Color" if at == 0 => "rgb(v, w, t)".into(),
                    "Color" => format!("c{i}"),
                    "&[&str]" => r##"&["#.##", ".##.", "#..#"]"##.into(),
                    "f32" => numbers.next().unwrap(),
                    other => panic!("{other}"),
                })
                .collect();
            writeln!(code, "let r{i} = {}({});", function.name, args.join(", ")).unwrap();
            sum += &match returns {
                "Color" => format!(" + r{i}"),
                _ => format!(" + rgb(r{i}, v, w)"),
            };
        }
        code += &format!("leds[i] = {sum};\n}}\nleds.show();\n}}\n}}\n");
        let firmware = serde_json::to_value(firmware::profiled(&code).unwrap()).unwrap();
        let file = tempfile::NamedTempFile::new().unwrap();
        fs::write(file.path(), firmware.to_string()).unwrap();
        let output = Command::new("node")
            .arg("tests/profile.mjs")
            .arg(file.path())
            .output()
            .expect("node is installed");
        let profile: Value = serde_json::from_slice(&output.stdout).unwrap();

        let mut wrong = Vec::new();
        for (i, (function, told)) in functions.iter().enumerate() {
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
            let told = f64::from(*told);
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
