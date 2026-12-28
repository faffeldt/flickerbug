# flickerbug

<img src="src/favicon.svg" alt="flickerbug icon" width="96" align="right">

An editor for LED panel and strip animations that you and your coding agent use together.

You adjust code, params and keyframes in the browser.
Your local agent does the same over MCP and can render the animation to look at its own work.
The result exports as plain `no_std` Rust, MP4, WebM, GIF or lossless MKV.

## Start

```sh
mise dev
```

This needs [mise](https://mise.jdx.dev), which installs Rust with the target for the chip, and Node.

Open <http://localhost:4242>.
Animations are TOML files in `animations`.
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
| `read_animation` | Get a file and its revision |
| `write_animation` | Create or replace a file, refused if it is invalid or changed in the meantime |
| `render_animation` | See any part of the loop as one image of labelled frames |
| `measure_animation` | Measure the speed on an emulated ESP32-C3, needs Node 20 or newer |
| `export_rust` | Get the Rust module |

Changes by the agent show up in the open editor at once, and Undo also reverts them.

The left half of the editor has tabs for the code, the bitmaps, the device it runs on and its speed there.
The right half shows the preview, with the params and their keyframes below it.
Square pixels, round pixels, glow and a diffuser change how the preview looks, in any combination.
They stay in your browser and do not affect exports.

## How an animation works

A formula runs once per LED and returns its colour.
It can build the picture from several layers, each one a `let` that starts with a comment.
Params are the values you adjust by hand: numbers or colours, constant or keyframed.
The format, variables and functions are described in [`src/guide.md`](src/guide.md), which agents get automatically.

Formulas are a small subset of Rust.
The export contains them unchanged, next to the same maths code that the editor runs.

## Panels and strips

`width` and `height` alone describe a full panel, or a straight strip with a height of 1.
For any other shape, pick Strips under Device: each one spreads its LEDs evenly along a line with corners.

```toml
[[strips]]
leds = 60
path = [[0.0, 0.0], [15.0, 0.0], [15.0, 7.5]]
```

The editor shows strips twice: arranged, and as one straight line in the order of the data line.
`spiral`, `snake`, `snowflake` and `strip-arch` are examples.

Up to 1,048,576 LEDs are possible, for example 1024 × 1024.
The browser needs WebGL 2 and draws them on the GPU.

## Run on an emulated ESP32-C3

Pick "Emulated ESP32-C3" in the preview to see what a real chip would make of the animation.
flickerbug then compiles the Rust export to firmware, and the browser runs its machine code instruction by instruction.
The LEDs show what arrives at the data line, so frame rate and colours are those of the firmware.
`mise dev` installs the compiler for the chip, without mise you need it once:

```sh
rustup target add riscv32imc-unknown-none-elf
```

The editor shows the frame rate and whether the CPU or the data line limits it.
The chip has 160 MHz, no floating point unit and one data line for all LEDs.
Espressif does not publish how many cycles each instruction takes, so expect the speed to be roughly right.

Set the frame rate you want as Target under Device, it is 30 fps otherwise.
Device then shows how many LEDs the data line can send that fast.
Below the code you see how many cycles the CPU has for each LED, and roughly what each function costs.

Open the Profile tab next to the code to see why an animation is slow, also while the preview runs on this computer.
It shows whether the target is reached, also in the slowest of the measured frames, how many LEDs would fit,
what limits the frame rate and which lines and functions of the formula take the time of the CPU.
A slow browser does not change these numbers, because they are in the time of the chip.

The firmware in [`src/firmware`](src/firmware) uses no SDK, and the emulator in [`src/chip`](src/chip) no libraries.
The image is one that the chip can start directly from its flash, but nobody has tried that on real hardware yet.

## Export a video

Pick a format under Export.
Exports run one after the other in the background, and the bar at the top shows their progress and cancels them.
Each contains the animation as it was when you started it, and downloads once it is done.
They are gone when flickerbug stops.

MKV is lossless: it keeps the exact colour of every pixel, but gets large.
It uses the codec FFV1, which VLC, mpv and ffmpeg play, but browsers do not.

You can also get the file directly:

```sh
curl -OJ http://localhost:4242/api/animations/ring/video/mp4
```

Videos contain the whole loop at 50 frames per second and need `ffmpeg` on the computer that runs flickerbug.

## Use the Rust export

Save the output of Export, Rust as a module and add the crates `rgb` and `libm`:

```rust
ring::render(t_ms, &mut leds);
```

`leds` is a `[RGB8]` slice, stored row by row from the top left, or in the order of the strips.
Wiring order, brightness and gamma correction are up to the firmware.
