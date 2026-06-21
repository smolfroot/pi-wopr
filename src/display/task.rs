use embassy_rp::clocks::RoscRng;
use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex, lazy_lock::LazyLock, mutex::Mutex,
};
use embassy_time::Timer;
use max7219_canvas::{
    layers::{self, TransformType},
    DisplayCanvas,
};
use picoserve::make_static;
use rand_core::RngCore;

use super::{Display, DisplayType, SharedDisplayType, SharedText};
use crate::{fonts::cp437, NUM_DISPLAYS};

pub static DISPLAY_TEXT: LazyLock<SharedText> = LazyLock::new(
    || make_static!(Mutex<CriticalSectionRawMutex, &str>, Mutex::new("╬╬╬╬╬╬╬╬╬╬╬╬")),
    // || make_static!(Mutex<CriticalSectionRawMutex, &str>, Mutex::new("Hello World!")),
    // || make_static!(Mutex<CriticalSectionRawMutex, &str>, Mutex::new("♫Mango♫")),
);

pub static DISPLAY_TYPE: LazyLock<SharedDisplayType> = LazyLock::new(
    || make_static!(Mutex<CriticalSectionRawMutex, DisplayType>, Mutex::new(DisplayType::Text)),
);

type TextLayer = layers::TextLayer<{ NUM_DISPLAYS }>;
type GraphicsLayer = layers::GraphicsLayer<{ NUM_DISPLAYS }>;

#[embassy_executor::task]
pub async fn update(mut display: Display) {
    let mut canvas = DisplayCanvas::<1, { NUM_DISPLAYS }>::new();
    loop {
        canvas.reset();

        let mut disp_type = DISPLAY_TYPE.get().lock().await.clone();
        match disp_type {
            DisplayType::WOPR => {
                let graphics_id = canvas.create::<GraphicsLayer>().unwrap();

                while let DisplayType::WOPR = disp_type {
                    for x in 0..NUM_DISPLAYS * 8 {
                        for y in 0..8 {
                            let flip = RoscRng.next_u32() % 2;
                            if flip == 0 {
                                // We invert the expression rand == 0 because we want 0 to be true and anything else to be false
                                canvas.with_layer(graphics_id, |layer: &mut GraphicsLayer| {
                                    layer.set_pixel(x, y, !((RoscRng.next_u32() % 2) == 0));
                                });
                            } else {
                                continue;
                            }
                        }
                    }

                    for disp in 0..NUM_DISPLAYS {
                        canvas.write_to_display(disp, &mut display);
                    }

                    let delay = 500 + (RoscRng.next_u64() % 500);
                    Timer::after_millis(delay).await;

                    disp_type = DISPLAY_TYPE.get().lock().await.clone();
                }
            }
            DisplayType::Text => {
                let text_id = canvas.create::<TextLayer>().unwrap();

                let text = &(*DISPLAY_TEXT.get().lock().await.clone());

                // TODO: Make this work better
                let mut buffer = [[0u8; 8]; NUM_DISPLAYS];
                cp437::CP437_FONT.draw_text(text, &mut buffer, NUM_DISPLAYS, 0, 0);
                canvas.with_layer(text_id, |layer: &mut TextLayer| {
                    layer.draw(&buffer);
                });

                while let DisplayType::Text = disp_type {
                    canvas.with_layer(text_id, |layer: &mut TextLayer| {
                        layer.transform(TransformType::Right);
                    });

                    for disp in 0..NUM_DISPLAYS {
                        canvas.write_to_display(disp, &mut display);
                    }

                    Timer::after_millis(50).await;
                    disp_type = DISPLAY_TYPE.get().lock().await.clone();
                }
            }
        }
    }
}
