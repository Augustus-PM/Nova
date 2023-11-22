pub mod app;
pub struct Gui {
    length: usize,
    password: String,
}

impl Default for Gui {
    fn default() -> Self {
        Self {
            length: 16,
            password: String::new(),
        }
    }
}

impl Gui {
    pub fn new() -> Self {
        Self {
            length: 16,
            password: String::new(),
        }
    }
}
