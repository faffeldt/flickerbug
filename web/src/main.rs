use std::f64::consts::TAU;

use effects::{Frame, RGB8, crosshair::render};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, console, window};

const WIDTH: usize = 16;
const HEIGHT: usize = 16;
const LED_PITCH: f64 = 40.0;
const LED_RADIUS: f64 = 15.0;

fn main() {
    std::panic::set_hook(Box::new(|info| console::error_1(&info.to_string().into())));

    let canvas: HtmlCanvasElement = window()
        .and_then(|window| window.document())
        .and_then(|document| document.query_selector("canvas").unwrap())
        .expect("index.html has a canvas")
        .unchecked_into();
    canvas.set_width((WIDTH as f64 * LED_PITCH) as u32);
    canvas.set_height((HEIGHT as f64 * LED_PITCH) as u32);
    let context = canvas.get_context("2d").unwrap().unwrap().unchecked_into();

    animate(context, vec![RGB8::default(); WIDTH * HEIGHT]);
}

fn animate(context: CanvasRenderingContext2d, mut leds: Vec<RGB8>) {
    let next_frame = Closure::once_into_js(move |t_ms: f64| {
        render(t_ms as u32, &mut Frame::new(WIDTH, HEIGHT, &mut leds));
        draw(&context, &leds);
        animate(context, leds);
    });
    window()
        .unwrap()
        .request_animation_frame(next_frame.unchecked_ref())
        .unwrap();
}

fn draw(context: &CanvasRenderingContext2d, leds: &[RGB8]) {
    for (i, led) in leds.iter().enumerate() {
        let x = ((i % WIDTH) as f64 + 0.5) * LED_PITCH;
        let y = ((i / WIDTH) as f64 + 0.5) * LED_PITCH;
        context.set_fill_style_str(&format!("rgb({} {} {})", led.r, led.g, led.b));
        context.begin_path();
        context.arc(x, y, LED_RADIUS, 0.0, TAU).unwrap();
        context.fill();
    }
}
