#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use rtic_monotonics::rp2040::prelude::*;
rp2040_timer_monotonic!(Mono);

#[rtic::app(device = rp_pico::hal::pac, peripherals = true)]
mod app {
    use super::*;

    use fugit::RateExtU32;
    use max7219::{connectors::SpiConnectorSW, MAX7219};
    use rand_core::RngCore;
    use rp_pico::{
        hal::{self, clocks, gpio, pac, rosc, sio::Sio, watchdog::Watchdog, Clock},
        XOSC_CRYSTAL_FREQ,
    };

    type SPIDriver = hal::Spi<
        hal::spi::Enabled,
        pac::SPI0,
        (
            gpio::Pin<gpio::bank0::Gpio3, gpio::FunctionSpi, gpio::PullDown>,
            gpio::Pin<gpio::bank0::Gpio2, gpio::FunctionSpi, gpio::PullDown>,
        ),
    >;

    const NUM_DISPLAYS: usize = 8;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        display: MAX7219<
            SpiConnectorSW<
                SPIDriver,
                gpio::Pin<gpio::bank0::Gpio5, gpio::FunctionSio<gpio::SioOutput>, gpio::PullNone>,
            >,
        >,
        rng: rosc::RingOscillator<rosc::Enabled>,
    }

    #[init()]
    fn init(ctx: init::Context) -> (Shared, Local) {
        defmt::info!("Initializing device...");

        // Soft-reset does not release the hardware spinlocks
        // Release them now to avoid a deadlock after debug or watchdog reset
        unsafe {
            hal::sio::spinlock_reset();
        }

        defmt::info!("Configuring system clock...");
        // Configure the clocks, watchdog - The default is to generate a 125 MHz system clock
        let mut resets = ctx.device.RESETS;
        let mut watchdog = Watchdog::new(ctx.device.WATCHDOG);
        let clocks = clocks::init_clocks_and_plls(
            XOSC_CRYSTAL_FREQ,
            ctx.device.XOSC,
            ctx.device.CLOCKS,
            ctx.device.PLL_SYS,
            ctx.device.PLL_USB,
            &mut resets,
            &mut watchdog,
        )
        .ok()
        .unwrap();

        defmt::info!("Configuring random number generator...");
        // Setup random number generator
        let rng = rosc::RingOscillator::new(ctx.device.ROSC).initialize();

        Mono::start(ctx.device.TIMER, &mut resets); // default rp2040 clock-rate is 125MHz

        // Init LED pin
        let sio = Sio::new(ctx.device.SIO);
        let pins = rp_pico::Pins::new(
            ctx.device.IO_BANK0,
            ctx.device.PADS_BANK0,
            sio.gpio_bank0,
            &mut resets,
        );

        defmt::info!("Configuring matricies...");
        // Configure the SPI driver with the setup the SPI pins
        let spi_device = ctx.device.SPI0;
        let spi_pins = (
            pins.gpio3.into_function::<gpio::FunctionSpi>(), // MOSI
            pins.gpio2.into_function::<gpio::FunctionSpi>(), // SCLK
        );

        let spi = hal::Spi::<_, _, _, 8>::new(spi_device, spi_pins);

        // Exchange the uninitialised SPI driver for an initialised one
        let spi = spi.init(
            &mut resets,
            clocks.peripheral_clock.freq(),
            16_000_000u32.Hz(),
            embedded_hal::spi::MODE_0,
        );

        // Configure the MAX7219 display
        let cs = pins
            .gpio5
            .into_pull_type::<gpio::PullNone>()
            .into_push_pull_output();

        // Initialize the display
        let mut display = MAX7219::from_spi_cs(NUM_DISPLAYS, spi, cs).unwrap();
        display.power_on().unwrap();
        display.set_intensity(0, 0x10).unwrap();

        defmt::info!("Spawning tasks...");
        // Spawn tasks
        display_wopr::spawn().ok();

        // Return resources and timer
        (Shared {}, Local { display, rng })
    }

    #[task(local = [display, rng])]
    async fn display_wopr(ctx: display_wopr::Context) {
        let display_wopr::LocalResources { display, rng, .. } = ctx.local;
        let mut displays: [[u8; 8]; NUM_DISPLAYS] = [[0; 8]; NUM_DISPLAYS];
        loop {
            for y in 0..8 {
                for x in 0..NUM_DISPLAYS * 8 {
                    let flip = rng.next_u32() % 2;
                    if flip == 0 {
                        let flipp = rng.next_u32() % 2;
                        if flipp == 0 {
                            displays[x / 8][y] ^= 0x01 << (x % 8);
                        } else {
                            displays[x / 8][y] ^= 0x00 << (x % 8);
                        }
                    } else {
                        continue;
                    }
                }
            }

            for disp in 0..NUM_DISPLAYS {
                display.write_raw(disp, &displays[disp]).unwrap();
            }

            let timeflip = rng.next_u32() % 3;
            if timeflip == 0 {
                Mono::delay(500.millis()).await;
            } else if timeflip == 1 {
                Mono::delay(750.millis()).await;
            } else {
                Mono::delay(1000.millis()).await;
            }
        }
    }
}
