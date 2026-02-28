use embedded_hal::digital::{OutputPin, StatefulOutputPin};
use microbit::{
    gpio::{NUM_COLS, NUM_ROWS},
    hal::gpio::{Output, Pin, PushPull},
};
use rtt_target::rprintln;

use crate::button::ButtonDirection;

// Microbit v1.x drives its 5x5 physical display through a 3x9 electrical matrix.
// This maps each physical LED in the top row to its (electrical_row, electrical_col).
// From microbit-common's LED_LAYOUT, physical row 0 is:
const PHYS_ROW0: [(usize, usize); 5] = [
    (0, 0), // physical col 0
    (1, 3), // physical col 1
    (0, 1), // physical col 2
    (1, 4), // physical col 3
    (0, 2), // physical col 4
];
const NUM_LEDS: usize = PHYS_ROW0.len();

pub struct LedRow {
    col: [Pin<Output<PushPull>>; NUM_COLS],
    row: [Pin<Output<PushPull>>; NUM_ROWS],
    active_led: usize,
}

impl LedRow {
    pub fn new(
        col: [Pin<Output<PushPull>>; NUM_COLS],
        row: [Pin<Output<PushPull>>; NUM_ROWS],
    ) -> Self {
        Self {
            col,
            row,
            active_led: 0,
        }
    }

    /// Turn off the currently active LED: all rows low, col high.
    fn off(&mut self) {
        let (_, c) = PHYS_ROW0[self.active_led];
        for r in self.row.iter_mut() {
            r.set_low().ok();
        }
        self.col[c].set_high().ok();
    }

    /// Turn on the currently active LED: only the correct row high, col low.
    fn on(&mut self) {
        let (r, c) = PHYS_ROW0[self.active_led];
        for row in self.row.iter_mut() {
            row.set_low().ok();
        }
        self.row[r].set_high().ok();
        self.col[c].set_low().ok();
    }

    pub fn shift(&mut self, direction: ButtonDirection) {
        rprintln!("Button press detected..");
        // switch off current LED
        self.off();
        self.active_led = match direction {
            ButtonDirection::Left => match self.active_led {
                0 => NUM_LEDS - 1,
                _ => self.active_led - 1,
            },
            ButtonDirection::Right => (self.active_led + 1) % NUM_LEDS,
        };
        // ensure new LED is off; toggle() will turn it on
        self.off();
    }

    pub fn toggle(&mut self) {
        rprintln!("Blinking LED {}", self.active_led);
        #[cfg(feature = "trigger-overflow")]
        {
            use crate::time::Ticker;
            let time = Ticker::now();
            rprintln!(
                "Time: 0x{:x} ticks, {} ms",
                time.ticks(),
                time.duration_since_epoch().to_millis(),
            );
        }
        let (_, c) = PHYS_ROW0[self.active_led];
        if self.col[c].is_set_low().unwrap_or(false) {
            self.off();
        } else {
            self.on();
        }
    }
}
