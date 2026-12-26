//! Runs LED effects in the browser, where they can be paused, stepped and inspected.

mod clock;

use std::{cell::RefCell, f64::consts::TAU, rc::Rc};

use clock::Clock;
pub use rgb::RGB8;
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, Document, Event, HtmlCanvasElement, HtmlElement, HtmlInputElement,
    MouseEvent, console, js_sys::Function, window,
};

const LED_PITCH: f64 = 40.0;
const LED_RADIUS: f64 = 15.0;
const SELECTION_RADIUS: f64 = 18.0;

/// Calls `render` with the elapsed milliseconds and the LED buffer on every browser frame and draws the result.
///
/// The buffer holds `width * height` LEDs row by row, starting at the top left.
/// It keeps its content between calls.
/// While paused, `render` is only called when the time is changed by hand.
pub fn run(width: usize, height: usize, render: impl FnMut(u32, &mut [RGB8]) + 'static) {
    document()
        .body()
        .expect("page has a body")
        .set_inner_html(include_str!("view.html"));
    std::panic::set_hook(Box::new(|info| show_panic(&info.to_string())));

    let canvas: HtmlCanvasElement = element("leds");
    canvas.set_width((width as f64 * LED_PITCH) as u32);
    canvas.set_height((height as f64 * LED_PITCH) as u32);

    let app = Rc::new(RefCell::new(App {
        width,
        height,
        leds: vec![RGB8::default(); width * height],
        render,
        clock: Clock::new(),
        selected: None,
        context: canvas.get_context("2d").unwrap().unwrap().unchecked_into(),
        play: element("play"),
        time: element("time"),
        step: element("step"),
        led: element("led"),
        canvas,
    }));
    listen(&app);
    animate(app);
}

struct App<R> {
    width: usize,
    height: usize,
    leds: Vec<RGB8>,
    render: R,
    clock: Clock,
    selected: Option<usize>,
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    play: HtmlElement,
    time: HtmlInputElement,
    step: HtmlInputElement,
    led: HtmlElement,
}

impl<R: FnMut(u32, &mut [RGB8]) + 'static> App<R> {
    fn tick(&mut self, now_ms: f64) {
        self.clock.tick(now_ms);
        if self.clock.playing {
            self.render();
        }
    }

    fn set_playing(&mut self, playing: bool) {
        self.clock.playing = playing;
        self.show_playing();
    }

    fn step(&mut self, direction: f64) {
        self.clock
            .step(direction * self.step.value_as_number().max(1.0));
        self.show_playing();
        self.render();
    }

    fn seek(&mut self) {
        self.clock.seek(self.time.value_as_number());
        self.show_playing();
        self.render();
    }

    fn select(&mut self, click: &MouseEvent) {
        let cell = |offset: i32, size: i32, count: usize| {
            (offset.max(0) as usize * count / size as usize).min(count - 1)
        };
        let x = cell(click.offset_x(), self.canvas.client_width(), self.width);
        let y = cell(click.offset_y(), self.canvas.client_height(), self.height);
        self.selected = Some(y * self.width + x);
        self.draw();
    }

    fn show_playing(&self) {
        self.play
            .set_inner_text(if self.clock.playing { "Pause" } else { "Play" });
    }

    fn render(&mut self) {
        let t_ms = self.clock.t_ms();
        self.time.set_value(&t_ms.to_string());
        (self.render)(t_ms, &mut self.leds);
        self.draw();
    }

    fn draw(&self) {
        let context = &self.context;
        context.clear_rect(
            0.0,
            0.0,
            self.canvas.width().into(),
            self.canvas.height().into(),
        );
        for (i, led) in self.leds.iter().enumerate() {
            context.set_fill_style_str(&format!("rgb({} {} {})", led.r, led.g, led.b));
            self.trace_circle(i, LED_RADIUS);
            context.fill();
        }

        if let Some(i) = self.selected {
            context.set_stroke_style_str("white");
            context.set_line_width(2.0);
            self.trace_circle(i, SELECTION_RADIUS);
            context.stroke();

            let (x, y) = (i % self.width, i / self.width);
            let RGB8 { r, g, b } = self.leds[i];
            self.led.set_inner_text(&format!(
                "x {x}, y {y} | index {i} | r {r}, g {g}, b {b} | #{r:02x}{g:02x}{b:02x}"
            ));
        }
    }

    fn trace_circle(&self, i: usize, radius: f64) {
        let x = ((i % self.width) as f64 + 0.5) * LED_PITCH;
        let y = ((i / self.width) as f64 + 0.5) * LED_PITCH;
        self.context.begin_path();
        self.context.arc(x, y, radius, 0.0, TAU).unwrap();
    }
}

fn listen<R: FnMut(u32, &mut [RGB8]) + 'static>(app: &Rc<RefCell<App<R>>>) {
    let on = |action: fn(&mut App<R>, Event)| -> Option<Function> {
        let app = app.clone();
        let listener =
            Closure::<dyn FnMut(Event)>::new(move |event| action(&mut app.borrow_mut(), event));
        Some(listener.into_js_value().unchecked_into())
    };
    let target = |id| element::<HtmlElement>(id);

    target("play").set_onclick(on(|app, _| app.set_playing(!app.clock.playing)).as_ref());
    target("back").set_onclick(on(|app, _| app.step(-1.0)).as_ref());
    target("forward").set_onclick(on(|app, _| app.step(1.0)).as_ref());
    target("time").set_onfocus(on(|app, _| app.set_playing(false)).as_ref());
    target("time").set_onchange(on(|app, _| app.seek()).as_ref());
    target("leds").set_onclick(on(|app, event| app.select(event.unchecked_ref())).as_ref());
}

fn animate<R: FnMut(u32, &mut [RGB8]) + 'static>(app: Rc<RefCell<App<R>>>) {
    let next_frame = Closure::once_into_js(move |now_ms: f64| {
        app.borrow_mut().tick(now_ms);
        animate(app);
    });
    window()
        .unwrap()
        .request_animation_frame(next_frame.unchecked_ref())
        .unwrap();
}

fn show_panic(message: &str) {
    console::error_1(&message.into());
    let error: HtmlElement = element("error");
    // A panic leaves the app borrowed, so later clicks panic too and must not hide the original cause.
    if error.inner_text().is_empty() {
        error.set_inner_text(message);
    }
}

fn document() -> Document {
    window().unwrap().document().unwrap()
}

fn element<T: JsCast>(id: &str) -> T {
    document().get_element_by_id(id).expect(id).unchecked_into()
}
