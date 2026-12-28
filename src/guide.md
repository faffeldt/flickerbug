flickerbug edits animations for LED panels and strips.
A person may have the same animation open in the browser, where your changes appear at once.
Read before you write, render after you write, and look at the image before you say it is done.

An animation is a complete Rust program in one file:

```rust
use flickerbug::*;

const HEART: [&str; 5] = [
    ".#.#.",
    "#####",
    "#####",
    ".###.",
    "..#..",
];

fn main() {
    let mut leds = panel!(32, 9);
    let mut beats = 0;
    loop {
        // Layer: backdrop
        for y in 0..leds.height {
            for x in 0..leds.width {
                let wave = sin(x as f32 * 0.3 + seconds() * 2.0) * 0.5 + 0.5;
                leds.set(x, y, hex(0x081030) * wave);
            }
        }

        // Layer: heart
        let ms = millis() % 1000;
        let glow = keyed(ms, &[(0, 1.0, Ease::Smooth), (600, 0.2, Ease::Smooth), (1000, 1.0, Ease::Linear)]);
        leds.draw(&HEART, 1, 2, RED * glow);

        // Layer: text
        leds.text(SMALL, "Hello", 9, 2, WHITE);

        leds.show();
        if millis() / 1000 > beats {
            beats += 1;
            println!("beat {beats}");
        }
    }
}
```

- Create the LEDs once at the start of `main`, then draw a frame and call `leds.show()` in a loop.
  `show` keeps what is drawn, so call `leds.clear()` or draw over everything for a new picture.
- It is normal Rust without the standard library: functions, structs, arrays and variables that live between frames work,
  `Vec`, `String` and `format!` do not. Macros like `println!` format values.
- Put everything worth tweaking into a `const` with a clear name at the top, because the person edits the code by hand.
- Build a picture from layers, each starting with a comment like `// Layer: ring`.
  Colours can be added to blend light, use `mix` or `if` to cover what is behind.
- Colours can be added, subtracted and multiplied by a number. Channels are 0 to 1 and clamped at the end.
- Text needs no bitmaps of your own: `leds.text` writes with a font, `text_width` tells how much room it needs.
- Pictures are lists of rows with `#` for on. Draw them with `leds.draw`, one per pose to animate a sprite.
- Compute motion from `millis()` or `seconds()` and it has the same speed everywhere.
  In the editor each frame takes 20 ms, on a chip as long as it takes.
  For a loop use `millis() % LOOP_MS`, with `keyed` for values that change at certain times.
- A loop that never calls `leds.show()` is stopped. To wait, use `sleep_ms`.
- `println!` writes to the console of the editor. `render_animation` returns those lines, so use it to look inside.
- For LEDs that do not fill a panel use `strips!`, with the strips in the order of the data line.
  Go through them with `for i in 0..leds.len()`, `leds.position(i)` and `leds[i]`.
  Points use the same units as x and y and lie between 0 and width - 1 or height - 1.
  For a ring, use many short lines and end one LED before the first point.
- `leds.target_fps(60)` says which frame rate the person wants on an ESP32-C3 with one data line, 30 without it.
  It does not change how the animation looks. Plan for it before you write code:
  - The data line sends an LED in 0.03 ms, so at most 1101 LEDs reach 30 fps and 545 reach 60 fps.
  - The CPU has 160,000,000 / fps / LEDs cycles for each LED. Costs of functions are listed below.
    Compute what does not depend on the LED once per frame, outside of the loop over the LEDs.
  - Check with `measure_animation` if speed matters. Its numbers are estimates, so leave some room.
- `GET /api/animations/{name}/project` on this server is a tar archive with a Cargo project for the chip.

