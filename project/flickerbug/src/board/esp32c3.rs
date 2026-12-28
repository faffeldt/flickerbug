//! Shows the animation on a WS2812 strip or matrix with nothing but an ESP32-C3.
//!
//! The animation draws one frame while the interrupt handler sends the one before it.
//! The register names and values are those of the ESP32-C3 Technical Reference Manual.

use core::{
    arch::{asm, global_asm},
    fmt,
    panic::PanicInfo,
    ptr::{addr_of, addr_of_mut, read_volatile, write_volatile},
};

use rgb::RGB8;

use crate::Position;

/// The data line of the LEDs.
const PIN: usize = 10;

const INTERRUPT: usize = 0x600c_2000;
/// The interrupt of the CPU that everything here uses.
const LINE: usize = 1;

const SYSTIMER: usize = 0x6002_3000;
const TICKS_PER_MS: u64 = 16_000;

global_asm!(
    "
    .section .text.start, \"ax\"
    .globl _start
_start:
    la sp, _stack_top
    call {use_full_speed}
    la a0, _data_start
    la a1, _data_end
    la a2, _data_in_flash
1:  bgeu a0, a1, 2f
    lw a3, 0(a2)
    sw a3, 0(a0)
    addi a0, a0, 4
    addi a2, a2, 4
    j 1b
2:  la a0, _bss_start
    la a1, _bss_end
3:  bgeu a0, a1, 4f
    sw zero, 0(a0)
    addi a0, a0, 4
    j 3b
4:  la a0, _vectors + 1
    csrw mtvec, a0
    j {main}

    .section .text.vectors, \"ax\"
    .balign 256
    .option push
    .option norvc
_vectors:
    .rept 32
    j _trap
    .endr
    .option pop

_trap:
    addi sp, sp, -64
    .irp n, 0, 1, 2, 3, 4, 5, 6, 7
    sw a\\n, 4 * \\n(sp)
    .endr
    .irp n, 0, 1, 2, 3, 4, 5, 6
    sw t\\n, 32 + 4 * \\n(sp)
    .endr
    sw ra, 60(sp)
    call {on_interrupt}
    .irp n, 0, 1, 2, 3, 4, 5, 6, 7
    lw a\\n, 4 * \\n(sp)
    .endr
    .irp n, 0, 1, 2, 3, 4, 5, 6
    lw t\\n, 32 + 4 * \\n(sp)
    .endr
    lw ra, 60(sp)
    addi sp, sp, 64
    mret
    ",
    use_full_speed = sym use_full_speed,
    main = sym main,
    on_interrupt = sym on_interrupt,
);

fn read(register: usize) -> u32 {
    unsafe { read_volatile(register as *const u32) }
}

fn write(register: usize, value: u32) {
    unsafe { write_volatile(register as *mut u32, value) }
}

unsafe extern "C" {
    safe fn run_animation();
}

extern "C" fn main() -> ! {
    stop_watchdogs();
    allow_alarm();
    leds::init();
    run_animation();
    stop()
}

fn stop() -> ! {
    loop {
        unsafe { asm!("wfi") };
    }
}

pub fn start(_width: usize, _height: usize, _leds: usize, _positions: Option<&[Position]>, _spacing: f32) {}

pub fn target_fps(_fps: u32) {}

pub fn millis() -> u32 {
    uptime_ms() as u32
}

pub fn sleep_ms(ms: u32) {
    let end = uptime_ticks() + ms as u64 * TICKS_PER_MS;
    set_alarm(end);
    sleep_until(|| uptime_ticks() >= end);
}

fn sleep_until(is_over: impl Fn() -> bool) {
    loop {
        // A pending interrupt ends the sleep even while it is held back.
        // Without that it could arrive just before the sleep, which would then never end.
        hold_interrupts();
        let is_over = is_over();
        if !is_over {
            unsafe { asm!("wfi") };
        }
        allow_interrupts();
        if is_over {
            return;
        }
    }
}

pub use leds::{send, wait};

/// The serial port that a computer sees when the chip is connected over USB.
pub struct Console;

impl fmt::Write for Console {
    /// What does not fit is lost if no computer reads it, because the animation must not wait for one forever.
    fn write_str(&mut self, part: &str) -> fmt::Result {
        const EP1: usize = 0x6004_3000;
        const EP1_CONF: usize = EP1 + 0x04;
        const WR_DONE: u32 = 1;
        const IN_EP_DATA_FREE: u32 = 1 << 1;
        const LONGEST_WAIT_MS: u64 = 2;

        for &byte in part.as_bytes() {
            let start = uptime_ms();
            while read(EP1_CONF) & IN_EP_DATA_FREE == 0 {
                if uptime_ms() - start > LONGEST_WAIT_MS {
                    return Err(fmt::Error);
                }
            }
            write(EP1, byte.into());
            if byte == b'\n' {
                write(EP1_CONF, WR_DONE);
            }
        }
        Ok(())
    }
}

/// The ROM leaves them running, in case the flash contains nothing useful.
fn stop_watchdogs() {
    const RTC_CNTL: usize = 0x6000_8000;
    const WDT_CONFIG0: usize = RTC_CNTL + 0x90;
    const WDT_WPROTECT: usize = RTC_CNTL + 0xa8;
    const SWD_CONF: usize = RTC_CNTL + 0xac;
    const SWD_WPROTECT: usize = RTC_CNTL + 0xb0;
    const SWD_DISABLE: u32 = 1 << 30;
    const TIMG0_WDT_CONFIG0: usize = 0x6001_f048;
    const TIMG0_WDT_WPROTECT: usize = 0x6001_f064;
    const WDT_KEY: u32 = 0x50d8_3aa1;
    const SWD_KEY: u32 = 0x8f1d_312a;

    write(WDT_WPROTECT, WDT_KEY);
    write(WDT_CONFIG0, 0);
    write(SWD_WPROTECT, SWD_KEY);
    write(SWD_CONF, read(SWD_CONF) | SWD_DISABLE);
    write(TIMG0_WDT_WPROTECT, WDT_KEY);
    write(TIMG0_WDT_CONFIG0, 0);
}

/// Switches from the crystal to the 480 MHz PLL, which the ROM already started for USB.
/// Runs before the statics have their values, because giving them those takes a while otherwise.
extern "C" fn use_full_speed() {
    const CPU_PER_CONF: usize = 0x600c_0008;
    const PLL_FREQ_480: u32 = 1 << 2;
    const CPU_PERIOD_160: u32 = 1;
    const SYSCLK_CONF: usize = 0x600c_0058;
    const SOC_CLK_PLL: u32 = 1 << 10;

    write(CPU_PER_CONF, (read(CPU_PER_CONF) & !0b11) | PLL_FREQ_480 | CPU_PERIOD_160);
    write(SYSCLK_CONF, SOC_CLK_PLL);
}

fn uptime_ms() -> u64 {
    uptime_ticks() / TICKS_PER_MS
}

fn uptime_ticks() -> u64 {
    const UNIT0_OP: usize = SYSTIMER + 0x04;
    const UNIT0_VALUE_HI: usize = SYSTIMER + 0x40;
    const UNIT0_VALUE_LO: usize = SYSTIMER + 0x44;
    const UPDATE: u32 = 1 << 30;
    const VALUE_VALID: u32 = 1 << 29;

    write(UNIT0_OP, UPDATE);
    while read(UNIT0_OP) & VALUE_VALID == 0 {}
    (read(UNIT0_VALUE_HI) as u64) << 32 | read(UNIT0_VALUE_LO) as u64
}

fn allow_alarm() {
    const CONF: usize = SYSTIMER;
    const TARGET0_WORK_EN: u32 = 1 << 24;
    const INT_ENA: usize = SYSTIMER + 0x64;
    const SYSTIMER_TARGET0_INT_MAP: usize = INTERRUPT + 0x94;
    write(CONF, read(CONF) | TARGET0_WORK_EN);
    write(INT_ENA, 1);
    write(SYSTIMER_TARGET0_INT_MAP, LINE as u32);
}

fn set_alarm(ticks: u64) {
    const TARGET0_HI: usize = SYSTIMER + 0x1c;
    const TARGET0_LO: usize = SYSTIMER + 0x20;
    const COMP0_LOAD: usize = SYSTIMER + 0x50;
    write(TARGET0_HI, (ticks >> 32) as u32);
    write(TARGET0_LO, ticks as u32);
    write(COMP0_LOAD, 1);
}

/// It already did its job by ending the sleep.
fn clear_alarm() {
    const INT_CLR: usize = SYSTIMER + 0x6c;
    write(INT_CLR, 1);
}

/// Sends colours with the RMT, a peripheral that turns a list of durations into a signal.
mod leds {
    use super::*;

    const RMT: usize = 0x6001_6000;
    const CH0_CONF0: usize = RMT + 0x10;
    const INT_ST: usize = RMT + 0x3c;
    const INT_ENA: usize = RMT + 0x40;
    const INT_CLR: usize = RMT + 0x44;
    const CH0_TX_LIM: usize = RMT + 0x58;
    const SYS_CONF: usize = RMT + 0x68;
    const MEMORY: usize = RMT + 0x400;

    const TX_START: u32 = 1;
    const MEM_RD_RST: u32 = 1 << 1;
    const APB_MEM_RST: u32 = 1 << 2;
    const MEM_TX_WRAP_EN: u32 = 1 << 4;
    const IDLE_OUT_EN: u32 = 1 << 6;
    const DIV_40_MHZ: u32 = 2 << 8;
    const MEM_SIZE_ALL: u32 = 4 << 16;
    const CONF_UPDATE: u32 = 1 << 24;
    const CONF: u32 = MEM_TX_WRAP_EN | IDLE_OUT_EN | DIV_40_MHZ | MEM_SIZE_ALL;

    const TX_END: u32 = 1;
    const TX_THR_EVENT: u32 = 1 << 8;

    /// Half of the memory is filled while the other half is sent.
    const HALF: usize = 96;

    /// High for the first duration, low for the second, in steps of 25 ns.
    const fn pulse(high: u32, low: u32) -> u32 {
        1 << 15 | high | low << 16
    }
    const ZERO: u32 = pulse(16, 34);
    const ONE: u32 = pulse(32, 18);
    /// 300 µs of silence make the LEDs show what they received.
    const LATCH: u32 = 6_000 << 16 | 6_000;
    const END: u32 = 0;

    struct Sending {
        next: *const RGB8,
        end: *const RGB8,
        /// The half of the memory to fill next, 0 or 1.
        half: usize,
        is_done: bool,
    }

    static mut SENDING: Sending = Sending { next: core::ptr::null(), end: core::ptr::null(), half: 0, is_done: true };

    pub fn init() {
        const PERIP_CLK_EN0: usize = 0x600c_0010;
        const PERIP_RST_EN0: usize = 0x600c_0018;
        const RMT_BIT: u32 = 1 << 9;
        write(PERIP_CLK_EN0, read(PERIP_CLK_EN0) | RMT_BIT);
        write(PERIP_RST_EN0, read(PERIP_RST_EN0) | RMT_BIT);
        write(PERIP_RST_EN0, read(PERIP_RST_EN0) & !RMT_BIT);

        const SCLK_ACTIVE: u32 = 1 << 26;
        const SCLK_APB_80_MHZ: u32 = 1 << 24;
        const APB_FIFO_MASK: u32 = 1;
        write(SYS_CONF, SCLK_ACTIVE | SCLK_APB_80_MHZ | APB_FIFO_MASK);
        write(CH0_TX_LIM, HALF as u32);
        write(INT_ENA, TX_END | TX_THR_EVENT);

        const GPIO: usize = 0x6000_4000;
        const GPIO_ENABLE_W1TS: usize = GPIO + 0x24;
        const GPIO_FUNC_OUT_SEL_CFG: usize = GPIO + 0x554 + 4 * PIN;
        const RMT_SIG_OUT0: u32 = 51;
        const IO_MUX: usize = 0x6000_9004 + 4 * PIN;
        const MCU_SEL_GPIO: u32 = 1 << 12;
        const FUN_DRV_20_MA: u32 = 2 << 10;
        write(GPIO_FUNC_OUT_SEL_CFG, RMT_SIG_OUT0);
        write(GPIO_ENABLE_W1TS, 1 << PIN);
        write(IO_MUX, MCU_SEL_GPIO | FUN_DRV_20_MA);

        const RMT_INTR_MAP: usize = INTERRUPT + 0x70;
        const CPU_INT_ENABLE: usize = INTERRUPT + 0x104;
        const CPU_INT_PRI: usize = INTERRUPT + 0x114;
        write(RMT_INTR_MAP, LINE as u32);
        write(CPU_INT_PRI + 4 * LINE, 1);
        write(CPU_INT_ENABLE, 1 << LINE);
        allow_interrupts();
    }

    /// Returns at once. Call `wait` before you change these LEDs or send others.
    pub fn send(leds: &'static [RGB8]) {
        let leds = leds.as_ptr_range();
        let sending = unsafe { &mut *addr_of_mut!(SENDING) };
        *sending = Sending { next: leds.start, end: leds.end, half: 0, is_done: false };
        fill(sending);
        fill(sending);
        write(CH0_CONF0, CONF | MEM_RD_RST | APB_MEM_RST);
        write(CH0_CONF0, CONF | CONF_UPDATE);
        write(CH0_CONF0, CONF | TX_START);
    }

    /// Sleeps until everything is sent.
    pub fn wait() {
        sleep_until(|| unsafe { read_volatile(addr_of!(SENDING.is_done)) });
    }

    pub extern "C" fn on_interrupt() {
        clear_alarm();
        let events = read(INT_ST);
        write(INT_CLR, events);
        let sending = unsafe { &mut *addr_of_mut!(SENDING) };
        if events & TX_THR_EVENT != 0 {
            fill(sending);
        }
        if events & TX_END != 0 {
            sending.is_done = true;
        }
    }

    fn fill(sending: &mut Sending) {
        const LEDS_PER_HALF: usize = HALF / 24;
        let mut slot = MEMORY + 4 * HALF * sending.half;
        let mut put = |symbol| {
            write(slot, symbol);
            slot += 4;
        };
        sending.half ^= 1;
        for _ in 0..LEDS_PER_HALF {
            if sending.next == sending.end {
                put(LATCH);
                put(END);
                return;
            }
            let led = unsafe { *sending.next };
            sending.next = unsafe { sending.next.add(1) };
            let bits = u32::from_be_bytes([led.g, led.r, led.b, 0]);
            for bit in 0..24 {
                put(if (bits << bit) as i32 >= 0 { ZERO } else { ONE });
            }
        }
    }
}

use leds::on_interrupt;

fn hold_interrupts() {
    unsafe { asm!("csrci mstatus, 8") };
}

fn allow_interrupts() {
    unsafe { asm!("csrsi mstatus, 8") };
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    stop()
}
