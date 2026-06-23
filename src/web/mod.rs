mod app;
mod init;
mod routes;
mod task;

pub use init::init;

static CONFIG: picoserve::Config = picoserve::Config::const_default().keep_connection_alive();
