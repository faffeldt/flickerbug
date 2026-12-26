# flickerbug

Write LED matrix effects in Rust and see them live in the browser, no microcontroller needed.

- `effects/`: the effects. `no_std`, no allocation, no web or hardware dependencies.
- `web/`: compiles the effects to WASM and draws them as a 16x16 matrix on a canvas.

## Run

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve
```

Run `trunk serve` in the repo root and open <http://localhost:8080>.
Saving a file in `effects/` or `web/` rebuilds and reloads the tab.
Panics in an effect show up in the browser console.

Run the tests with `cargo test -p effects`.

## Add an effect

1. Create `effects/src/my_effect.rs`:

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

2. Add `pub mod my_effect;` to `effects/src/lib.rs`.
3. Show it by changing `crosshair::render` to `my_effect::render` in the imports of `web/src/main.rs`.

`t_ms` is the elapsed time in milliseconds.
`(0, 0)` is the top left LED, x grows to the right and y grows down.
The buffer keeps its content between frames, so set every pixel you want to change or clear.
