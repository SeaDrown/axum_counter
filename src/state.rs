use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub counter: Arc<Mutex<isize>>, // just an isize wrapped in mutex and an arc
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            counter: Arc::new(Mutex::new(0)), // start at 0
        }
    }
}
