# flickerbug

<img src="src/favicon.svg" alt="flickerbug icon" width="96" align="right">

An editor for LED panel and strip animations that you and your coding agent use together.

You write a small Rust program in the browser, with completion, documentation and errors while you type.
Your local agent does the same over MCP and can render the animation to look at its own work.
The result exports as a Cargo project, ESP32-C3 firmware, MP4, WebM, GIF or lossless MKV.

## Start

```sh
mise dev
```

This needs [mise](https://mise.jdx.dev), which installs Node and Rust with rust-analyzer and the targets for the browser and
the chip.

Open <http://localhost:4242>.
Animations are Rust files in `animations`.
The browser has to support WebAssembly JSPI, as Chrome and Edge do since version 137.
Use `mise dev path/to/animations 5000` for another directory and port.

## Connect an agent

While flickerbug is running:

```sh
claude mcp add --transport http flickerbug http://localhost:4242/mcp
```

Any other agent that supports MCP over HTTP can use the same address.

| Tool | Purpose |
| --- | --- |
| `list_animations` | List all animations |
| `read_animation` | Get the code and its revision |
| `write_animation` | Create or replace the code and get what the compiler says, refused if it changed in the meantime |
| `render_animation` | See any part as one image of labelled frames, with what the animation printed |
| `measure_animation` | Measure the speed on an emulated ESP32-C3 |

Changes by the agent show up in the open editor at once, and Undo also reverts them.

The left half of the editor has tabs for the code, a reference of everything an animation can use, the device it runs on
and its speed there.
The right half shows the preview.
Square pixels, round pixels, glow and a diffuser change how the preview looks, in any combination.
They stay in your browser and do not affect exports.

## How an animation works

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

## Panels and strips

`panel!(16, 16)` is a full panel, or a straight strip with a height of 1.
For any other shape, `strips!` spreads the LEDs of each strip evenly along a line with corners:

```rust
let mut leds = strips!(16, 8, [Strip { leds: 60, path: &[[0.0, 0.0], [15.0, 0.0], [15.0, 7.0]] }]);
```

The editor shows strips twice: arranged, and as one straight line in the order of the data line.
`spiral`, `snake`, `snowflake` and `strip-arch` are examples.

The animations in `animations/` are also there to learn from.
Each one starts with a list of what it shows, and its comments explain why something is done that way.
Start with `hello`, then `ring` and `fire`.

Up to 1,048,576 LEDs are possible, for example 1024 × 1024.
The browser needs WebGL 2.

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
