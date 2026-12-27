//! Runs real firmware on the emulated chip. Needs Node and the Rust target that `firmware` compiles for.

use std::{io::Write, process::Command};

use flickerbug::{animation::Animation, chip, firmware, player::Player};
use rgb::RGBA8;
use serde_json::Value;

fn check_looks_like_the_editor(name: &str, toml: &str) {
    let animation = Animation::from_toml(toml).unwrap();
    let player = Player::new(&animation).unwrap();
    let mut image = tempfile::NamedTempFile::new().unwrap();
    image
        .write_all(&firmware::build(name, &animation).unwrap())
        .unwrap();

    let times = [0, 1, 2].map(|third| animation.duration_ms * third / 3 + 7 * third);
    let output = Command::new("node")
        .arg("tests/chip.mjs")
        .arg(image.path())
        .arg(player.layout.leds.to_string())
        .args(times.map(|t_ms| t_ms.to_string()))
        .output()
        .expect("node is installed");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{name}: {error}");

    let frames = output.stdout.chunks(player.layout.leds * 4);
    assert_eq!(frames.len(), times.len());
    for (t_ms, frame) in times.into_iter().zip(frames) {
        let expected: Vec<RGBA8> = player
            .frame(t_ms)
            .iter()
            .map(|led| led.with_alpha(255))
            .collect();
        let shown: Vec<RGBA8> = frame
            .chunks(4)
            .map(|c| RGBA8::new(c[0], c[1], c[2], c[3]))
            .collect();
        assert!(shown == expected, "{name} at {t_ms} ms");
    }
}

#[test]
fn the_chip_shows_the_same_as_the_editor() {
    check_looks_like_the_editor("everything", include_str!("exported/everything.toml"));
    check_looks_like_the_editor("strips", include_str!("exported/strips.toml"));
}

#[test]
fn the_profile_shows_which_line_is_slow() {
    let toml = r#"
width = 8
height = 8
duration_ms = 1000
code = '''
let cheap = x * 0.5;
let slow = noise(x, y, t);
rgb(cheap, slow, 0.0)
'''
"#;
    let animation = Animation::from_toml(toml).unwrap();
    let firmware = serde_json::to_value(firmware::profiled("slow", &animation).unwrap()).unwrap();
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(firmware.to_string().as_bytes()).unwrap();
    let output = Command::new("node")
        .arg("tests/profile.mjs")
        .arg(file.path())
        .output()
        .expect("node is installed");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    let profile: Value = serde_json::from_slice(&output.stdout).unwrap();

    let number = |value: &Value| value.as_f64().unwrap();
    let busy = number(&profile["busyCycles"]);
    let missing = busy - number(&profile["cycles"]);
    assert!(missing.abs() < busy / 1000.0, "{missing} of {busy} cycles");

    let source = firmware["source"].as_array().unwrap();
    let lines = profile["lines"].as_array().unwrap();
    let slowest = lines
        .iter()
        .max_by(|a, b| number(&a["cycles"]).total_cmp(&number(&b["cycles"])))
        .unwrap();
    let line = slowest["line"].as_u64().unwrap() as usize;
    assert_eq!(
        source[line - 1].as_str().unwrap().trim(),
        "let slow = noise(x, y, t);"
    );
    assert_eq!(
        line as u64 - firmware["formula"]["start"].as_u64().unwrap(),
        2,
        "line of the formula"
    );
    assert_eq!(slowest["functions"][0]["name"], "noise");
}

#[test]
fn a_report_says_whether_the_target_is_reached() {
    let report = |target_fps: u32| {
        let toml = format!(
            "width = 16\nheight = 16\nduration_ms = 1000\ntarget_fps = {target_fps}\n\
             code = \"rgb(noise(x, y, t), 0.0, 0.0)\""
        );
        chip::measure("target", &Animation::from_toml(&toml).unwrap()).unwrap()
    };
    let reached = report(60);
    assert!(
        reached.starts_with("Holds the target of 60 fps"),
        "{reached}"
    );
    assert!(
        reached.contains("line 1: `rgb(noise(x, y, t), 0.0, 0.0)` (noise"),
        "{reached}"
    );

    let missed = report(400);
    assert!(
        missed.starts_with("Misses the target of 400 fps"),
        "{missed}"
    );
    assert!(missed.contains("at most 73 LEDs"), "{missed}");
    assert!(missed.contains("faster in the slowest frame"), "{missed}");
}

#[test]
fn instructions_follow_the_specification() {
    let status = Command::new("node").arg("tests/riscv.mjs").status();
    assert!(status.expect("node is installed").success());
}
