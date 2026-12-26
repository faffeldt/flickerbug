// Time is counted in ticks of the 480 MHz PLL, because all clocks of the chip are a whole number of them.

export const TICKS_PER_US = 480;
export const TICKS_PER_MS = 1000 * TICKS_PER_US;
