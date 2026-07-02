#![no_std]
#![no_main]

use panic_halt as _;

use smart_leds::{brightness, SmartLedsWrite, RGB8};
use ws2812_spi::Ws2812;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let spi_sck = pins.d52.into_output();
    let spi_mosi = pins.d51.into_output();
    let spi_miso = pins.d50.into_pull_up_input();
    let spi_ss = pins.d53.into_output();

    let (spi, _) = arduino_hal::spi::Spi::new(
        dp.SPI,
        spi_sck,
        spi_mosi,
        spi_miso,
        spi_ss,
        arduino_hal::spi::Settings::default(),
    );

    let mut ws = Ws2812::new(spi);

    let heart_mask: [u8; 8] = [
        0b00000000,
        0b01100110,
        0b11111111,
        0b11111111,
        0b01111110,
        0b00111100,
        0b00011000,
        0b00000000,
    ];

    let mut matrix_colors = [RGB8 { r: 0, g: 0, b: 0 }; 64];

    let mut index = 0;
    for row in 0..8 {
        for col in 0..8 {
            let bit = (heart_mask[row] >> (7 - col)) & 1;
            if bit == 1 {
                matrix_colors[index] = RGB8 { r: 255, g: 0, b: 0 };
            } else {
                matrix_colors[index] = RGB8 { r: 0, g: 0, b: 0 };
            }
            index += 1;
        }
    }

    loop {
        ws.write(brightness(matrix_colors.iter().cloned(), 30)).unwrap();
        arduino_hal::delay_ms(100);
    }
}