use defmt::*;
use picoserve::response::ws::{Message, SocketRx, SocketTx, WebSocketCallback};

use crate::display::{DisplayCommand, DisplayType, DISPLAY_COMMAND};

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
                                _ => warn!("Unknown mode: {}", value),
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
                            _ => warn!("Unknown command: {}", command),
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
