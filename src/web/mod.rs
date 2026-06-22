mod app;
mod init;
mod routes;
mod task;

use app::AppProps;
pub use init::init;
use task::serve;

static CONFIG: picoserve::Config = picoserve::Config::const_default().keep_connection_alive();
