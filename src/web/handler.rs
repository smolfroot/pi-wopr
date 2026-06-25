use defmt::*;
use picoserve::response::ws::{Message, SocketRx, SocketTx, WebSocketCallback};

use crate::display::{DisplayCommand, DisplayType, ScrollDirection, DISPLAY_COMMAND};

pub struct DisplayWebSocket;
impl WebSocketCallback for DisplayWebSocket {
    async fn run<R: picoserve::io::Read, W: picoserve::io::Write<Error = R::Error>>(
        self,
        mut rx: SocketRx<R>,
        mut tx: SocketTx<W>,
    ) -> Result<(), W::Error> {
        let mut buffer = [0; 1024];

        let close_reason = loop {
            match rx
                .next_message(&mut buffer, core::future::pending())
                .await?
                .ignore_never_b()
            {
                Ok(Message::Text(data)) => {
                    if let Some((command, value)) = data.split_once(':') {
                        match command {
                            "mode" => match value {
                                "wopr" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetMode(DisplayType::WOPR))
                                        .await;
                                    tx.send_text("ok:mode:wopr").await?;
                                }
                                "text" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetMode(DisplayType::Text))
                                        .await;
                                    tx.send_text("ok:mode:text").await?;
                                }
                                _ => tx.send_text("error:mode:Unknown mode {value}").await?,
                            },
                            "text" => {
                                let mut s: heapless::String<512> = heapless::String::new();
                                if value == "wifi_password" {
                                    s.push_str(crate::WIFI_PASSWORD).ok();
                                } else {
                                    s.push_str(value).ok();
                                }
                                DISPLAY_COMMAND.send(DisplayCommand::SetText(s)).await;
                                tx.send_text("ok:text").await?;
                            }
                            "scroll_direction" => match value {
                                "none" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetScrollDirection(None))
                                        .await;
                                    tx.send_text("ok:scroll_direction:none").await?;
                                }
                                "up" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetScrollDirection(Some(
                                            ScrollDirection::Up,
                                        )))
                                        .await;
                                    tx.send_text("ok:scroll_direction:up").await?;
                                }
                                "down" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetScrollDirection(Some(
                                            ScrollDirection::Down,
                                        )))
                                        .await;
                                    tx.send_text("ok:scroll_direction:down").await?;
                                }
                                "left" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetScrollDirection(Some(
                                            ScrollDirection::Left,
                                        )))
                                        .await;
                                    tx.send_text("ok:scroll_direction:left").await?;
                                }
                                "right" => {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetScrollDirection(Some(
                                            ScrollDirection::Right,
                                        )))
                                        .await;
                                    tx.send_text("ok:scroll_direction:right").await?;
                                }
                                _ => {
                                    tx.send_text(
                                        "error:scroll_direction:Unknown scroll direction {value}",
                                    )
                                    .await?
                                }
                            },
                            "scroll_speed" => {
                                let speed: u64 = match u64::from_str_radix(value, 10) {
                                    Ok(v) => v,
                                    Err(_) => {
                                        tx.send_text("error:scroll_speed:Scroll direction must be a valid u64").await?;
                                        50
                                    }
                                };
                                if speed >= 10 && speed <= 200 {
                                    DISPLAY_COMMAND
                                        .send(DisplayCommand::SetScrollSpeed(speed))
                                        .await;
                                    tx.send_text("ok:scroll_speed:{value}").await?;
                                } else {
                                    tx.send_text("error:scroll_speed:Scroll speed must be between 10 and 200").await?;
                                }
                            }
                            _ => {
                                tx.send_text("error:Unknown:Unknown command: {value}")
                                    .await?
                            }
                        }
                    }
                }
                Ok(Message::Binary(_)) => {}
                Ok(Message::Close(reason)) => {
                    info!("Websocket close reason: {:?}", reason);
                    break None;
                }
                Ok(Message::Ping(data)) => tx.send_pong(data).await?,
                Ok(Message::Pong(_)) => {}
                Err(error) => {
                    error!("Websocket Error: code={}", error.code());
                    break Some((error.code(), "Websocket Error"));
                }
            };
        };

        tx.close(close_reason).await
    }
}
