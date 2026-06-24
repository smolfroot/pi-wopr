use picoserve::{
    response::WebSocketUpgrade,
    routing::{get, PathRouter},
    AppBuilder, Router,
};

use crate::web::handler::DisplayWebSocket;

pub struct AppProps;
impl AppBuilder for AppProps {
    type PathRouter = impl PathRouter;

    fn build_app(self) -> Router<Self::PathRouter> {
        Router::new().route(
            "/ws",
            get(async |upgrade: WebSocketUpgrade| upgrade.on_upgrade(DisplayWebSocket)),
        )
    }
}
