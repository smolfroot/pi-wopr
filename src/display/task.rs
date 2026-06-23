use embassy_rp::clocks::RoscRng;
use embassy_time::Timer;
use max7219_canvas::{
    layers::{self, CanvasLayer, TransformType},
    DisplayCanvas,
};

use super::{Display, DisplayCommand, DisplayType, ScrollDirection};
use crate::{display::DISPLAY_COMMAND, fonts::cp437, NUM_DISPLAYS};

// These are place holders for playing around and testing until the web endpoint API is built.
// || make_static!(Mutex<CriticalSectionRawMutex, &str>, Mutex::new("╬╬╬╬╬╬╬╬╬╬╬╬")),
// || make_static!(Mutex<CriticalSectionRawMutex, &str>, Mutex::new("Hello World!")),
// || make_static!(Mutex<CriticalSectionRawMutex, &str>, Mutex::new("♫Mango♫")),

type TextLayer = layers::TextLayer<{ NUM_DISPLAYS }>;
type GraphicsLayer = layers::GraphicsLayer<{ NUM_DISPLAYS }>;

#[embassy_executor::task]
pub async fn update(mut display: Display) {
    let mut mode = DisplayType::WOPR;
    let mut text = "";
    let mut scroll_direction: Option<ScrollDirection> = None;
    let mut scroll_speed_ms: u64 = 50;

    let mut canvas = DisplayCanvas::<1, { NUM_DISPLAYS }>::new();
    let mut layer_id = canvas.create::<GraphicsLayer>().unwrap();

    let mut buffer = [[0u8; 8]; NUM_DISPLAYS];
    let mut text_dirty = false;

    loop {
        if let Ok(command) = DISPLAY_COMMAND.try_receive() {
            match command {
                DisplayCommand::SetMode(new_mode) => {
                    if mode != new_mode {
                        canvas.reset();
                        layer_id = match new_mode {
                            DisplayType::WOPR => canvas.create::<GraphicsLayer>().unwrap(),
                            DisplayType::Text => {
                                text_dirty = true;
                                canvas.create::<TextLayer>().unwrap()
                            }
                        }
                    }
                    mode = new_mode
                }
                DisplayCommand::SetText(new_text) => {
                    text = new_text;
                    text_dirty = true; // signal that buffer needs rebuild
                }
                DisplayCommand::SetScrollDirection(new_direction) => {
                    scroll_direction = new_direction
                }
                DisplayCommand::SetScrollSpeed(ms) => scroll_speed_ms = ms,
            }
        }

        if text_dirty && mode == DisplayType::Text {
            cp437::CP437_FONT.draw_text(text, &mut buffer, NUM_DISPLAYS, 0, 0);
            canvas.with_layer(layer_id, |layer: &mut TextLayer| {
                layer.draw(&buffer);
            });

            text_dirty = false;
        }

        match mode {
            DisplayType::WOPR => {
                // Clear display first, then we populate with new set of random pixels.
                canvas.with_layer(layer_id, |layer: &mut GraphicsLayer| {
                    layer.clear();
                });

                for x in 0..NUM_DISPLAYS * 8 {
                    for y in 0..8 {
                        let flip = RoscRng.next_u32() % 2;
                        if flip == 0 {
                            // We invert the expression rand == 0 because we want 0 to be true and anything else to be false
                            canvas.with_layer(layer_id, |layer: &mut GraphicsLayer| {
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
            }
            DisplayType::Text => {
                if let Some(direction) = scroll_direction {
                    match direction {
                        ScrollDirection::Up => {
                            canvas.with_layer(layer_id, |layer: &mut TextLayer| {
                                layer.transform(TransformType::Up);
                            });
                        }
                        ScrollDirection::Down => {
                            canvas.with_layer(layer_id, |layer: &mut TextLayer| {
                                layer.transform(TransformType::Down);
                            });
                        }
                        ScrollDirection::Left => {
                            canvas.with_layer(layer_id, |layer: &mut TextLayer| {
                                layer.transform(TransformType::Left);
                            });
                        }
                        ScrollDirection::Right => {
                            canvas.with_layer(layer_id, |layer: &mut TextLayer| {
                                layer.transform(TransformType::Right);
                            });
                        }
                    }
                }

                for disp in 0..NUM_DISPLAYS {
                    canvas.write_to_display(disp, &mut display);
                }

                Timer::after_millis(scroll_speed_ms).await;
            }
        }
    }
}
