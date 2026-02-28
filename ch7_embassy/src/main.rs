#![no_std]
#![no_main]

mod button;
mod led;

use button::ButtonDirection;
use embassy_executor::Spawner;
use embassy_nrf::{
    gpio::{AnyPin, Input, Level, Output, OutputDrive, Pull},
    Peri,
};
use embassy_sync::{blocking_mutex::raw::ThreadModeRawMutex, channel::Channel};
use embassy_time::Timer;
use futures::{select_biased, FutureExt};
use led::LedRow;
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

static CHANNEL: Channel<ThreadModeRawMutex, ButtonDirection, 1> = Channel::new();

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    rtt_init_print!();
    let p = embassy_nrf::init(Default::default());

    // Microbit v1.5 buttons: A = P0_17, B = P0_26
    spawner
        .spawn(button_task(p.P0_17.into(), ButtonDirection::Left))
        .unwrap();
    spawner
        .spawn(button_task(p.P0_26.into(), ButtonDirection::Right))
        .unwrap();

    // Microbit v1.5 LED matrix: 3 rows x 9 columns (electrical)
    let row = [
        led_pin(p.P0_13.into()), // ROW1
        led_pin(p.P0_14.into()), // ROW2
        led_pin(p.P0_15.into()), // ROW3
    ];
    let col = [
        led_pin(p.P0_04.into()), // COL1
        led_pin(p.P0_05.into()), // COL2
        led_pin(p.P0_06.into()), // COL3
        led_pin(p.P0_07.into()), // COL4
        led_pin(p.P0_08.into()), // COL5
        led_pin(p.P0_09.into()), // COL6
        led_pin(p.P0_10.into()), // COL7
        led_pin(p.P0_11.into()), // COL8
        led_pin(p.P0_12.into()), // COL9
    ];

    // LED task:
    let mut blinker = LedRow::new(col, row);
    loop {
        blinker.toggle();
        select_biased! {
            direction = CHANNEL.receive().fuse() => {
                blinker.shift(direction);
            }
            _ = Timer::after_millis(500).fuse() => {}
        }
    }
}

fn led_pin(pin: Peri<'static, AnyPin>) -> Output<'static> {
    Output::new(pin, Level::High, OutputDrive::Standard)
}

#[embassy_executor::task(pool_size = 2)]
async fn button_task(pin: Peri<'static, AnyPin>, direction: ButtonDirection) {
    let mut input = Input::new(pin, Pull::None);
    loop {
        input.wait_for_low().await;
        CHANNEL.send(direction).await;
        Timer::after_millis(100).await;
        input.wait_for_high().await;
    }
}
