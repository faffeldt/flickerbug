use flickerbug::{animation::Animation, export, player::Player};
use rgb::RGB8;

#[rustfmt::skip]
#[path = "exported/everything.rs"]
mod everything;

#[rustfmt::skip]
#[path = "exported/strips.rs"]
mod strips;

/// The generated modules are compiled into this test, so an outdated copy would prove nothing.
/// Run with `UPDATE_EXPORT=1` to refresh them after an intended change.
fn check_current(name: &str, toml: &str, compiled: &str) {
    let rust = export::to_rust(name, &Animation::from_toml(toml).unwrap()).unwrap();
    if std::env::var_os("UPDATE_EXPORT").is_some() {
        std::fs::write(format!("tests/exported/{name}.rs"), rust).unwrap();
    } else {
        assert!(
            rust == compiled,
            "run UPDATE_EXPORT=1 cargo test is_current"
        );
    }
}

fn check_looks_like_the_editor(toml: &str, count: usize, render: fn(u32, &mut [RGB8])) {
    let player = Player::new(&Animation::from_toml(toml).unwrap()).unwrap();
    for t_ms in (0..5000).step_by(35) {
        let mut leds = vec![RGB8::default(); count];
        render(t_ms, &mut leds);
        assert_eq!(leds, player.frame(t_ms), "at {t_ms} ms");
    }
}

#[test]
fn everything_is_current() {
    check_current(
        "everything",
        include_str!("exported/everything.toml"),
        include_str!("exported/everything.rs"),
    );
}

#[test]
fn everything_looks_like_the_editor() {
    check_looks_like_the_editor(
        include_str!("exported/everything.toml"),
        everything::LEDS,
        everything::render,
    );
}

#[test]
fn strips_is_current() {
    check_current(
        "strips",
        include_str!("exported/strips.toml"),
        include_str!("exported/strips.rs"),
    );
}

#[test]
fn strips_looks_like_the_editor() {
    check_looks_like_the_editor(
        include_str!("exported/strips.toml"),
        strips::LEDS,
        strips::render,
    );
}
