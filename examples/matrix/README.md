# matrix effects

LED matrix effects in `no_std` Rust, previewed with flickerbug.

- `src/`: the effects and the `Frame` they draw into. No allocation, no web or hardware dependencies.
- `examples/preview.rs`: shows one effect in flickerbug.

Run `trunk serve` in this directory for the preview and `cargo test` for the tests.

## Add an effect

1. Create `src/my_effect.rs`:

   ```rust
   use crate::{Frame, RGB8};

   pub fn render(t_ms: u32, frame: &mut Frame) {
       let x = (t_ms / 100) as usize % frame.width();
       for y in 0..frame.height() {
           for column in 0..frame.width() {
               let b = if column == x { 255 } else { 0 };
               frame.set(column, y, RGB8 { r: 0, g: 0, b });
           }
       }
   }
   ```

2. Add `pub mod my_effect;` to `src/lib.rs`.
3. Show it by changing `crosshair::render` to `my_effect::render` in `examples/preview.rs`.

`(0, 0)` is the top left LED, x grows to the right and y grows down.
The buffer keeps its content between frames, so set every pixel you want to change or clear.
