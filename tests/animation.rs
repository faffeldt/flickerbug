use flickerbug::animation::Animation;

const BY_HAND: &str = r##"width = 16
height = 1
duration_ms = 2400
target_fps = 60
code = '''
// It's kept as it is, "quotes" and \ too.
dot(x, y) * color
'''

[[strips]]
leds = 60
path = [[0.0, 0.0], [15.0, 0.0], [15.0, 7.5]]

[[strips]]
leds = 60
path = [
    [0.0, 15.59], [2.0, 15.59], [3.0, 13.86], [4.0, 15.59], [6.0, 15.59], [7.0, 13.86], [6.0, 12.12], [8.0, 12.12],
    [9.0, 10.39], [10.0, 12.12],
]

[params.color]
keys = [{ at_ms = 0, value = "#10204a" }]

[params.radius]
min = 0.0
max = 14.0
keys = [
  { at_ms = 0, value = 0.1, ease = "smooth" },
  { at_ms = 2400, value = 13.0 },
]

[bitmaps]
dot = '''
.#.
###
'''
"##;

#[test]
fn saving_keeps_the_format_of_a_file_written_by_hand() {
    assert_eq!(Animation::from_toml(BY_HAND).unwrap().to_toml(), BY_HAND);
}

#[test]
fn any_code_survives_saving() {
    let mut animation = Animation::from_toml(BY_HAND).unwrap();
    for text in [
        "",
        "x",
        "\n\nx\n",
        "a'''b\n",
        "a\r\nb\u{7}\n",
        "\\n\n\"\"\"",
        "x\n''",
    ] {
        animation.code = text.into();
        let saved = Animation::from_toml(&animation.to_toml()).unwrap();
        assert_eq!(saved.code, text);
    }
}
