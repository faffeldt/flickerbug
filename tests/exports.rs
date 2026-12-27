use std::{process::Command, time::Duration};

use flickerbug::{animation::Animation, exports::Exports, player::Player, video::Format};

fn player(duration_ms: u32) -> Player {
    let toml = format!(
        r#"
width = 40
height = 40
duration_ms = {duration_ms}
code = "rgb(x / width, y / height, random(x, y, t))"
"#
    );
    Player::new(&Animation::from_toml(&toml).unwrap()).unwrap()
}

#[tokio::test]
async fn the_mkv_contains_the_exact_colours_of_every_led() {
    let export = Exports::new().start("a".into(), Format::Mkv, player(100));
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
    for (i, frame) in frames.into_iter().enumerate() {
        for (led, color) in player(100).frame(i as u32 * 20).into_iter().enumerate() {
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
    let long = exports.start("long".into(), Format::Mkv, player(60_000));
    let waiting = exports.start("waiting".into(), Format::Mp4, player(60_000));
    let next = exports.start("next".into(), Format::Mp4, player(100));
    tokio::time::sleep(Duration::from_millis(300)).await;

    exports.remove(waiting.id);
    exports.remove(long.id);

    assert!(next.video().await.is_ok());
    assert!(long.video().await.is_err());
    assert!(waiting.video().await.is_err());
    assert_eq!(exports.list().len(), 1);
}
