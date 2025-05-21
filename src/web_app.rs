use picoserve::{
    routing::{get_service, PathRouter},
    AppWithStateBuilder, Router,
};

use crate::SharedControl;

pub struct AppState {
    pub shared_control: SharedControl,
}

pub struct AppProps;
impl AppWithStateBuilder for AppProps {
    type State = AppState;
    type PathRouter = impl PathRouter<AppState>;

    fn build_app(self) -> picoserve::Router<Self::PathRouter, Self::State> {
        Router::new().route(
            "/",
            get_service(picoserve::response::File::html("Hello World")),
        )
        // TODO Add API for controlling matrices
    }
}
