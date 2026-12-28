//! Runs real firmware on the emulated chip. Needs Node and the Rust target that `firmware` compiles for.

use std::{io::Write, process::Command};

use flickerbug::{chip, firmware, player::Player};
use rgb::RGBA8;
use serde_json::Value;

fn check_looks_like_the_editor(name: &str, code: &str) {
    let player = Player::new(code).unwrap();
    let mut image = tempfile::NamedTempFile::new().unwrap();
    image.write_all(&firmware::build(code).unwrap()).unwrap();

    let times = [0, 740, 1580];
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
        let leds = player.play(t_ms, t_ms + 1, 1).unwrap().next().unwrap();
        let expected: Vec<RGBA8> = leds
            .unwrap()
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
    check_looks_like_the_editor("everything", include_str!("programs/everything.rs"));
    check_looks_like_the_editor("strips", include_str!("programs/strips.rs"));
}

#[test]
fn the_profile_shows_which_line_is_slow() {
    let code = "use flickerbug::*;
fn main() {
    let mut leds = panel!(8, 8);
    loop {
        for i in 0..leds.len() {
            let [x, y] = leds.position(i);
            let cheap = x * 0.5;
            let slow = noise(x, y, seconds());
            leds[i] = rgb(cheap, slow, 0.0);
        }
        leds.show();
    }
}
";
    let firmware = serde_json::to_value(firmware::profiled(code).unwrap()).unwrap();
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

    let lines = profile["lines"].as_array().unwrap();
    let count = code.lines().count() as f64;
    assert!(
        lines
            .iter()
            .all(|line| (1.0..=count).contains(&number(&line["line"]))),
        "{lines:?}"
    );
    let slowest = lines
        .iter()
        .max_by(|a, b| number(&a["cycles"]).total_cmp(&number(&b["cycles"])))
        .unwrap();
    assert_eq!(slowest["line"], 8);
    assert_eq!(slowest["functions"][0]["name"], "noise");
}

#[test]
fn a_report_says_whether_the_target_is_reached() {
    let report = |target_fps: u32| {
        let code = format!(
            "use flickerbug::*;
            fn main() {{
                let mut leds = panel!(16, 16);
                leds.target_fps({target_fps});
                loop {{
                    for i in 0..leds.len() {{
                        let [x, y] = leds.position(i);
                        leds[i] = rgb(noise(x, y, seconds()), 0.0, 0.0);
                    }}
                    leds.show();
                }}
            }}"
        );
        chip::measure(&code).unwrap()
    };
    let reached = report(60);
    assert!(
        reached.starts_with("Holds the target of 60 fps"),
        "{reached}"
    );
    assert!(
        reached.contains("line 8: `leds[i] = rgb(noise(x, y, seconds()), 0.0, 0.0);` (noise"),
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
fn sleeping_is_no_work_for_the_chip() {
    let report = chip::measure(
        "use flickerbug::*;
        fn main() {
            let mut leds = panel!(8, 8);
            loop {
                leds.show();
                sleep_ms(50);
            }
        }",
    )
    .unwrap();
    assert!(
        report.starts_with("Misses the target of 30 fps: it sleeps too long."),
        "{report}"
    );
    assert!(report.contains(": 20 fps on average"), "{report}");
    assert!(report.contains("CPU on average: 1 %"), "{report}");
}

#[test]
fn the_chip_prints_to_its_usb_port() {
    let code = r#"use flickerbug::*;
fn main() {
    let mut leds = panel!(1, 1);
    println!("x = {:.1} ✓", 1.5);
    loop {
        leds.show();
    }
}
"#;
    let mut image = tempfile::NamedTempFile::new().unwrap();
    image.write_all(&firmware::build(code).unwrap()).unwrap();
    let output = Command::new("node")
        .arg("tests/chip-prints.mjs")
        .arg(image.path())
        .output()
        .expect("node is installed");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "x = 1.5 ✓\n");
}

#[test]
fn instructions_follow_the_specification() {
    let status = Command::new("node").arg("tests/riscv.mjs").status();
    assert!(status.expect("node is installed").success());
}
