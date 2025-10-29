#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

// Different types of sensor nodes
struct SensorNode {
    node_id: u8,
    sensor_type: &'static str,
    location: &'static str,
    value: u16,  // Changed to u16 - no floating point in ufmt
    sequence: u16,
}

impl SensorNode {
    fn new(id: u8, sensor_type: &'static str, location: &'static str) -> Self {
        Self {
            node_id: id,
            sensor_type,
            location,
            value: 0,
            sequence: 0,
        }
    }
    
    fn simulate_reading(&mut self) {
        static mut COUNTER: u16 = 0;
        unsafe {
            COUNTER = COUNTER.wrapping_add(1);
            
            // Different simulation for each sensor type (using integers)
            match self.sensor_type {
                "TEMP" => self.value = 250 + (COUNTER % 40), // 25.0°C = 250
                "HUMIDITY" => self.value = 650 + (COUNTER % 60), // 65.0% = 650
                "LIGHT" => self.value = 500 + (COUNTER % 1000), // Light level
                "PRESSURE" => self.value = 1013 + (COUNTER % 20), // Pressure hPa
                _ => self.value = 0,
            }
            
            self.sequence = COUNTER;
        }
    }
}

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);
    let mut led = pins.d13.into_output();

    ufmt::uwriteln!(&mut serial, "🚀 Multi-Sensor Network Started!\r").unwrap();
    ufmt::uwriteln!(&mut serial, "===============================\r").unwrap();

    // Create different sensor nodes (like having multiple devices)
    let mut sensors = [
        SensorNode::new(1, "TEMP", "LIVING_ROOM"),
        SensorNode::new(2, "HUMIDITY", "LIVING_ROOM"),
        SensorNode::new(3, "LIGHT", "OUTDOOR"),
        SensorNode::new(4, "PRESSURE", "WEATHER_STATION"),
    ];

    let mut transmission_count = 0;

    loop {
        led.toggle();
        
        // Simulate each sensor reading
        for sensor in &mut sensors {
            sensor.simulate_reading();
            
            // Basic data frame with integer values
            ufmt::uwrite!(&mut serial, "SENSOR|").unwrap();
            ufmt::uwrite!(&mut serial, "N{}|", sensor.node_id).unwrap();
            ufmt::uwrite!(&mut serial, "{}|", sensor.sensor_type).unwrap();
            ufmt::uwrite!(&mut serial, "{}|", sensor.location).unwrap();
            ufmt::uwrite!(&mut serial, "{}|", sensor.value).unwrap();  // Integer value
            ufmt::uwriteln!(&mut serial, "S{}\r", sensor.sequence).unwrap();
        }
        
        ufmt::uwriteln!(&mut serial, "---\r").unwrap();
        transmission_count += 1;
        
        // Demo complete after few cycles
        if transmission_count >= 4 {
            ufmt::uwriteln!(&mut serial, "✅ Phase 1 Complete!\r").unwrap();
            ufmt::uwriteln!(&mut serial, "Ready for Protocol Simulation!\r").unwrap();
            break;
        }
        
        arduino_hal::delay_ms(3000);
    }
    
    // Keep LED blinking
    loop {
        led.toggle();
        arduino_hal::delay_ms(500);
    }
}