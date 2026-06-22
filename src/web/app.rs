use picoserve::{
    routing::{get, PathRouter},
    AppBuilder, Router,
};

pub struct AppProps;
impl AppBuilder for AppProps {
    type PathRouter = impl PathRouter;

    fn build_app(self) -> Router<Self::PathRouter> {
        picoserve::Router::new().route("/", get(|| async move { "Hello World" }))
    }
}
