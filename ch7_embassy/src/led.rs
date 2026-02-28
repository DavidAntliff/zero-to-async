use embassy_nrf::gpio::Output;
use rtt_target::rprintln;

use crate::button::ButtonDirection;

// Microbit v1.x drives its 5x5 physical display through a 3x9 electrical matrix.
// From microbit-common's LED_LAYOUT, physical row 0 maps to:
const PHYS_ROW0: [(usize, usize); 5] = [
    (0, 0), // physical col 0
    (1, 3), // physical col 1
    (0, 1), // physical col 2
    (1, 4), // physical col 3
    (0, 2), // physical col 4
];
const NUM_LEDS: usize = PHYS_ROW0.len();
const NUM_COLS: usize = 9;
const NUM_ROWS: usize = 3;

pub struct LedRow {
    col: [Output<'static>; NUM_COLS],
    row: [Output<'static>; NUM_ROWS],
    active_led: usize,
}

impl LedRow {
    pub fn new(
        col: [Output<'static>; NUM_COLS],
        row: [Output<'static>; NUM_ROWS],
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
            r.set_low();
        }
        self.col[c].set_high();
    }

    /// Turn on the currently active LED: only the correct row high, col low.
    fn on(&mut self) {
        let (r, c) = PHYS_ROW0[self.active_led];
        for row in self.row.iter_mut() {
            row.set_low();
        }
        self.row[r].set_high();
        self.col[c].set_low();
    }

    pub fn shift(&mut self, direction: ButtonDirection) {
        rprintln!("Button press detected..");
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
        let (_, c) = PHYS_ROW0[self.active_led];
        if self.col[c].is_set_low() {
            self.off();
        } else {
            self.on();
        }
    }
}
