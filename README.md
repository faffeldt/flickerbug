# flickerbug

An editor for LED matrix animations that you and your coding agent use together.

You adjust layers, params and keyframes in the browser.
Your local agent does the same over MCP and can render the animation to look at its own work.
The result exports as plain `no_std` Rust.

## Start

```sh
cargo run
```

Open <http://localhost:4242>.
Animations are TOML files in `animations`.
Use `cargo run -- path/to/animations 5000` for another directory and port.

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
| `export_rust` | Get the Rust module |

Changes by the agent show up in the open editor at once, and Undo also reverts them.

## How an animation works

Each layer has a formula that runs once per LED and returns its colour.
The formula sees the layers before it as `below`, so it decides itself how to blend.
Params are the values you adjust by hand: numbers or colours, constant or keyframed.
The format, variables and functions are described in [`src/guide.md`](src/guide.md), which agents get automatically.

Formulas are a small subset of Rust.
The export contains them unchanged, next to the same maths code that the editor runs.

## Use the export

Save the output of Export Rust as a module and add the crates `rgb` and `libm`:

```rust
ring::render(t_ms, &mut leds);
```

`leds` is a `[RGB8]` slice, stored row by row from the top left.
Wiring order, brightness and gamma correction are up to the firmware.
