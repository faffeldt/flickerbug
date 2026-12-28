use flickerbug::player::Player;
use rgb::RGB8;

/// Puts the code into `main`.
fn program(code: &str) -> Result<Player, String> {
    Player::new(&format!("use flickerbug::*;\nfn main() {{\n{code}\n}}"))
}

fn reds(player: &Player, from_ms: u32, to_ms: u32, count: u32) -> Vec<Vec<u8>> {
    let frames = player.play(from_ms, to_ms, count).unwrap();
    frames
        .map(|leds| leds.unwrap().iter().map(|led| led.r).collect())
        .collect()
}

fn picture(code: &str, width: usize) -> Vec<String> {
    let player = program(code).unwrap();
    let leds: Vec<RGB8> = player.play(0, 1, 1).unwrap().next().unwrap().unwrap();
    let rows = leds.chunks(width);
    rows.map(|row| {
        row.iter()
            .map(|led| if led.r > 0 { '#' } else { '.' })
            .collect()
    })
    .collect()
}

#[test]
fn a_program_keeps_its_state_between_frames() {
    let player = program(
        "let mut leds = panel!(1, 1);
         let mut frame = 0;
         loop {
             leds[0] = rgb(frame as f32 / 255.0, 0.0, 0.0);
             leds.show();
             frame += 1;
         }",
    )
    .unwrap();
    assert_eq!(reds(&player, 0, 100, 5), [[0], [1], [2], [3], [4]]);
    assert_eq!(
        reds(&player, 1000, 1010, 1),
        [[50]],
        "from the start up to there"
    );
}

#[test]
fn pauses_last_as_long_as_the_program_says() {
    let player = program(
        "let mut leds = panel!(1, 1);
         leds.fill(RED);
         leds.show();
         sleep_ms(100);
         leds.clear();
         leds.show();",
    )
    .unwrap();
    // After the end it stays as it was.
    assert_eq!(reds(&player, 0, 200, 5), [[255], [255], [255], [0], [0]]);
}

#[test]
fn printed_lines_have_a_time() {
    let player = program(
        r#"let mut leds = panel!(1, 1);
         for i in 0..3 {
             println!("i = {i}, half = {:.2}", i as f32 / 2.0);
             leds.show();
         }"#,
    )
    .unwrap();
    let mut frames = player.play(0, 60, 3).unwrap();
    assert_eq!(frames.by_ref().count(), 3);
    assert_eq!(
        frames.printed,
        "0 ms: i = 0, half = 0.00\n20 ms: i = 1, half = 0.50\n40 ms: i = 2, half = 1.00\n"
    );
}

#[test]
fn errors_while_it_runs_name_the_line() {
    let error = |code| program(code).err().unwrap();
    assert_eq!(
        error("let mut leds = panel!(2, 2);\nleds[4] = RED;"),
        "line 4: index out of bounds: the len is 4 but the index is 4"
    );
    assert!(error("let _ = 1;").contains("without a panel! or strips!"));
}

#[test]
fn a_loop_that_shows_nothing_is_stopped() {
    let error = program("let _ = panel!(1, 1);\nloop { core::hint::spin_loop(); }")
        .err()
        .unwrap();
    assert!(error.contains("showed nothing for 10 seconds"), "{error}");
}

#[test]
fn text_and_pictures_are_cut_off_at_the_edges() {
    let code = r###"let mut leds = panel!(9, 6);
        leds.text(SMALL, "Hi", -1, 1, RED);
        leds.draw(&["##", ".#", "##"], 8, -1, RED);
        leds.show();"###;
    let expected = [
        ".........",
        ".#.###..#",
        ".#..#....",
        "##..#....",
        ".#..#....",
        ".#.###...",
    ];
    assert_eq!(picture(code, 9), expected);
}

#[test]
fn text_at_agrees_with_text() {
    let by_text = r#"let mut leds = panel!(60, 8);
        leds.text(BIG, "Größe 5 €?", 1, 0, RED);
        leds.show();"#;
    let by_led = r#"let mut leds = panel!(60, 8);
        for y in 0..8 { for x in 0..60 {
            leds.set(x, y, RED * text_at(BIG, "Größe 5 €?", x as f32 - 1.0, y as f32));
        } }
        leds.show();"#;
    let picture = |code| self::picture(code, 60);
    assert_eq!(picture(by_text), picture(by_led));
    assert!(picture(by_text).iter().any(|row| row.contains('#')));
}

#[test]
fn strips_follow_their_path_one_after_the_other() {
    let strips = |strips: &str| program(&format!("strips!(5, 3, [{strips}]).show();"));
    let layout = strips(
        "Strip { leds: 4, path: &[[0.0, 0.0], [4.0, 0.0], [4.0, 2.0]] }, Strip { leds: 1, path: &[[1.0, 1.5]] }",
    )
    .unwrap()
    .layout;
    assert_eq!(
        layout.positions.unwrap(),
        [[0.0, 0.0], [2.0, 0.0], [4.0, 0.0], [4.0, 2.0], [1.0, 1.5]]
    );

    for (wrong, reason) in [
        (
            "Strip { leds: 1, path: &[[1.0, 2.5]] }",
            "strip 0: the point [1.0, 2.5] is outside",
        ),
        ("Strip { leds: 0, path: &[[0.0, 0.0]] }", "at least one LED"),
        ("Strip { leds: 1, path: &[] }", "needs a path"),
        (
            "Strip { leds: 2, path: &[[1.0, 1.0], [1.0, 1.0]] }",
            "two different points",
        ),
        (
            "Strip { leds: 2, path: &[[0.0, 0.0], [f32::NAN, 1.0]] }",
            "is outside",
        ),
    ] {
        let error = strips(wrong).err().unwrap();
        assert!(error.contains(reason), "{wrong}: {error}");
    }
}

#[test]
fn constants_can_have_any_name() {
    for shape in ["panel!(WIDTH, HEIGHT)", "strips!(WIDTH, HEIGHT, STRIPS)"] {
        let code = format!(
            "const WIDTH: i32 = 2;
             const HEIGHT: i32 = 1;
             const LEDS: usize = 2;
             const STRIPS: [Strip; 1] = [Strip {{ leds: LEDS, path: &[[0.0, 0.0], [1.0, 0.0]] }}];
             let mut leds = {shape};
             leds.fill(RED);
             leds.show();"
        );
        let player = program(&code).unwrap_or_else(|error| panic!("{shape}: {error}"));
        assert_eq!(reds(&player, 0, 1, 1), [[255, 255]]);
    }
}
