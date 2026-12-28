//! Runs the animation in the editor. The host decides what time it is and pauses the program in `show`.

use core::{
    fmt::{self, Write},
    panic::PanicInfo,
};

use rgb::RGB8;

use crate::Position;

#[link(wasm_import_module = "flickerbug")]
unsafe extern "C" {
    #[link_name = "layout"]
    fn host_layout(width: u32, height: u32, leds: u32, positions: *const Position, spacing: f32);
    #[link_name = "target_fps"]
    fn host_target_fps(fps: u32);
    #[link_name = "show"]
    fn host_show(leds: *const RGB8);
    #[link_name = "millis"]
    fn host_millis() -> u32;
    #[link_name = "sleep_ms"]
    fn host_sleep_ms(ms: u32);
    #[link_name = "print"]
    fn host_print(text: *const u8, length: usize);
    #[link_name = "panic"]
    fn host_panic(text: *const u8, length: usize);
}

/// `positions` is only there for strips, and `spacing` is the smallest distance between their LEDs.
pub fn start(width: usize, height: usize, leds: usize, positions: Option<&[Position]>, spacing: f32) {
    let positions = positions.map_or(core::ptr::null(), <[Position]>::as_ptr);
    unsafe { host_layout(width as u32, height as u32, leds as u32, positions, spacing) }
}

pub fn target_fps(fps: u32) {
    unsafe { host_target_fps(fps) }
}

pub fn wait() {}

pub fn send(leds: &'static [RGB8]) {
    unsafe { host_show(leds.as_ptr()) }
}

pub fn millis() -> u32 {
    unsafe { host_millis() }
}

pub fn sleep_ms(ms: u32) {
    unsafe { host_sleep_ms(ms) }
}

pub struct Console;

impl Write for Console {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        unsafe { host_print(part.as_ptr(), part.len()) }
        Ok(())
    }
}

struct Message {
    text: [u8; 1024],
    length: usize,
}

impl Write for Message {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        for (to, &from) in self.text[self.length..].iter_mut().zip(part.as_bytes()) {
            *to = from;
            self.length += 1;
        }
        Ok(())
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut message = Message { text: [0; 1024], length: 0 };
    if let Some(place) = info.location() {
        let _ = write!(message, "line {}: ", place.line());
    }
    let _ = write!(message, "{}", info.message());
    unsafe { host_panic(message.text.as_ptr(), message.length) }
    core::arch::wasm32::unreachable()
}
