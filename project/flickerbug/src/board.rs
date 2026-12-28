//! What differs between the places an animation can run. To support another chip, add its module here.

#[cfg(target_arch = "riscv32")]
mod esp32c3;
#[cfg(not(target_arch = "riscv32"))]
mod wasm;

#[cfg(target_arch = "riscv32")]
pub use esp32c3::*;
#[cfg(not(target_arch = "riscv32"))]
pub use wasm::*;
