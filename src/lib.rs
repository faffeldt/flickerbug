//! Runs LED effects in the browser and draws them on a canvas.

use std::f64::consts::TAU;

pub use rgb::RGB8;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, console, window};

const LED_PITCH: f64 = 40.0;
const LED_RADIUS: f64 = 15.0;
const VIEW: &str = r#"
<style>
  body { margin: 0; min-height: 100vh; display: grid; place-items: center; background: #111; }
  canvas { max-width: 95vmin; background: #000; }
</style>
<canvas></canvas>
"#;

/// Calls `render` with the elapsed milliseconds and the LED buffer on every browser frame and draws the result.
///
/// The buffer holds `width * height` LEDs row by row, starting at the top left.
/// It keeps its content between frames.
pub fn run(width: usize, height: usize, render: impl FnMut(u32, &mut [RGB8]) + 'static) {
    std::panic::set_hook(Box::new(|info| console::error_1(&info.to_string().into())));

    let document = window().unwrap().document().unwrap();
    document
        .body()
        .expect("page has a body")
        .set_inner_html(VIEW);
    let canvas: HtmlCanvasElement = document
        .query_selector("canvas")
        .unwrap()
        .unwrap()
        .unchecked_into();
    canvas.set_width((width as f64 * LED_PITCH) as u32);
    canvas.set_height((height as f64 * LED_PITCH) as u32);
    let context = canvas.get_context("2d").unwrap().unwrap().unchecked_into();

    animate(
        context,
        width,
        vec![RGB8::default(); width * height],
        render,
    );
}

fn animate(
    context: CanvasRenderingContext2d,
    width: usize,
    mut leds: Vec<RGB8>,
    mut render: impl FnMut(u32, &mut [RGB8]) + 'static,
) {
    let next_frame = Closure::once_into_js(move |t_ms: f64| {
        render(t_ms as u32, &mut leds);
        draw(&context, width, &leds);
        animate(context, width, leds, render);
    });
    window()
        .unwrap()
        .request_animation_frame(next_frame.unchecked_ref())
        .unwrap();
}

fn draw(context: &CanvasRenderingContext2d, width: usize, leds: &[RGB8]) {
    for (i, led) in leds.iter().enumerate() {
        let x = ((i % width) as f64 + 0.5) * LED_PITCH;
        let y = ((i / width) as f64 + 0.5) * LED_PITCH;
        context.set_fill_style_str(&format!("rgb({} {} {})", led.r, led.g, led.b));
        context.begin_path();
        context.arc(x, y, LED_RADIUS, 0.0, TAU).unwrap();
        context.fill();
    }
}
