use std::path::PathBuf;

#[derive(Clone)]
pub struct Game {
    pub name: String,
    pub save_path: PathBuf,
}
