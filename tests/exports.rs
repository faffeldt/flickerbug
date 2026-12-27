use std::time::Duration;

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
async fn removing_an_export_makes_way_for_the_next() {
    let exports = Exports::new();
    let long = exports.start("long".into(), Format::Mp4, player(60_000));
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
