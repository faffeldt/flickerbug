# flickerbug

See Rust LED effects live in the browser, no microcontroller needed.

flickerbug is a dev tool for projects that contain LED effects.
It calls your render function on every browser frame and draws the resulting RGB buffer on a canvas.
Your effects never depend on it, so they can stay `no_std` and go into real firmware unchanged.

## Try the example

[`examples/matrix`](examples/matrix) is a standalone project that uses flickerbug from this checkout:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd examples/matrix
trunk serve
```

Open <http://localhost:8080>.
Saving a file rebuilds and reloads the tab.

## Debug an effect

- Pause, then step forward or back by the given number of milliseconds.
- Type a time to jump to it.
- Click an LED to see its position, buffer index and current colour.
  The values keep updating while the effect plays.
- A panic in an effect is shown below the controls and in the browser console.

Stepping back and jumping call the effect with the new time, they do not restore the buffer.
An effect that builds on its previous frame can therefore look different than it did when playing.

## Use it in your own project

Your effects live in a library crate.
Add these pieces next to it:

1. flickerbug as a dev-dependency in `Cargo.toml`:

   ```toml
   [dev-dependencies]
   flickerbug = { git = "https://github.com/faffeldt/flickerbug" }
   ```

2. `examples/preview.rs`, which connects an effect to flickerbug:

   ```rust
   fn main() {
       flickerbug::run(16, 16, |t_ms, leds| my_effects::render(t_ms, leds));
   }
   ```

   `t_ms` is the elapsed time in milliseconds.
   `leds` is a `&mut [RGB8]` from the [`rgb`](https://crates.io/crates/rgb) crate, stored row by row from the top left.
   It keeps its content between frames.

3. `Trunk.toml`:

   ```toml
   [build]
   example = "preview"

   [watch]
   watch = ["src", "examples", "index.html"]
   ```

4. `index.html`:

   ```html
   <!doctype html>
   <html lang="en">
     <head>
       <meta charset="utf-8" />
       <title>my effects</title>
       <link data-trunk rel="rust" />
     </head>
     <body></body>
   </html>
   ```

Then run `trunk serve` in your project.
