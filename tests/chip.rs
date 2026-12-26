//! Runs real firmware on the emulated chip. Needs Node and the Rust target that `firmware` compiles for.

use std::{io::Write, process::Command};

use flickerbug::{animation::Animation, firmware, player::Player};
use rgb::RGBA8;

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
    let mut animations = vec![(
        "everything".to_string(),
        include_str!("exported/everything.toml").to_string(),
    )];
    for entry in std::fs::read_dir("animations").unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        animations.push((name, std::fs::read_to_string(&path).unwrap()));
    }
    std::thread::scope(|scope| {
        for (name, toml) in &animations {
            scope.spawn(|| check_looks_like_the_editor(name, toml));
        }
    });
}

#[test]
fn instructions_follow_the_specification() {
    let status = Command::new("node").arg("tests/riscv.mjs").status();
    assert!(status.expect("node is installed").success());
}
