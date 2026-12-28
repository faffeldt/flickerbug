<div align="center">

<img src="src/favicon.svg" alt="" width="112">

# flickerbug

**Write LED animations in Rust, together with your coding agent, and watch them run while you type.**

[![License: MIT](https://img.shields.io/badge/license-MIT-ff3d9a)](LICENSE)
![Rust](https://img.shields.io/badge/animations-Rust-ff3d9a)
![ESP32-C3](https://img.shields.io/badge/firmware-ESP32--C3-ff3d9a)
![MCP](https://img.shields.io/badge/agents-MCP-ff3d9a)

<a href="docs/demo.mp4">
  <img src="docs/demo.webp" width="800"
    alt="Editing an animation by hand and by an agent, then profiling it on the emulated chip">
</a>

[Watch the demo as a sharper video](docs/demo.mp4)

</div>

> [!WARNING]
> **This project is heavily vibecoded and made for my personal use.**
> Use it at your own risk.
> Do not expect it to be maintained: issues and pull requests may never get an answer.
> Feel free to fork it.

## What it does

- **Live editor.** Completion, documentation and compiler errors while you type, with the preview right next to it.
- **Made for agents.** Your agent edits the same files over MCP and renders frames to look at its own work.
- **Any shape.** Panels, or strips bent along any path, with up to 1,048,576 LEDs.
- **A chip without the chip.** An emulated ESP32-C3 runs the real firmware in the browser, and a profiler shows
  which lines are slow.
- **Exports.** MP4, WebM, GIF, lossless MKV, a Cargo project or ESP32-C3 firmware.

<div align="center">
<img src="docs/electricity.webp" alt="Lightning that branches through a panel" height="200">
<img src="docs/snowflake.webp" alt="Sparks running along a strip in the shape of a snowflake" height="200">
<img src="docs/fire.webp" alt="A fire" height="200">
<br>
<img src="docs/robot-party.webp" alt="Robots dancing in the snow below a running text" width="800">
<br>
<a href="docs/lofi-beamer.webm">
  <img src="docs/lofi-beamer.webp" alt="A fox with headphones yawns at its laptop and wakes the cat" width="800">
</a>
</div>

These are `electricity`, `snowflake`, `fire`, `robot-party` and `lofi-beamer` from [`animations`](animations).
The last one is also a [video that loops](docs/lofi-beamer.webm), made for a projector.
Each example there starts with a list of what it shows, and its comments explain why something is done that way.
Start with `hello`, then `ring` and `fire`.

## Start

You need [mise](https://mise.jdx.dev), which installs Node and Rust with everything else that is required.
Exporting videos also needs `ffmpeg`.

```sh
git clone https://github.com/faffeldt/flickerbug
cd flickerbug
mise trust
mise dev
```

The first start downloads and bundles [CodeMirror](https://codemirror.net), the code editor.
To use `cargo build` or `cargo test` directly, run `mise vendor` once before.

Open <http://localhost:4242>.
The browser has to support WebGL 2 and WebAssembly JSPI, as Chrome and Edge do since version 137.

Animations are Rust files in `animations`.
Use `mise dev path/to/animations 5000` for another directory and port.
flickerbug compiles and runs them on your computer, so only open animations that you trust.

## Connect an agent

While flickerbug is running:

```sh
claude mcp add --transport http flickerbug http://localhost:4242/mcp
```

Any other agent that supports MCP over HTTP can use the same address.
Then ask for something like "make a campfire with sparks for a 16 × 16 panel".

| Tool | Purpose |
| --- | --- |
| `list_animations` | List all animations |
| `read_animation` | Get the code and its revision |
| `write_animation` | Create or replace the code and get what the compiler says, refused if it changed in the meantime |
| `render_animation` | See any part as one image of labelled frames, with what the animation printed |
| `measure_animation` | Measure the speed on an emulated ESP32-C3 |

Changes by the agent show up in the open editor at once, and Undo also reverts them.

## Write an animation

An animation is a complete program with its own `main` and loop:

```rust
use flickerbug::*;

fn main() {
    let mut leds = panel!(32, 9);
    loop {
        leds.clear();
        let x = 32 - (millis() / 50 % 62) as i32;
        leds.text(BIG, "Hello", x, 1, hsv(seconds() * 0.1, 1.0, 1.0));
        leds.show();
    }
}
```

`leds.show()` ends a frame, everything else is up to you: variables that live between frames, your own functions,
or only some of the LEDs.
Bitmaps are rows of `#` and `.` in the code, `leds.draw` shows them.
`leds.text` writes with two built-in fonts.
`println!` writes to the console below the code.

The Reference tab lists all functions with examples, and the same text appears when you hover over one or complete it.
It comes from the comments in [`project/flickerbug`](project/flickerbug), the crate that animations use.
[`src/guide.md`](src/guide.md) explains the rest to agents.

In the editor each frame takes 20 ms, and time only passes in `show` and `sleep_ms`.
So a slow computer shows an animation slowly, but every frame is the same as in a video.
Going back in time runs the program again from the start.
If that takes too long it starts right there instead, without what it remembered.

Square pixels, round pixels, glow and a diffuser change how the preview looks, in any combination.
They stay in your browser and do not affect exports.

## Panels and strips

`panel!(16, 16)` is a full panel, or a straight strip with a height of 1.
For any other shape, `strips!` spreads the LEDs of each strip evenly along a line with corners:

```rust
let mut leds = strips!(16, 8, [Strip { leds: 60, path: &[[0.0, 0.0], [15.0, 0.0], [15.0, 7.0]] }]);
```

The editor shows strips twice: arranged, and as one straight line in the order of the data line.
`spiral`, `snake`, `snowflake` and `strip-arch` are examples.

Up to 1,048,576 LEDs are possible, for example 1024 × 1024.

## Run on an emulated ESP32-C3

Pick "Emulated ESP32-C3" in the preview to see what a real chip would make of the animation.
flickerbug then compiles it to firmware, and the browser runs its machine code instruction by instruction.
The LEDs show what arrives at the data line, so frame rate and colours are those of the firmware.
The editor shows the frame rate and whether the CPU, the data line or `sleep_ms` limits it.
The chip has 160 MHz, no floating point unit and one data line for all LEDs.
Espressif does not publish how many cycles each instruction takes, so expect the speed to be roughly right.

Set the frame rate you want with `leds.target_fps(60)`, it is 30 fps otherwise.
Device then shows how many LEDs the data line can send that fast.
Reference shows how many cycles the CPU has for each LED, and roughly what each function costs.

Open the Profile tab next to the code to see why an animation is slow, also while the preview runs on this computer.
It shows whether the target is reached, also in the slowest of the measured frames, how many LEDs would fit,
what limits the frame rate and which lines and functions take the time of the CPU.
A slow browser does not change these numbers, because they are in the time of the chip.

The firmware in [`project`](project) uses no SDK, and the emulator in [`src/chip`](src/chip) no libraries.
The image is one that the chip can start directly from its flash, but nobody has tried that on real hardware yet.

## Export a video

Pick a format under Export and say how long it should be.
Exports run one after the other in the background, and the bar at the top shows their progress and cancels them.
Each contains the animation as it was when you started it, and downloads once it is done.
They are gone when flickerbug stops.

MKV is lossless: it keeps the exact colour of every pixel, but gets large.
It uses the codec FFV1, which VLC, mpv and ffmpeg play, but browsers do not.

You can also get the file directly:

```sh
curl -OJ "http://localhost:4242/api/animations/ring/video/mp4?seconds=10"
```

Videos start at the beginning, have 50 frames per second and need `ffmpeg` on the computer that runs flickerbug.

## Run it on a chip

Export, ESP32-C3 firmware is an image for the start of the flash.
Export, Rust project is the same as a Cargo project, with the animation in `src/animation.rs`:

```sh
cargo build --release --target riscv32imc-unknown-none-elf
```

The data line is pin 10, see `project/flickerbug/src/board/esp32c3.rs`.
`println!` writes to the USB port there.
For another chip, add a module next to that file.

## License

[MIT](LICENSE).
