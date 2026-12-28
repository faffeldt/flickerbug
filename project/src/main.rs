#![no_std]
#![no_main]

mod animation;

#[unsafe(no_mangle)]
extern "C" fn run_animation() {
    animation::__run();
}
