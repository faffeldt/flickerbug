use std::{process::Command, time::Duration};

use flickerbug::{exports::Exports, player::Player, video::Format};

fn player() -> Player {
    Player::new(
        "use flickerbug::*;
        fn main() {
            let mut leds = panel!(40, 40);
            loop {
                for i in 0..leds.len() {
                    let [x, y] = leds.position(i);
                    leds[i] = rgb(x / 40.0, y / 40.0, random(x, y, seconds()));
                }
                leds.show();
            }
        }",
    )
    .unwrap()
}

#[tokio::test]
async fn the_mkv_contains_the_exact_colours_of_every_led() {
    let export = Exports::new().start("a".into(), Format::Mkv, player(), 0.1);
    let video = export.video().await.unwrap();
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), video.read(0, video.bytes as usize).unwrap()).unwrap();

    let decoded = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-i"])
        .arg(file.path())
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .unwrap()
        .stdout;

    let pitch = 32;
    let side = 40 * pitch;
    let frames: Vec<_> = decoded.chunks(side * side * 3).collect();
    assert_eq!(frames.len(), 5);
    let player = player();
    let expected = player.play(0, 100, 5).unwrap();
    for (i, (frame, leds)) in frames.into_iter().zip(expected).enumerate() {
        for (led, color) in leds.unwrap().into_iter().enumerate() {
            let middle = |led: usize| led * pitch + pitch / 2;
            let at = (middle(led / 40) * side + middle(led % 40)) * 3;
            assert_eq!(
                frame[at..at + 3],
                [color.r, color.g, color.b],
                "LED {led} in frame {i}"
            );
        }
    }
}

#[tokio::test]
async fn removing_an_export_makes_way_for_the_next() {
    let exports = Exports::new();
    let long = exports.start("long".into(), Format::Mkv, player(), 600.0);
    let waiting = exports.start("waiting".into(), Format::Mp4, player(), 600.0);
    let next = exports.start("next".into(), Format::Mp4, player(), 0.1);
    tokio::time::sleep(Duration::from_millis(300)).await;

    exports.remove(waiting.id);
    exports.remove(long.id);

    assert!(next.video().await.is_ok());
    assert!(long.video().await.is_err());
    assert!(waiting.video().await.is_err());
    assert_eq!(exports.list().len(), 1);
}
