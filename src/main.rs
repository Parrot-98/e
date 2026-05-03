use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::ledc::*;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::Hertz;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();

    let timer = LedcTimerDriver::new(
        peripherals.ledc.timer0,
        &config::TimerConfig::new().frequency(Hertz(2000)),
    ).unwrap();

    let mut buzzer = LedcDriver::new(
        peripherals.ledc.channel0,
        &timer,
        peripherals.pins.gpio4,
    ).unwrap();

    loop {
        buzzer.set_duty(buzzer.get_max_duty() / 2).unwrap(); // sound on
        FreeRtos::delay_ms(500);
        buzzer.set_duty(0).unwrap(); // sound off
        FreeRtos::delay_ms(500);
    }
}

// espflash flash --monitor .\target\xtensa-esp32-espidf\debug\esp32