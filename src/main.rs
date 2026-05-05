#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;

use defmt_rtt as _;
use panic_probe as _;


use embedded_hal::digital::OutputPin;
use embedded_hal_02::blocking::delay::DelayMs;


use hal::{pac::Peripherals, prelude::*};


#[entry]
fn main() -> ! {
    defmt::println!("Program started!");

    let core = cortex_m::Peripherals::take().unwrap();
    let dp = Peripherals::take().unwrap();

    let mut rcc = dp.RCC.freeze(hal::rcc::Config::default());
    let mut delay = Delay::new(core.SYST, rcc.clocks.sysclk().to_Hz());
    let gpioc = dp.GPIOC.split(&mut rcc);
    let mut led = gpioc.pc13.into_push_pull_output();
    let mut count = 0;
    loop {
        defmt::debug!("LED Blink, count={}", count);
        blink(&mut led, &mut delay);
        count += 1;
    }
}

fn blink<P, D>(led: &mut P, delay: &mut D)
where
    P: OutputPin,
    D: DelayMs<u32>,
{
    let _ = led.set_high();
    delay.delay_ms(500);

    let _ = led.set_low();
    delay.delay_ms(500);
}
