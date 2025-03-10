use crate::SharedControl;

pub struct AppState {
    pub shared_control: SharedControl,
}

pub enum DisplayState {
    WOPR,
    Text,
}
