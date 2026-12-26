use flickerbug::{animation::Animation, export, player::Player};
use rgb::RGB8;

#[rustfmt::skip]
#[path = "exported/everything.rs"]
mod everything;

const ANIMATION: &str = include_str!("exported/everything.toml");
const RUST: &str = include_str!("exported/everything.rs");

fn animation() -> Animation {
    Animation::from_toml(ANIMATION).unwrap()
}

/// `everything.rs` is compiled into this test, so an outdated copy would prove nothing.
/// Run with `UPDATE_EXPORT=1` to refresh it after an intended change.
#[test]
fn compiled_export_is_current() {
    let rust = export::to_rust("everything", &animation()).unwrap();
    if std::env::var_os("UPDATE_EXPORT").is_some() {
        std::fs::write("tests/exported/everything.rs", rust).unwrap();
    } else {
        assert!(
            rust == RUST,
            "run UPDATE_EXPORT=1 cargo test compiled_export_is_current"
        );
    }
}

#[test]
fn compiled_export_looks_like_the_editor() {
    let player = Player::new(&animation()).unwrap();
    for t_ms in (0..5000).step_by(35) {
        let mut leds = vec![RGB8::default(); everything::WIDTH * everything::HEIGHT];
        everything::render(t_ms, &mut leds);
        assert_eq!(leds, player.frame(t_ms), "at {t_ms} ms");
    }
}
