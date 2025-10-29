#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);
    let mut led = pins.d13.into_output();

    ufmt::uwriteln!(&mut serial, "🚀 Simple Data Framing!\r").unwrap();

    let mut counter = 0;
    
    loop {
        led.toggle();
        counter += 1;
        
        // Three different framing formats - SIMPLE
        ufmt::uwrite!(&mut serial, "Frame {}: ", counter).unwrap();
        
        match counter % 3 {
            0 => ufmt::uwriteln!(&mut serial, "CSV|1|{}|25.5|65.2|500\r", counter).unwrap(),
            1 => ufmt::uwriteln!(&mut serial, "BIN|01|{:04X}|00FA|028C|01F4\r", counter).unwrap(),
            2 => ufmt::uwriteln!(&mut serial, "JSON|{{\"n\":1,\"s\":{}}}\r", counter).unwrap(),
            _ => {}
        }
        
        if counter >= 6 {
            ufmt::uwriteln!(&mut serial, "✅ Done! Stop simulation.\r").unwrap();
            loop {
                led.toggle();
                arduino_hal::delay_ms(300);
            }
        }
        
        arduino_hal::delay_ms(1000);
    }
}